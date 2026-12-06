// SPDX-License-Identifier: AGPL-3.0-only
//! `cargo xtask fup --version V [--flavour F] [--oldest V] [--notes FILE]
//! [--crash] [--out PATH]` (TASK-110, FR-050): an update package (PRD § 3):
//! the flavour's image packed as version V, signed with the flavour's key,
//! with its release notes. `--crash` makes one whose system never starts
//! (`@update.fallback`).
//!
//! `cargo xtask fup index <folder> [--flavour F]` (TASK-182, FR-061): the
//! update index (PRD § 3) for the packages in that folder, signed with the
//! flavour's key, written beside them as `index.fui`.

use crate::{build, keys, pack, util};
use std::path::{Path, PathBuf};

pub fn fup_cmd(args: &[String]) -> Result<(), String> {
    let flavour = pack::flavour_arg(args)?;
    if args.first().map(String::as_str) == Some("index") {
        let dir = args.get(1).filter(|a| !a.starts_with("--")).ok_or("fup index <folder> [--flavour F]")?;
        let out = index(Path::new(dir), flavour)?;
        println!("fup: {} ({})", out.display(), flavour.name());
        return Ok(());
    }
    let version = util::flag(args, "--version").ok_or("--version <the version it brings>")?;
    let notes = match util::flag(args, "--notes") {
        Some(p) => std::fs::read_to_string(p).map_err(|e| format!("{p}: {e}"))?,
        None => format!("# Freally OS {version}\n"),
    };
    let out = util::flag(args, "--out").map(PathBuf::from).unwrap_or_else(|| {
        util::target_dir().join("freally").join("updates").join(format!("{}-{version}.fup", flavour.name()))
    });
    let crash = args.iter().any(|a| a == "--crash");
    make(flavour, version, util::flag(args, "--oldest").unwrap_or(""), &notes, crash, &out)?;
    println!("fup: {} ({} {version})", out.display(), flavour.name());
    Ok(())
}

/// An update package written to `out`.
pub fn make(
    flavour: fcore_abi::Flavour,
    version: &str,
    oldest: &str,
    notes: &str,
    crash: bool,
    out: &Path,
) -> Result<(), String> {
    if flavour == fcore_abi::Flavour::Release {
        // A release update is signed with the release key, from its drive,
        // once the key ceremony has made it (TASK-109).
        return Err("a release update is signed in the release pipeline, with the release key".into());
    }
    let image = build::update_image(flavour, version, if crash { &["crash-ud2"] } else { &[] })?;
    let bytes = std::fs::read(&image).map_err(|e| format!("{}: {e}", image.display()))?;
    let seed = keys::load_seed(pack::signing_key(flavour))?;
    let f = fsi::fup::make(oldest, notes, &bytes, &seed)?;
    if let Some(dir) = out.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    std::fs::write(out, f).map_err(|e| format!("{}: {e}", out.display()))
}

/// The update index for every `.fup` in `dir` (each one's version, oldest,
/// size, SHA-256, name and notes, as its header and bytes say), signed with
/// the flavour's key: `dir/index.fui`.
pub fn index(dir: &Path, flavour: fcore_abi::Flavour) -> Result<PathBuf, String> {
    if flavour == fcore_abi::Flavour::Release {
        return Err("a release index is signed in the release pipeline, with the release key".into());
    }
    index_signed(dir, flavour, &keys::load_seed(pack::signing_key(flavour))?)
}

/// As `index`, signed with `seed`, issued now.
fn index_signed(dir: &Path, flavour: fcore_abi::Flavour, seed: &[u8; 32]) -> Result<PathBuf, String> {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    index_at(dir, flavour, seed, now)
}

/// As `index`, signed with `seed`, issued at `issued` (Unix seconds).
fn index_at(dir: &Path, flavour: fcore_abi::Flavour, seed: &[u8; 32], issued: u64) -> Result<PathBuf, String> {
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .map_err(|e| format!("{}: {e}", dir.display()))?
        .flatten()
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|n| n.ends_with(".fup"))
        .collect();
    names.sort();
    let mut entries = Vec::new();
    for name in names {
        let b = std::fs::read(dir.join(&name)).map_err(|e| format!("{name}: {e}"))?;
        let (oldest, notes, _) = fsi::fup::unpack(&b).map_err(|e| format!("{name}: {e}"))?;
        if b[10] as u32 != flavour as u32 {
            return Err(format!("{name} is for another flavour"));
        }
        let end = b[24..56].iter().position(|&c| c == 0).unwrap_or(32);
        let version = std::str::from_utf8(&b[24..24 + end]).map_err(|_| format!("{name}: its version isn't text"))?;
        entries.push(fsi::index::Entry {
            version: version.to_string(),
            oldest: oldest.to_string(),
            size: b.len() as u64,
            sha256: fcrypto::sha2::sha256(&b),
            name,
            notes: notes.to_string(),
        });
    }
    let ix = fsi::index::make(flavour as u8, issued, &entries, seed)?;
    let out = dir.join("index.fui");
    std::fs::write(&out, ix).map_err(|e| format!("{}: {e}", out.display()))?;
    Ok(out)
}

/// What the test update host serves (TASK-182, `@update.online*`):
/// `www/<flavour>/` holds the next version's package and its index signed
/// with the flavour's key; `www-foreign/<flavour>/` the same package under an
/// index signed by a key no system trusts; `www-old/<flavour>/` the same
/// package under an index signed with the flavour's key but issued a day
/// earlier (`@update.online.older`, TASK-182B). Returns the folder holding them.
pub fn online_www(flavour: fcore_abi::Flavour) -> Result<PathBuf, String> {
    let dir = util::target_dir().join("freally").join("updates");
    let next = bump(fcore_abi::VERSION, 1);
    let name = format!("{}-{next}.fup", flavour.name());
    if !dir.join(&name).exists() {
        let notes = format!("# Freally OS {next}\n\nA test update ({}).\n", flavour.name());
        make(flavour, &next, "", &notes, false, &dir.join(&name))?;
    }
    // A key nothing trusts: its seed is no secret.
    let foreign = fcrypto::sha2::sha256(b"freally: a test key no system trusts");
    let key = keys::load_seed(pack::signing_key(flavour))?;
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    for (sub, seed) in [("www", None), ("www-foreign", Some(foreign)), ("www-old", Some(key))] {
        let d = dir.join(sub).join(flavour.name());
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).map_err(|e| format!("{}: {e}", d.display()))?;
        // A copy, not a link: the offline packages are made again before
        // the VM boots, and the index must name these bytes.
        std::fs::copy(dir.join(&name), d.join(&name)).map_err(|e| format!("{name}: {e}"))?;
        match (sub, seed) {
            ("www-old", Some(s)) => index_at(&d, flavour, &s, now.saturating_sub(86_400))?,
            (_, None) => index(&d, flavour)?,
            (_, Some(s)) => index_signed(&d, flavour, &s)?,
        };
    }
    Ok(dir)
}

/// `version` with its patch number raised by `by` (0.4.0 → 0.4.1).
pub fn bump(version: &str, by: u64) -> String {
    let mut parts: Vec<u64> =
        version.split(['-', '+']).next().unwrap_or("0").split('.').map(|p| p.parse().unwrap_or(0)).collect();
    parts.resize(3, 0);
    parts[2] += by;
    format!("{}.{}.{}", parts[0], parts[1], parts[2])
}

/// The packages `@update.*` use (TASK-110), put in `/system/updates` on the
/// disk `to` before it boots: the next version; a copy of it with one byte of
/// its image changed (a reflink and one block, so it costs nothing); its
/// header with the key's id rubbed out (signed by no key the system
/// trusts); its first half (the header whole, the file ending early); and a
/// version whose system never starts.
pub fn stock(to: &Path, flavour: fcore_abi::Flavour) -> Result<(), String> {
    use svc_ffs::inode::FileKind;
    use svc_ffs::subvol::SYSTEM;
    let dir = util::target_dir().join("freally").join("updates");
    let (next, broken) = (bump(fcore_abi::VERSION, 1), bump(fcore_abi::VERSION, 2));
    let good_name = format!("{}-{next}.fup", flavour.name());
    let crash_name = format!("{}-{broken}-crash.fup", flavour.name());
    let notes = |v: &str| format!("# Freally OS {v}\n\nA test update ({}).\n", flavour.name());
    make(flavour, &next, "", &notes(&next), false, &dir.join(&good_name))?;
    make(flavour, &broken, "", &notes(&broken), true, &dir.join(&crash_name))?;
    let fresh = |v: &mut svc_ffs::volume::Volume<crate::carry::Disk>, at: u64, name: &str| {
        if v.lookup(SYSTEM, at, name)?.is_some() {
            v.unlink(SYSTEM, at, name)?;
        }
        v.create(SYSTEM, at, name, FileKind::File)
    };
    let good = std::fs::read(dir.join(&good_name)).map_err(|e| e.to_string())?;
    let head = fsi::fup::HEADER + u32::from_le_bytes([good[12], good[13], good[14], good[15]]) as usize;
    let mut foreign = good[..head].to_vec();
    foreign[152..160].fill(0);
    crate::carry::in_system(to, "updates", |v, at| {
        let g = fresh(v, at, &good_name)?;
        crate::carry::write_whole(v, g, &good)?;
        if v.lookup(SYSTEM, at, "changed.fup")?.is_some() {
            v.unlink(SYSTEM, at, "changed.fup")?;
        }
        let c = v.clone_file(SYSTEM, g, at, "changed.fup")?;
        let off = good.len() as u64 - 100;
        v.write(SYSTEM, c, off, &[good[off as usize] ^ 1])?;
        let f = fresh(v, at, "foreign.fup")?;
        v.write(SYSTEM, f, 0, &foreign)?;
        let s = fresh(v, at, "short.fup")?;
        crate::carry::write_whole(v, s, &good[..good.len() / 2])
    })?;
    drop(good);
    let crash = std::fs::read(dir.join(&crash_name)).map_err(|e| e.to_string())?;
    crate::carry::in_system(to, "updates", |v, at| {
        let f = fresh(v, at, &crash_name)?;
        crate::carry::write_whole(v, f, &crash)
    })?;
    println!(
        "fup: {good_name}, changed.fup, foreign.fup, short.fup and {crash_name} in /system/updates on {}",
        to.display()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_patch_number_goes_up() {
        assert_eq!(super::bump("0.4.0", 1), "0.4.1");
        assert_eq!(super::bump("0.8.0-rc", 2), "0.8.2");
        assert_eq!(super::bump("1", 1), "1.0.1");
    }
}
