// SPDX-License-Identifier: AGPL-3.0-only
//! `cargo xtask release-local` and `cargo xtask target-clean` (closeout steps 9
//! and 10; THE END-TO-END RELEASE BUILD).
//!
//! `release-local` refuses unless the tree is clean and HEAD carries the tag
//! `vX.Y.Z` of the workspace version. It builds the release flavour (signed with
//! the staging key until `v0.8.0`), verifies the exact files as a release
//! bootloader would, boots them in QEMU/KVM five times, runs the release
//! image's CDP subset, and writes `target/release/Freally-OS-vX.Y.Z/` with
//! `SHA256SUMS.txt` and `RELEASE.json`. Nothing is published: the folder stays
//! on this machine (step 9).
//!
//! `--rehearsal` proves the path on an untagged tree into
//! `Freally-OS-vX.Y.Z-rehearsal/`, named so it can't be mistaken for a release.

use crate::run::{self, VmOptions};
use crate::{build, keys, util};
use fcore_abi::Flavour;
use fjson::Value;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

pub fn releases_dir() -> PathBuf {
    util::repo_root().join("target/release")
}

fn git(args: &[&str]) -> Result<String, String> {
    util::capture(Command::new("git").current_dir(util::repo_root()).args(args)).map(|s| s.trim().to_string())
}

/// The tree committed and HEAD tagged with this version: release-local and
/// the release key's signing (FR-051) take nothing else.
pub fn committed_and_tagged() -> Result<(), String> {
    let tag = format!("v{}", fcore_abi::VERSION);
    if !git(&["status", "--porcelain"])?.is_empty() {
        return Err("the tree isn't clean: only a committed, tagged tree is released".into());
    }
    if !git(&["tag", "--points-at", "HEAD"])?.lines().any(|t| t.trim() == tag) {
        return Err(format!("HEAD isn't tagged {tag}; tag the rung first (closeout step 8)"));
    }
    Ok(())
}

/// Boots the exact files once; the wall time to the title, or why not.
fn boot_once(o: &VmOptions, b: &build::Built) -> Result<f64, String> {
    let start = Instant::now();
    let mut vm = run::start_built(o, b)?;
    let result = loop {
        let log = std::fs::read_to_string(o.com1_log()).unwrap_or_default();
        if log.contains("freally-boot: showing the title") {
            break if log.contains(&format!("verified Freally OS {} (release)", fcore_abi::VERSION)) {
                Ok(start.elapsed().as_secs_f64())
            } else {
                Err("the title showed without a verified release image".to_string())
            };
        }
        if log.contains("ERROR") {
            break Err(format!("COM1: {}", log.lines().find(|l| l.contains("ERROR")).unwrap_or("")));
        }
        if start.elapsed() > Duration::from_secs(60) {
            break Err("no title within 60 s".into());
        }
        std::thread::sleep(Duration::from_millis(50));
    };
    let _ = vm.kill();
    let _ = vm.wait();
    result
}

/// `image` (built for another key) re-keyed for `trusted`, signed with `seed`,
/// then checked as a release bootloader holding `trusted` alone would check
/// it: the signed bytes, or why not (a seed that isn't `trusted`'s refused).
pub fn sign_for_release(image: &[u8], seed: &[u8; 32], trusted: &[u8; 32]) -> Result<Vec<u8>, String> {
    let mut signed = image.to_vec();
    fsi::rekey(&mut signed, trusted).map_err(|e| format!("the release image: {}", e.describe()))?;
    fsi::sign(&mut signed, seed)
        .map_err(|e| format!("the key opened isn't the release key boot/src/keys.rs holds ({})", e.describe()))?;
    fsi::verify(&signed, &[*trusted])
        .map_err(|e| format!("the signed image fails the release key's check: {}", e.describe()))?;
    Ok(signed)
}

pub fn release_local_cmd(args: &[String]) -> Result<(), String> {
    let rehearsal = args.iter().any(|a| a == "--rehearsal");
    let version = fcore_abi::VERSION;
    let tag = format!("v{version}");
    let head = git(&["rev-parse", "HEAD"])?;
    // Nothing flagged is released (TASK-LEGAL1), rehearsal or not.
    crate::legal::check()?;
    if !rehearsal {
        committed_and_tagged()?;
    }

    // 1–2. Build the release flavour, and sign it with the key a release
    // bootloader trusts: once the key ceremony's K5 has committed the release
    // key, that key, opened from its drive with the owner's passphrase
    // (`--from <the release key drive's folder>`, typed in this terminal);
    // until then the staging key the build signs with.
    let b = build::build(Flavour::Release)?;
    let efi = std::fs::read(&b.efi).map_err(|e| e.to_string())?;
    let built = std::fs::read(&b.image).map_err(|e| e.to_string())?;
    let (image, trusted, signed_with) = match keys::committed_release()? {
        Some(release) => {
            let mut seed = crate::ceremony::load(args)?;
            let signed = sign_for_release(&built, &seed, &release);
            seed.fill(0);
            (signed?, release, "release")
        }
        None => (built, keys::committed_public(keys::KeyName::Staging)?, "staging"),
    };

    // 3. Verify the exact files as a release bootloader would: its one key.
    let v = fsi::verify(&image, &[trusted])
        .map_err(|e| format!("the release image fails verification: {}", e.describe()))?;
    if v.header.flavour != Flavour::Release as u16 {
        return Err("the release image isn't the release flavour".into());
    }
    println!("▶ verify … pass (0.0s)\n    the release image verifies against the {signed_with} key alone");
    // What the boots and the CDP subset run: these exact bytes.
    let staged = util::target_dir().join("release-local");
    std::fs::create_dir_all(&staged).map_err(|e| e.to_string())?;
    let staged = staged.join("SYSTEM_A.FSI");
    std::fs::write(&staged, &image).map_err(|e| format!("{}: {e}", staged.display()))?;

    // 4. Boot the exact files five times under KVM.
    let mut o = VmOptions::new(Flavour::Release, "release-check");
    o.headless = true;
    o.port_offset = 300;
    o.image_override = Some(staged.clone());
    let mut times = Vec::new();
    for i in 1..=5 {
        let t = boot_once(&o, &b).map_err(|e| format!("boot {i} of 5: {e}"))?;
        times.push(t);
    }
    times.sort_by(|a, b| a.total_cmp(b));
    let median = times[2];
    println!(
        "▶ five boots … pass ({:.1}s)\n    QEMU start to the title, median {:.0} ms (firmware included; `cargo xtask boot-check` times B0→S4)",
        times.iter().sum::<f64>(),
        median * 1000.0
    );

    // 5. The release image's CDP subset (QMP only): the title, pixel for pixel.
    crate::cdp::cdp_cmd(&[
        "--os".into(),
        "--only=boot.release".into(),
        format!("--release-image={}", staged.display()),
    ])?;

    // 6. The folder, checksums and RELEASE.json.
    let name = if rehearsal { format!("Freally-OS-{tag}-rehearsal") } else { format!("Freally-OS-{tag}") };
    let dir = releases_dir().join(&name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let files = [("BOOTX64.EFI", &efi), ("SYSTEM_A.FSI", &image)];
    let mut sums = String::new();
    for (n, data) in files {
        std::fs::write(dir.join(n), data).map_err(|e| e.to_string())?;
        sums.push_str(&format!("{}  {n}\n", util::hex(&fcrypto::sha2::sha256(data))));
    }
    std::fs::write(dir.join("SHA256SUMS.txt"), &sums).map_err(|e| e.to_string())?;
    let created = git(&["log", "-1", "--format=%cI"])?;
    let release = Value::obj([
        ("product", "Freally OS".into()),
        ("version", version.into()),
        ("tag", tag.clone().into()),
        ("rehearsal", rehearsal.into()),
        ("commit", head.into()),
        ("committed", created.into()),
        ("flavour", "release".into()),
        ("signed_with", signed_with.into()),
        ("layout", "files (\\EFI\\BOOT\\BOOTX64.EFI, \\FREALLY\\SYSTEM_A.FSI)".into()),
        ("boot_to_title_ms_median", ((median * 1000.0).round() as i64).into()),
        (
            "files",
            Value::Arr(
                files
                    .iter()
                    .map(|(n, d)| {
                        Value::obj([
                            ("name", (*n).into()),
                            ("bytes", d.len().into()),
                            ("sha256", util::hex(&fcrypto::sha2::sha256(d)).into()),
                        ])
                    })
                    .collect(),
            ),
        ),
    ]);
    std::fs::write(dir.join("RELEASE.json"), release.to_json() + "\n").map_err(|e| e.to_string())?;
    println!(
        "release-local: {} ({})",
        dir.display(),
        if rehearsal { "a rehearsal, not a release" } else { "kept off GitHub" }
    );
    print!("{sums}");
    Ok(())
}

/// Every file `SHA256SUMS.txt` lists is present and matches.
pub fn verify_release_dir(dir: &Path) -> Result<usize, String> {
    let sums = std::fs::read_to_string(dir.join("SHA256SUMS.txt"))
        .map_err(|_| format!("{}: no SHA256SUMS.txt", dir.display()))?;
    let mut n = 0;
    for line in sums.lines().filter(|l| !l.trim().is_empty()) {
        let (hash, name) = line.split_once("  ").ok_or_else(|| format!("{}: a bad SHA256SUMS line", dir.display()))?;
        let data = std::fs::read(dir.join(name)).map_err(|_| format!("{}: {name} is missing", dir.display()))?;
        if util::hex(&fcrypto::sha2::sha256(&data)) != hash {
            return Err(format!("{}: {name} doesn't match its checksum", dir.display()));
        }
        n += 1;
    }
    Ok(n)
}

pub fn target_clean_cmd(_args: &[String]) -> Result<(), String> {
    // Refuse if any kept release is incomplete: deleting the cache must never cost one.
    let releases = releases_dir();
    let mut kept = Vec::new();
    if let Ok(rd) = std::fs::read_dir(&releases) {
        for e in rd.flatten() {
            let n = e.file_name().to_string_lossy().into_owned();
            if n.starts_with("Freally-OS-v") && e.path().is_dir() {
                let files = verify_release_dir(&e.path())?;
                kept.push(format!("{n} ({files} files verified)"));
            }
        }
    }
    // The repository's target/: everything but the release folders.
    let target = util::repo_root().join("target");
    if let Ok(rd) = std::fs::read_dir(&target) {
        for e in rd.flatten() {
            if e.file_name() == "release" {
                if let Ok(inner) = std::fs::read_dir(e.path()) {
                    for f in inner.flatten() {
                        if !f.file_name().to_string_lossy().starts_with("Freally-OS-v") {
                            remove(&f.path())?;
                        }
                    }
                }
            } else if kept_in_target(&e.file_name().to_string_lossy()) {
                kept.push(format!("{} (whole)", e.path().display()));
            } else {
                remove(&e.path())?;
            }
        }
    }
    // The WSL build cache, all of it (the next build is a cold build).
    let cache = util::target_dir();
    let freed = du(&cache);
    if cache.starts_with(util::repo_root()) {
        return Err("CARGO_TARGET_DIR is inside the repository; refusing to delete it".into());
    }
    let _ = std::fs::remove_dir_all(&cache);
    println!(
        "target-clean: pruned {} ({:.1} GB); kept {}",
        cache.display(),
        freed as f64 / 1e9,
        if kept.is_empty() { "no releases".to_string() } else { kept.join(", ") }
    );
    Ok(())
}

/// What `target-clean` leaves whole in the repository's `target/` (besides
/// the release folders in `target/release/`): the films, made once and kept
/// until the owner approves them for the site; the 2026-11-26 clean took the
/// first ones with the build cache.
fn kept_in_target(name: &str) -> bool {
    name == "films"
}

fn remove(p: &Path) -> Result<(), String> {
    if p.is_dir() { std::fs::remove_dir_all(p) } else { std::fs::remove_file(p) }
        .map_err(|e| format!("{}: {e}", p.display()))
}

fn du(p: &Path) -> u64 {
    let mut files = Vec::new();
    util::walk_all(p, &mut files);
    files.iter().filter_map(|f| std::fs::metadata(f).ok()).map(|m| m.len()).sum()
}

#[cfg(test)]
mod clean_tests {
    #[test]
    fn target_clean_keeps_the_films() {
        assert!(super::kept_in_target("films"));
        for gone in ["debug", "x86_64-freally", "showcase", "keys.rs.with-release-key-2026-12-05"] {
            assert!(!super::kept_in_target(gone), "{gone}");
        }
    }
}

#[cfg(test)]
mod release_key_tests {
    use super::sign_for_release;

    /// A small image built for one key (as a release build is, for staging).
    fn built_for(public: &[u8; 32]) -> Vec<u8> {
        let mut b = fsi::ImageBuilder::new(0, "0.0.1", [7; 20], 1);
        b.add("/system/version", fsi::Kind::Data, 0, b"0.0.1".to_vec());
        b.build(public).unwrap()
    }

    /// A release image re-keyed and signed with the release key verifies
    /// against that key alone; a seed that isn't the trusted key's is refused.
    #[test]
    fn an_image_signed_for_release_verifies_against_the_release_key_alone() {
        let staging = fcrypto::ed25519::public_key(&[5u8; 32]);
        let image = built_for(&staging);
        let seed = [9u8; 32];
        let release = fcrypto::ed25519::public_key(&seed);
        let signed = sign_for_release(&image, &seed, &release).expect("signed and verified");
        assert!(fsi::verify(&signed, &[release]).is_ok(), "the release key's");
        assert!(fsi::verify(&signed, &[staging]).is_err(), "not the staging key's any more");
        assert!(sign_for_release(&image, &[8u8; 32], &release).is_err(), "another seed refused");
    }
}
