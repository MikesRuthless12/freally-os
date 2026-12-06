// SPDX-License-Identifier: AGPL-3.0-only
//! `cargo xtask keygen`: the dev and staging signing keys, in `~/.freally-keys/`.
//!
//! - A key file holds a 32-byte Ed25519 seed as hex, mode 0600, in a 0700 folder.
//! - Keys are never overwritten (`--force` to replace one, which breaks every image
//!   signed with the old one) and never written inside the repository.
//! - `--release` is the key ceremony's (TASK-109, `ceremony.rs`): offline,
//!   onto its own USB drive only, sealed with a passphrase; its public half
//!   joins `boot/src/keys.rs` as `RELEASE`.
//! - The public halves are written to `boot/src/keys.rs`, which is committed, so
//!   every machine builds the same bootloader.

use crate::util;
use std::fs;
use std::io::Read;
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::path::PathBuf;

const MAGIC: &str = "freally-ed25519-seed-v1";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum KeyName {
    Dev,
    Staging,
}

impl KeyName {
    pub fn as_str(self) -> &'static str {
        match self {
            KeyName::Dev => "dev",
            KeyName::Staging => "staging",
        }
    }

    pub fn secret_path(self) -> PathBuf {
        match (self, std::env::var_os("FREALLY_DEV_KEY")) {
            (KeyName::Dev, Some(p)) => PathBuf::from(p),
            _ => util::keys_dir().join(format!("{}.key", self.as_str())),
        }
    }

    pub fn public_path(self) -> PathBuf {
        util::keys_dir().join(format!("{}.pub", self.as_str()))
    }
}

/// The release key `boot/src/keys.rs` gets: this machine's recorded one, else
/// the one already committed (a GitHub runner has no `release.pub`, and its
/// throwaway keys must leave the committed release key as it is).
fn release_for_keys_rs(local: Option<[u8; 32]>, committed: Option<[u8; 32]>) -> Option<[u8; 32]> {
    local.or(committed)
}

/// `--throwaway` is for a GitHub runner only (`GITHUB_ACTIONS=true`): fresh
/// dev and staging keys each run, their public halves in that run's own
/// checkout, never committed (the owner, 2026-12-06: "Throwaway test key").
fn throwaway_allowed(github_actions: Option<&str>) -> Result<(), String> {
    if github_actions == Some("true") {
        Ok(())
    } else {
        Err("--throwaway makes test keys on a GitHub runner only (GITHUB_ACTIONS=true); this machine keeps its own"
            .into())
    }
}

pub fn keygen(args: &[String]) -> Result<(), String> {
    if args.iter().any(|a| a == "--release") {
        return crate::ceremony::keygen(args);
    }
    let throwaway = args.iter().any(|a| a == "--throwaway");
    if throwaway {
        throwaway_allowed(std::env::var("GITHUB_ACTIONS").ok().as_deref())?;
    }
    let force = throwaway || args.iter().any(|a| a == "--force");
    let mut names = Vec::new();
    if args.iter().any(|a| a == "--dev") {
        names.push(KeyName::Dev);
    }
    if args.iter().any(|a| a == "--staging") {
        names.push(KeyName::Staging);
    }
    if names.is_empty() {
        return Err("say which: cargo xtask keygen --dev --staging".into());
    }
    let dir = util::keys_dir();
    if dir.starts_with(util::repo_root()) {
        return Err("the keys folder must be outside the repository".into());
    }
    fs::create_dir_all(&dir).map_err(|e| format!("can't create {}: {e}", dir.display()))?;
    fs::set_permissions(&dir, fs::Permissions::from_mode(0o700)).map_err(|e| e.to_string())?;

    for name in names {
        let path = name.secret_path();
        if path.exists() && !force {
            println!("keygen: {} already exists; kept (use --force to replace it)", path.display());
            continue;
        }
        let mut seed = [0u8; 32];
        fs::File::open("/dev/urandom")
            .and_then(|mut f| f.read_exact(&mut seed))
            .map_err(|e| format!("can't read /dev/urandom: {e}"))?;
        let text = format!(
            "# Freally OS {} signing key (an Ed25519 seed). Never commit it, never copy it off this machine.\n{MAGIC} {}\n",
            name.as_str(),
            util::hex(&seed)
        );
        let mut f = fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .mode(0o600)
            .open(&path)
            .map_err(|e| format!("can't write {}: {e}", path.display()))?;
        std::io::Write::write_all(&mut f, text.as_bytes()).map_err(|e| e.to_string())?;
        fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).map_err(|e| e.to_string())?;
        let public = fcrypto::ed25519::public_key(&seed);
        fs::write(name.public_path(), format!("{}\n", util::hex(&public))).map_err(|e| e.to_string())?;
        println!("keygen: {} key written to {} (public {})", name.as_str(), path.display(), util::hex(&public));
    }
    write_keys_rs()
}

/// Reads a secret seed, refusing a file anyone but its owner can read.
pub fn load_seed(name: KeyName) -> Result<[u8; 32], String> {
    let path = name.secret_path();
    let meta = fs::metadata(&path).map_err(|_| {
        format!("no {} key at {} (run: cargo xtask keygen --{})", name.as_str(), path.display(), name.as_str())
    })?;
    if meta.permissions().mode() & 0o077 != 0 {
        return Err(format!("{} is readable by others; chmod 600 it", path.display()));
    }
    let text = fs::read_to_string(&path).map_err(|e| e.to_string())?;
    let hex = text
        .lines()
        .find_map(|l| l.strip_prefix(MAGIC))
        .ok_or_else(|| format!("{} isn't a Freally key file", path.display()))?;
    util::unhex(hex)?.try_into().map_err(|_| format!("{}: the seed isn't 32 bytes", path.display()))
}

pub fn load_public(name: KeyName) -> Result<[u8; 32], String> {
    Ok(fcrypto::ed25519::public_key(&load_seed(name)?))
}

fn read_public(name: KeyName) -> Option<[u8; 32]> {
    read_hex(&name.public_path())
}

fn read_hex(path: &std::path::Path) -> Option<[u8; 32]> {
    let text = fs::read_to_string(path).ok()?;
    util::unhex(text.trim()).ok()?.try_into().ok()
}

/// The release key's public half (public: kept beside the others; its
/// secret half lives only on its drives).
fn release_public_path() -> PathBuf {
    util::keys_dir().join("release.pub")
}

/// The ceremony's public key recorded, and `boot/src/keys.rs` written with it.
pub fn set_release_public(public: &[u8; 32]) -> Result<(), String> {
    fs::create_dir_all(util::keys_dir()).map_err(|e| e.to_string())?;
    fs::write(release_public_path(), format!("{}\n", util::hex(public))).map_err(|e| e.to_string())?;
    write_keys_rs()
}

fn rust_array(k: &[u8; 32]) -> String {
    let parts: Vec<String> = k.iter().map(|b| format!("0x{b:02x}")).collect();
    let mut s = String::from("[\n");
    for chunk in parts.chunks(8) {
        s.push_str("    ");
        s.push_str(&chunk.join(", "));
        s.push_str(",\n");
    }
    s.push(']');
    s
}

/// Writes `boot/src/keys.rs` from the public keys in `~/.freally-keys/`.
pub fn write_keys_rs() -> Result<(), String> {
    let dev = read_public(KeyName::Dev).ok_or("no dev public key; run cargo xtask keygen --dev")?;
    let staging = read_public(KeyName::Staging).ok_or("no staging public key; run cargo xtask keygen --staging")?;
    let committed = committed_release().unwrap_or(None);
    let release = match release_for_keys_rs(read_hex(&release_public_path()), committed) {
        Some(k) => format!("Some({})", rust_array(&k)),
        None => String::from("None"),
    };
    let text = format!(
        "// SPDX-License-Identifier: AGPL-3.0-only
//! The public keys a bootloader may trust. Written by `cargo xtask keygen`; the
//! secret halves never leave Mike's machine (`~/.freally-keys/`).
//!
//! - A **dev** or **e2e** bootloader trusts the dev and staging keys.
//! - A **release** bootloader trusts only the staging key until `v0.8.0`, then
//!   only the release key, made in Phase 7's key ceremony (TASK-109).

/// The dev key: signs dev and e2e images (a release bootloader never trusts it).
#[cfg_attr(feature = \"flavour-release\", allow(dead_code))]
pub const DEV: [u8; 32] = {dev};

/// The staging key: signs release-flavour images until the release key exists.
pub const STAGING: [u8; 32] = {staging};

/// The release key, from the key ceremony (TASK-109): `None` until then.
/// Once it's here, a release bootloader trusts it alone.
#[cfg_attr(not(feature = \"flavour-release\"), allow(dead_code))]
pub const RELEASE: Option<[u8; 32]> = {release};
",
        dev = rust_array(&dev),
        staging = rust_array(&staging),
        release = release
    );
    let path = util::repo_root().join("boot/src/keys.rs");
    if fs::read_to_string(&path).ok().as_deref() != Some(text.as_str()) {
        fs::write(&path, text).map_err(|e| e.to_string())?;
        println!("keygen: boot/src/keys.rs updated (commit it)");
    }
    Ok(())
}

/// A public key as committed in `boot/src/keys.rs`: the one source of truth every
/// machine shares (the ci-linux container has no secret keys at all).
/// The release key `boot/src/keys.rs` holds (K5 of the key ceremony): `None`
/// until it's committed. Once it is, a release bootloader trusts it alone.
pub fn committed_release() -> Result<Option<[u8; 32]>, String> {
    let text =
        fs::read_to_string(util::repo_root().join("boot/src/keys.rs")).map_err(|e| format!("boot/src/keys.rs: {e}"))?;
    release_in(&text)
}

/// `pub const RELEASE: Option<[u8; 32]> = …` read from the file's text.
fn release_in(text: &str) -> Result<Option<[u8; 32]>, String> {
    const MARKER: &str = "pub const RELEASE: Option<[u8; 32]> = ";
    let at = text.find(MARKER).ok_or("boot/src/keys.rs has no RELEASE line")? + MARKER.len();
    let rest = text[at..].trim_start();
    if rest.starts_with("None") {
        return Ok(None);
    }
    let body = rest.strip_prefix("Some([").ok_or("boot/src/keys.rs: RELEASE is neither None nor Some([…])")?;
    let end = body.find(']').ok_or("boot/src/keys.rs: an unterminated release key")?;
    let bytes: Result<Vec<u8>, String> = body[..end]
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| u8::from_str_radix(s.trim_start_matches("0x"), 16).map_err(|e| format!("boot/src/keys.rs: {e}")))
        .collect();
    let key: [u8; 32] =
        bytes?.try_into().map_err(|_| "boot/src/keys.rs: the release key isn't 32 bytes".to_string())?;
    Ok(Some(key))
}

pub fn committed_public(name: KeyName) -> Result<[u8; 32], String> {
    let text =
        fs::read_to_string(util::repo_root().join("boot/src/keys.rs")).map_err(|e| format!("boot/src/keys.rs: {e}"))?;
    let marker = match name {
        KeyName::Dev => "pub const DEV: [u8; 32] = [",
        KeyName::Staging => "pub const STAGING: [u8; 32] = [",
    };
    let start =
        text.find(marker).ok_or_else(|| format!("boot/src/keys.rs has no {} key", name.as_str()))? + marker.len();
    let end = start + text[start..].find(']').ok_or("boot/src/keys.rs: unterminated key")?;
    let bytes: Result<Vec<u8>, String> = text[start..end]
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| u8::from_str_radix(s.trim_start_matches("0x"), 16).map_err(|e| format!("boot/src/keys.rs: {e}")))
        .collect();
    bytes?.try_into().map_err(|_| "boot/src/keys.rs: a key isn't 32 bytes".to_string())
}

#[cfg(test)]
mod release_key_tests {
    use super::release_in;

    #[test]
    fn the_committed_release_key_is_read_or_none() {
        assert_eq!(release_in("pub const RELEASE: Option<[u8; 32]> = None;\n"), Ok(None));
        let mut text = String::from("pub const RELEASE: Option<[u8; 32]> = Some([\n");
        for i in 0..32u8 {
            text.push_str(&format!("    0x{i:02x},\n"));
        }
        text.push_str("]);\n");
        let want: Vec<u8> = (0..32u8).collect();
        assert_eq!(release_in(&text).unwrap().map(|k| k.to_vec()), Some(want));
        assert!(release_in("pub const RELEASE: Option<[u8; 32]> = Some([0x01, 0x02]);").is_err(), "not 32 bytes");
        assert!(release_in("no release line here").is_err(), "no RELEASE at all");
    }
}

#[cfg(test)]
mod throwaway_tests {
    use super::{release_for_keys_rs, throwaway_allowed};

    #[test]
    fn the_committed_release_key_stays_when_this_machine_has_none() {
        let (local, committed) = ([1u8; 32], [2u8; 32]);
        assert_eq!(release_for_keys_rs(Some(local), Some(committed)), Some(local), "this machine's record first");
        assert_eq!(release_for_keys_rs(None, Some(committed)), Some(committed), "a runner keeps the committed one");
        assert_eq!(release_for_keys_rs(None, None), None);
    }

    #[test]
    fn throwaway_keys_are_made_on_a_github_runner_only() {
        assert!(throwaway_allowed(Some("true")).is_ok());
        for elsewhere in [None, Some(""), Some("false"), Some("1")] {
            assert!(throwaway_allowed(elsewhere).is_err(), "{elsewhere:?}");
        }
    }
}
