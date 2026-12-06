// SPDX-License-Identifier: AGPL-3.0-only
//! The gates that read the tree's contents:
//!
//! - **no-AI** (charter rule 2): no model or inference crate, no model file;
//! - **denylist**: no other company's product names in UI strings or the site,
//!   and the fleet's three scrubbed names nowhere at all (matched by hash, so the
//!   names themselves are never written here);
//! - **SPDX**: every source file starts with `SPDX-License-Identifier: AGPL-3.0-only`
//!   (the code's licence since 2026-12-04; GPL-3.0-only before);
//! - **private-docs** (Freally Handscore's rules, ported): the site holds no
//!   planning doc or its fingerprints. The planning docs themselves live in this
//!   repository, public with the code, since 2026-11-30 (the owner's word, after
//!   they were lost with the folder that had kept them only on one PC).

use crate::util;
use std::path::{Path, PathBuf};

/// Crate names that mean a model or inference runtime.
const AI_CRATES: &[&str] = &[
    "tch",
    "torch",
    "torch-sys",
    "ort",
    "onnxruntime",
    "onnx",
    "tract-onnx",
    "candle-core",
    "candle-nn",
    "llama-cpp",
    "llama_cpp",
    "llm",
    "ggml",
    "whisper-rs",
    "rust-bert",
    "tokenizers",
    "safetensors",
    "hf-hub",
    "tensorflow",
    "burn",
    "async-openai",
    "openai",
    "anthropic",
    "ollama-rs",
    "mistralrs",
    "kalosm",
];
/// File extensions that mean model weights.
const AI_EXTENSIONS: &[&str] =
    &["onnx", "gguf", "ggml", "safetensors", "pt", "pth", "ckpt", "tflite", "mlmodel", "h5", "pb"];

/// Product names that never appear in Freally OS's UI or site (THE APP REGISTER).
/// The words a program shows, as written in its Rust: every string literal,
/// a line at a time (a quote in a comment pairs within its own line). The
/// denylist reads these, so an app's own screens are checked, not only
/// the string catalogs.
fn literals(text: &str) -> Vec<&str> {
    let mut out = Vec::new();
    for line in text.lines() {
        let b = line.as_bytes();
        let mut i = 0;
        while i < b.len() {
            match b[i] {
                // A char literal: '"' and '\'' are no string's start.
                b'\'' if b.get(i + 1) == Some(&b'\\') && b.get(i + 3) == Some(&b'\'') => i += 4,
                b'\'' if b.get(i + 2) == Some(&b'\'') => i += 3,
                b'"' => {
                    let start = i + 1;
                    let mut j = start;
                    while j < b.len() && b[j] != b'"' {
                        j += if b[j] == b'\\' { 2 } else { 1 };
                    }
                    out.push(&line[start..j.min(b.len())]);
                    i = j + 1;
                }
                _ => i += 1,
            }
        }
    }
    out
}

/// What no screen may say: another's product or mark (`PRODUCT_NAMES`), or
/// a phrase lifted from another system's dialogs (decisions-2026-12-05 § 5.3).
fn denied_in(text: &str) -> Vec<&'static str> {
    PRODUCT_NAMES.iter().chain(LIFTED_PHRASES).filter(|n| text.contains(*n)).copied().collect()
}

/// Windows File Explorer's dialog phrases the copy dialog once used word for
/// word (decisions-2026-12-05 § 5.3): never again on a screen.
const LIFTED_PHRASES: &[&str] = &[
    "Replace or Skip Files",
    "Replace the file in the destination",
    "Replace the files in the destination",
    "Let me decide for each file",
    "The destination already has a file named",
    "Do this for all conflicts",
    "Which files do you want to keep",
];

const PRODUCT_NAMES: &[&str] = &[
    "PowerPoint",
    "Excel",
    "Microsoft Word",
    "MS Word",
    "OneNote",
    "Outlook",
    "Keynote",
    "Google Docs",
    "Google Sheets",
    "Google Slides",
    "Photoshop",
    "Notepad++",
    "iWork",
    "Microsoft 365",
    "Office 365",
    // The Bluetooth SIG's mark: the feature is "wireless keyboards, mice and
    // headphones" (owner instruction 19; decisions-2026-12-05 § 4.9, § 8).
    "Bluetooth",
];
/// SHA-256 of the fleet's three scrubbed names, lowercase (never written out).
const SCRUBBED: &[&str] = &[
    "4d9de43a230a3820007d0f2c0faa5559f7d259be2479b6c4900738dd6c127906",
    "0c3b42b9709411c48b2ef80d8c3f499caaafba1fba6eb654c15aa8d17d74e458",
    "1da0672bd372f181d79fd5391aaeda10d256ebfd95ddb09ab9b51e52affbdbfc",
];
/// The one allowed use: the instrument "Starlight Piano" / `PianoStarlight`.
const SCRUBBED_EXCEPTION_NEXT: &str = "piano";

/// Names a planning doc has: no file on the site may have one.
const PRIVATE_PATTERNS: &[&str] = &[
    "roadmap",
    "build-prompts",
    "prd.md",
    "product-vision",
    "gtm.md",
    // FreallyFS's format spec (TASK-093): private until the format is public.
    "ffs-format.md",
    "vision.json",
    "live-to-do",
    // The handoff note (HANDOFF.md, HANDOFF-*.md), never the bootloader's
    // `handoff.rs`.
    "handoff.md",
    "handoff-",
    "claude.md",
    "docs/research/",
    "private/",
];

fn tracked() -> Result<Vec<PathBuf>, String> {
    util::git_files()
}

fn is_text(p: &Path) -> bool {
    matches!(
        p.extension().and_then(|e| e.to_str()).unwrap_or(""),
        "rs" | "toml" | "md" | "json" | "ps1" | "sh" | "mjs" | "js" | "html" | "css" | "txt" | "ron" | "ld" | "yml"
    ) || p.file_name().is_some_and(|n| n == "Dockerfile" || n.to_string_lossy().ends_with(".Dockerfile"))
}

pub fn no_ai() -> Result<String, String> {
    let root = util::repo_root();
    let mut found = Vec::new();
    let lock = std::fs::read_to_string(root.join("Cargo.lock")).unwrap_or_default();
    for line in lock.lines() {
        if let Some(name) = line.trim().strip_prefix("name = ") {
            let name = name.trim_matches('"');
            if AI_CRATES.contains(&name) {
                found.push(format!("crate {name}"));
            }
        }
    }
    let files = tracked()?;
    for f in &files {
        if let Some(ext) = f.extension().and_then(|e| e.to_str())
            && AI_EXTENSIONS.contains(&ext.to_ascii_lowercase().as_str())
        {
            found.push(format!("model file {}", f.display()));
        }
    }
    if found.is_empty() {
        Ok(format!("{} files, no model or inference code", files.len()))
    } else {
        Err(found.join(", "))
    }
}

/// Lower-case word tokens of `text`, letters only.
fn words(text: &str) -> Vec<String> {
    text.split(|c: char| !c.is_alphabetic()).filter(|w| !w.is_empty()).map(|w| w.to_lowercase()).collect()
}

fn scrubbed_in(text: &str) -> bool {
    let w = words(text);
    w.iter().enumerate().any(|(i, word)| {
        let h = util::hex(&fcrypto::sha2::sha256(word.as_bytes()));
        SCRUBBED.contains(&h.as_str()) && w.get(i + 1).map(String::as_str) != Some(SCRUBBED_EXCEPTION_NEXT)
    })
}

pub fn denylist() -> Result<String, String> {
    let root = util::repo_root();
    let mut found = Vec::new();
    let files = tracked()?;
    // The scrubbed names: nowhere in the tree (text files), not even in comments.
    for f in files.iter().filter(|f| is_text(f)) {
        let text = std::fs::read_to_string(root.join(f)).unwrap_or_default();
        if scrubbed_in(&text) {
            found.push(format!("a scrubbed name in {}", f.display()));
        }
    }
    // Product names: in what the user reads (screens, string catalogs, the site).
    // The site is its own repository (ignored here), so it's read from disk.
    let mut ui: Vec<PathBuf> = files
        .iter()
        .filter(|f| {
            let s = f.to_string_lossy();
            s.starts_with("lib/fscreen/") || s.starts_with("assets/strings/")
        })
        .cloned()
        .collect();
    let mut site = Vec::new();
    util::walk(&util::site_dir(), &mut site);
    for f in site.into_iter().filter(|f| is_text(f)) {
        let text = std::fs::read_to_string(&f).unwrap_or_default();
        if scrubbed_in(&text) {
            found.push(format!("a scrubbed name in {}", f.display()));
        }
        ui.push(f.strip_prefix(&root).map(PathBuf::from).unwrap_or(f));
    }
    for f in &ui {
        let text = std::fs::read_to_string(root.join(f)).unwrap_or_default();
        for name in denied_in(&text) {
            found.push(format!("{name:?} in {}", f.display()));
        }
    }
    // Every program's own words: the string literals of the apps, services,
    // libraries and drivers.
    let code: Vec<&PathBuf> = files
        .iter()
        .filter(|f| {
            let s = f.to_string_lossy();
            s.ends_with(".rs") && ["apps/", "services/", "lib/", "drivers/"].iter().any(|d| s.starts_with(d))
        })
        .collect();
    for f in &code {
        let text = std::fs::read_to_string(root.join(f)).unwrap_or_default();
        for name in literals(&text).into_iter().flat_map(denied_in) {
            found.push(format!("{name:?} in a string of {}", f.display()));
        }
    }
    if found.is_empty() {
        Ok(format!(
            "{} files clean, {} of them user-facing, {} programs' strings read",
            files.len(),
            ui.len(),
            code.len()
        ))
    } else {
        Err(found.join(", "))
    }
}

pub fn spdx() -> Result<String, String> {
    let root = util::repo_root();
    let mut missing = Vec::new();
    let mut n = 0;
    for f in tracked()? {
        let ext = f.extension().and_then(|e| e.to_str()).unwrap_or("");
        let source = matches!(ext, "rs" | "toml" | "ps1" | "sh" | "mjs" | "js" | "ld" | "ron")
            || f.file_name().is_some_and(|n| n.to_string_lossy().ends_with("Dockerfile"));
        if !source {
            continue;
        }
        n += 1;
        let text = std::fs::read_to_string(root.join(&f)).unwrap_or_default();
        if !text.lines().take(5).any(|l| l.contains("SPDX-License-Identifier: AGPL-3.0-only")) {
            missing.push(f.display().to_string());
        }
    }
    if missing.is_empty() {
        Ok(format!("{n} source files"))
    } else {
        Err(format!("no SPDX line: {}", missing.join(", ")))
    }
}

/// What a file in the docs site's repository may be, by its name: a planning
/// doc never; Markdown stays in the repository (Freally Bugs' `publish.py`
/// publishes no Markdown the site's entry doesn't name, and the OS's names
/// none), so only what is published is read for planning text.
#[derive(Debug, PartialEq)]
enum SiteFile {
    PlanningDoc,
    Unpublished,
    Published,
}

fn site_file(name: &str) -> SiteFile {
    if PRIVATE_PATTERNS.iter().any(|p| name.contains(p)) {
        SiteFile::PlanningDoc
    } else if name.ends_with(".md") {
        SiteFile::Unpublished
    } else {
        SiteFile::Published
    }
}

pub fn private_docs() -> Result<String, String> {
    let mut found = Vec::new();
    let site = util::site_dir();
    let mut site_files = 0;
    if site.is_dir() {
        let mut all = Vec::new();
        util::walk(&site, &mut all);
        let markers: &[(&str, &str)] =
            &[("TASK-", "a task id"), ("PLAID", "the planning tool"), ("Open Question", "an Open Question")];
        for f in all {
            let rel = f.strip_prefix(&site).unwrap_or(&f).display().to_string();
            let name = f.file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default();
            if rel.starts_with(".git/") || rel.contains("/.git/") {
                continue;
            }
            site_files += 1;
            match site_file(&name) {
                SiteFile::PlanningDoc => {
                    found.push(format!("{rel} is a planning doc"));
                    continue;
                }
                SiteFile::Unpublished => continue,
                SiteFile::Published => {}
            }
            if is_text(&f) {
                let text = std::fs::read_to_string(&f).unwrap_or_default();
                for (m, what) in markers {
                    if text.contains(m) {
                        found.push(format!("{rel} carries {what}"));
                    }
                }
                let lower = text.to_lowercase();
                for p in [
                    "product-roadmap",
                    "product-vision",
                    "build-prompts",
                    "live-to-do",
                    "prd.md",
                    "gtm.md",
                    "vision.json",
                ] {
                    if lower.contains(p) {
                        found.push(format!("{rel} names {p}"));
                    }
                }
            }
        }
    }
    if found.is_empty() {
        Ok(format!("site: {}", if site.is_dir() { format!("{site_files} files clean") } else { "none yet".into() }))
    } else {
        Err(found.join("; "))
    }
}

#[cfg(test)]
mod tests {
    /// An app's own screens are read: a name or a lifted phrase in a string
    /// literal is found; the same words outside quotes are not the screen's.
    #[test]
    fn the_apps_own_strings_are_read_for_names_and_lifted_phrases() {
        use super::{denied_in, literals};
        let code = "fn f(w: &mut W) {\n    w.say(\"Pair your Bluetooth headset\");\n    w.say(\"Let me decide for each file\"); // a 'quote\n    let q = '\"'; // Outlook in a comment\n}\n";
        let found: Vec<&str> = literals(code).into_iter().flat_map(denied_in).collect();
        assert_eq!(found, ["Bluetooth", "Let me decide for each file"]);
        assert!(denied_in("A file called x is already there.").is_empty());
    }

    /// The site repository's own Markdown (README, its legal register) stays
    /// there; a planning doc is refused wherever it is; the pages are read.
    #[test]
    fn the_site_repositorys_own_markdown_is_never_published_and_passes() {
        use super::{SiteFile, site_file};
        assert_eq!(site_file("readme.md"), SiteFile::Unpublished);
        assert_eq!(site_file("legal-review.md"), SiteFile::Unpublished);
        assert_eq!(site_file("product-roadmap.md"), SiteFile::PlanningDoc);
        assert_eq!(site_file("prd.md"), SiteFile::PlanningDoc);
        assert_eq!(site_file("index.html"), SiteFile::Published);
    }

    use super::*;

    #[test]
    fn the_scrubbed_names_are_caught_by_hash_and_the_instrument_is_allowed() {
        // Build the words at run time, so this file never holds them either.
        let star = ["star", "light"].concat();
        assert!(scrubbed_in(&format!("a {star} pad")));
        assert!(scrubbed_in(&format!("A {} PAD", star.to_uppercase())));
        assert!(!scrubbed_in(&format!("the {star} piano")));
        assert!(!scrubbed_in("PianoStarlight is one token"));
        assert!(!scrubbed_in("nothing here"));
    }
}
