// SPDX-License-Identifier: AGPL-3.0-only
//! `cargo xtask pack` and `cargo xtask sign`: the system image, built
//! deterministically (sorted TOC, the commit's time and id, no host paths).

use crate::keys::{self, KeyName};
use crate::util;
use fcore_abi::Flavour;
use fsi::{ImageBuilder, Kind};
use std::path::{Path, PathBuf};
use std::process::Command;

/// The key that signs a flavour's image. Release uses staging until `v0.8.0`.
pub fn signing_key(flavour: Flavour) -> KeyName {
    match flavour {
        Flavour::Release => KeyName::Staging,
        Flavour::Dev | Flavour::E2e => KeyName::Dev,
    }
}

pub fn parse_flavour(s: &str) -> Result<Flavour, String> {
    match s {
        "release" => Ok(Flavour::Release),
        "dev" => Ok(Flavour::Dev),
        "e2e" => Ok(Flavour::E2e),
        _ => Err(format!("unknown flavour {s:?} (release, dev or e2e)")),
    }
}

/// The flavour named by `--flavour X` in `args` (default dev).
pub fn flavour_arg(args: &[String]) -> Result<Flavour, String> {
    match args.iter().position(|a| a == "--flavour") {
        Some(i) => parse_flavour(args.get(i + 1).ok_or("--flavour needs a value")?),
        None => Ok(Flavour::Dev),
    }
}

/// The commit this build comes from: its id and its time (or `SOURCE_DATE_EPOCH`).
pub fn build_facts() -> Result<([u8; 20], u64), String> {
    let root = util::repo_root();
    let id = util::capture(Command::new("git").current_dir(&root).args(["rev-parse", "HEAD"]))?;
    let id: [u8; 20] = util::unhex(id.trim())?.try_into().map_err(|_| "HEAD isn't a SHA-1".to_string())?;
    let time = match std::env::var("SOURCE_DATE_EPOCH") {
        Ok(v) => v.trim().parse().map_err(|_| "SOURCE_DATE_EPOCH isn't a number".to_string())?,
        Err(_) => util::capture(Command::new("git").current_dir(&root).args(["log", "-1", "--format=%ct"]))?
            .trim()
            .parse()
            .map_err(|_| "git log gave no commit time".to_string())?,
    };
    Ok((id, time))
}

/// The fonts every image carries (FR-026), and their licence: stage and the
/// apps get them through the `fonts` grant.
/// The licence texts every image carries in `/system/licenses` (the owner's
/// choice, `docs/legal/decisions-2026-12-05.md` § 5.4), as (name, source):
/// Freally's own, and each outside part's the image holds (the Noto fonts
/// under the OFL; Rust's `core`, `alloc` and `compiler_builtins`, MIT OR
/// Apache-2.0, in every program), with the credits.
pub const LICENCES: &[(&str, &str)] = &[
    ("AGPL-3.0.txt", "LICENSE"),
    ("OFL-1.1.txt", "assets/fonts/noto/OFL.txt"),
    ("Apache-2.0.txt", "licenses/Apache-2.0.txt"),
    ("THIRD-PARTY-NOTICES.md", "THIRD-PARTY-NOTICES.md"),
];

pub const FONTS: &[(&str, Kind)] = &[
    ("NotoSans-Regular.ttf", Kind::Font),
    ("NotoSans-Medium.ttf", Kind::Font),
    ("NotoSans-SemiBold.ttf", Kind::Font),
    ("NotoSansMono-Regular.ttf", Kind::Font),
    ("NotoSansSymbols2-Regular.ttf", Kind::Font),
    ("OFL.txt", Kind::Data),
];

/// Every UI scale the OS offers, in percent (TASK-090A, THE CRISP OS): the
/// image carries the hardware set and the OS's renders at each one, made
/// from the 4x renders, so every picture is drawn 1:1, never scaled.
pub const UI_SCALES: [u32; 9] = [100, 125, 150, 175, 200, 225, 250, 275, 300];

/// The hardware set's pieces the OS draws (`fui::hardware::PIECES`), both
/// themes, as FIMGs at `pct` percent, in one bundle: `dark/<piece>`,
/// `light/<piece>`.
pub fn hardware_bundle(pct: u32) -> Result<Vec<u8>, String> {
    let dir = util::repo_root().join("assets/hardware");
    let mut files: Vec<(String, Vec<u8>)> = Vec::new();
    for theme in ["dark", "light"] {
        for piece in fui::hardware::PIECES {
            let png = std::fs::read(dir.join(theme).join(format!("{piece}.png")))
                .map_err(|e| format!("assets/hardware/{theme}/{piece}.png: {e}"))?;
            let fimg = fimage::fimg::from_png(&png, pct, fui::hardware::RENDER_SCALE, fui::hardware::slice_of(piece))
                .map_err(|e| format!("{theme}/{piece}: {e}"))?;
            files.push((format!("{theme}/{piece}"), fimg));
        }
    }
    let refs: Vec<(&str, &[u8])> = files.iter().map(|(n, b)| (n.as_str(), b.as_slice())).collect();
    Ok(fimage::bundle::build(&refs))
}

/// Packs the flavour's image, unsigned, with `key_id` set for its signing key.
/// `user` lists each user program: its image path, its kind and its built ELF;
/// `extra` manifests (name, text) beyond `manifests/` (the probe's).
pub fn pack(
    flavour: Flavour,
    out: &Path,
    kernel: &Path,
    user: &[(String, Kind, PathBuf)],
    without: &[&str],
    extra: &[(String, String)],
) -> Result<(), String> {
    pack_as(flavour, out, kernel, user, without, extra, fcore_abi::VERSION)
}

/// `pack`, the image naming `version` (an update's, TASK-110).
pub fn pack_as(
    flavour: Flavour,
    out: &Path,
    kernel: &Path,
    user: &[(String, Kind, PathBuf)],
    without: &[&str],
    extra: &[(String, String)],
    version: &str,
) -> Result<(), String> {
    let (build_id, created) = build_facts()?;
    let public = keys::committed_public(signing_key(flavour))?;
    let root = util::repo_root();
    let notice = std::fs::read(root.join("NOTICE")).map_err(|e| format!("NOTICE: {e}"))?;
    let mut b = ImageBuilder::new(flavour as u16, version, build_id, created);
    b.add("/system/version", Kind::Data, 0, format!("Freally OS {version} ({})\n", flavour.name()).into_bytes());
    b.add("/system/NOTICE", Kind::Data, 0, notice);
    for (name, src) in LICENCES {
        let text = std::fs::read(root.join(src)).map_err(|e| format!("{src}: {e}"))?;
        b.add(&format!("/system/licenses/{name}"), Kind::Data, 0, text);
    }
    for (file, kind) in FONTS {
        let bytes = std::fs::read(root.join("assets/fonts/noto").join(file)).map_err(|e| format!("{file}: {e}"))?;
        b.add(&format!("/system/fonts/{file}"), *kind, 0, bytes);
    }
    for pct in UI_SCALES {
        b.add(&format!("/system/assets/hardware-{pct}.fbnd"), Kind::Asset, 0, hardware_bundle(pct)?);
        b.add(&format!("/system/assets/os-{pct}.fbnd"), Kind::Asset, 0, crate::sync_os::os_bundle(pct)?);
    }
    for (stem, bundle) in crate::sync_os::wallpaper_bundles()? {
        b.add(&format!("/system/assets/os-{stem}.fbnd"), Kind::Asset, 0, bundle);
    }
    let elf = std::fs::read(kernel).map_err(|e| format!("{}: {e} (build it: cargo xtask build)", kernel.display()))?;
    b.add("/system/kernel", Kind::Kernel, 0, elf);
    for (path, kind, elf) in user {
        let bytes = std::fs::read(elf).map_err(|e| format!("{}: {e}", elf.display()))?;
        b.add(path, *kind, 0, bytes);
    }
    let set = kept(flavour, without)?;
    for (name, text) in set.into_iter().chain(extra.iter().cloned()) {
        let m = fsvc::parse(&text).map_err(|e| format!("manifests/{name}.svc: {e}"))?;
        if !user.iter().any(|(p, ..)| *p == m.binary) {
            return Err(format!("manifests/{name}.svc names {}, which this image doesn't carry", m.binary));
        }
        b.add(&format!("/system/manifests/{name}.svc"), Kind::Manifest, 0, text.into_bytes());
    }
    let image = b.build(&public)?;
    std::fs::write(out, image).map_err(|e| format!("can't write {}: {e}", out.display()))
}

/// The programs a flavour's image carries: those its manifests name, so a
/// dev- or e2e-only program never reaches a release image (FR-037); less the
/// services `without` names (a test image's).
pub fn programs_for(flavour: Flavour, without: &[&str]) -> Result<Vec<&'static crate::build::UserProgram>, String> {
    let mut binaries = Vec::new();
    for (name, text) in kept(flavour, without)? {
        binaries.push(fsvc::parse(&text).map_err(|e| format!("manifests/{name}.svc: {e}"))?.binary);
    }
    Ok(crate::build::PROGRAMS.iter().filter(|p| binaries.iter().any(|b| b == p.path)).collect())
}

/// A test image's manifests: the flavour's, less `without`, and less every
/// service that waits (`after`) for one left out, so the set still starts
/// (an image without stage has no Brain, Welcome or Login either).
fn kept(flavour: Flavour, without: &[&str]) -> Result<Vec<(String, String)>, String> {
    let all = manifests(flavour)?;
    let mut parsed = Vec::new();
    for (name, text) in &all {
        let m = fsvc::parse(text).map_err(|e| format!("manifests/{name}.svc: {e}"))?;
        parsed.push((name.clone(), m.after));
    }
    let keep = prune(&parsed, without);
    Ok(all.into_iter().filter(|(n, _)| keep.contains(n)).collect())
}

/// The names kept from `(name, after)` once `without` is gone, and with it
/// anything waiting on what's gone, until nothing more goes.
fn prune(set: &[(String, Vec<String>)], without: &[&str]) -> Vec<String> {
    let mut keep: Vec<String> = set.iter().map(|(n, _)| n.clone()).filter(|n| !without.contains(&n.as_str())).collect();
    loop {
        let before = keep.clone();
        keep.retain(|n| {
            set.iter().find(|(m, _)| m == n).is_none_or(|(_, after)| after.iter().all(|a| before.contains(a)))
        });
        if keep.len() == before.len() {
            return keep;
        }
    }
}

/// The manifests (`manifests/*.svc`) whose `flavours` include `flavour`, checked
/// as a set (unique names and binaries, every `after` known, no cycle): each
/// one's name (its file name) and text.
pub fn manifests(flavour: Flavour) -> Result<Vec<(String, String)>, String> {
    let dir = util::repo_root().join("manifests");
    let mut all = Vec::new();
    let mut rd: Vec<_> = std::fs::read_dir(&dir).map_err(|e| format!("{}: {e}", dir.display()))?.flatten().collect();
    rd.sort_by_key(|e| e.file_name());
    for e in rd {
        let p = e.path();
        if p.extension().and_then(|x| x.to_str()) != Some("svc") {
            continue;
        }
        let stem = p.file_stem().and_then(|s| s.to_str()).unwrap_or("").to_string();
        let text = std::fs::read_to_string(&p).map_err(|e| format!("{}: {e}", p.display()))?;
        let m = fsvc::parse(&text).map_err(|e| format!("manifests/{stem}.svc: {e}"))?;
        if m.name != stem {
            return Err(format!("manifests/{stem}.svc is named {}; the file and the name must match", m.name));
        }
        all.push((m, text));
    }
    let set: Vec<fsvc::Manifest> = all.iter().map(|(m, _)| m.clone()).collect();
    fsvc::check_set(&set)?;
    let want = match flavour {
        Flavour::Release => fsvc::Flavour::Release,
        Flavour::Dev => fsvc::Flavour::Dev,
        Flavour::E2e => fsvc::Flavour::E2e,
    };
    Ok(all.into_iter().filter(|(m, _)| m.flavours.contains(&want)).map(|(m, t)| (m.name, t)).collect())
}

/// Signs the image at `path` in place with `key`.
pub fn sign(path: &Path, key: KeyName) -> Result<(), String> {
    let seed = keys::load_seed(key)?;
    let mut image = std::fs::read(path).map_err(|e| format!("can't read {}: {e}", path.display()))?;
    fsi::sign(&mut image, &seed).map_err(|e| format!("can't sign {}: {}", path.display(), e.describe()))?;
    std::fs::write(path, &image).map_err(|e| e.to_string())
}

pub fn pack_cmd(args: &[String]) -> Result<(), String> {
    let flavour = flavour_arg(args)?;
    let out = match args.iter().position(|a| a == "--out") {
        Some(i) => args.get(i + 1).ok_or("--out needs a path")?.into(),
        None => util::target_dir().join("freally").join(flavour.name()).join("SYSTEM_A.FSI"),
    };
    let out: std::path::PathBuf = out;
    if let Some(dir) = out.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let user = crate::build::build_user(&programs_for(flavour, &[])?, flavour)?;
    pack(flavour, &out, &crate::build::kernel_path(), &user, &[], &[])?;
    println!("pack: {} (unsigned, for the {} key)", out.display(), signing_key(flavour).as_str());
    Ok(())
}

pub fn sign_cmd(args: &[String]) -> Result<(), String> {
    let path = args.first().ok_or("cargo xtask sign <image> --key dev|staging|release")?;
    let key = match crate::util::flag(args, "--key") {
        Some("dev") => KeyName::Dev,
        Some("staging") => KeyName::Staging,
        // The release key, from its drive, opened with its passphrase
        // (TASK-109, FR-051).
        Some("release") => return crate::ceremony::sign_release(args),
        _ => return Err("--key dev|staging|release".into()),
    };
    sign(Path::new(path), key)?;
    println!("sign: {path} signed with the {} key", key.as_str());
    Ok(())
}

#[cfg(test)]
mod tests {
    /// Every licence the image owes is on it: Freally's own (AGPL-3.0), the
    /// fonts' (OFL-1.1), Rust's libraries' (Apache-2.0), and the credits;
    /// each text is the licence it is named for.
    #[test]
    fn every_licence_the_image_owes_is_carried() {
        let has = |name: &str, heading: &str| {
            let (_, src) = super::LICENCES.iter().find(|(n, _)| *n == name).unwrap_or_else(|| panic!("no {name}"));
            let text = std::fs::read_to_string(crate::util::repo_root().join(src)).unwrap();
            assert!(text.contains(heading), "{name} isn't {heading}");
        };
        has("AGPL-3.0.txt", "GNU AFFERO GENERAL PUBLIC LICENSE");
        has("OFL-1.1.txt", "SIL OPEN FONT LICENSE Version 1.1");
        has("Apache-2.0.txt", "Apache License");
        has("THIRD-PARTY-NOTICES.md", "Rust `core`");
    }

    use super::prune;

    #[test]
    fn what_waits_on_a_service_left_out_goes_too() {
        let s = |n: &str, after: &[&str]| (n.to_string(), after.iter().map(|a| a.to_string()).collect::<Vec<_>>());
        let set = [
            s("logger", &[]),
            s("stage", &["logger"]),
            s("brain", &["logger", "stage"]),
            s("login", &["stage", "accounts"]),
            s("accounts", &["logger"]),
            s("later", &["brain"]),
        ];
        assert_eq!(prune(&set, &["stage"]), ["logger", "accounts"], "brain, login, and what waits on brain");
        assert_eq!(prune(&set, &[]).len(), 6);
    }
}
