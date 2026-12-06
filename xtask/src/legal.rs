// SPDX-License-Identifier: AGPL-3.0-only
//! The legal gate (TASK-LEGAL1; the owner's rule *Always legal, always
//! disclosed*, 2026-11-30): nothing flagged is released. `cargo xtask legal`
//! reads `docs/legal-review.md`'s register (every Markdown table with a
//! `Verdict` column) and refuses while any row's verdict is *flagged*.
//! `release-local`, `site-build` and `ci` run it first.

use crate::util;

/// Every register row that isn't cleared, by its first cell other than the
/// verdict: a verdict of `flagged`, or one that isn't exactly `cleared`,
/// `changed` or `flagged` (named with it: a verdict half one thing and half
/// another is open, never quietly passed).
pub fn open_flags(text: &str) -> Vec<String> {
    let mut flags = Vec::new();
    let mut verdict_at: Option<usize> = None;
    for line in text.lines() {
        let line = line.trim();
        if !line.starts_with('|') {
            verdict_at = None;
            continue;
        }
        let cells: Vec<&str> = line.trim_matches('|').split('|').map(str::trim).collect();
        if cells.iter().all(|c| !c.is_empty() && c.chars().all(|ch| matches!(ch, '-' | ':'))) {
            continue;
        }
        match verdict_at {
            None => verdict_at = cells.iter().position(|c| plain(c).eq_ignore_ascii_case("verdict")),
            Some(at) => {
                let verdict = cells.get(at).map_or("", |c| plain(c));
                // Named by its first cell that isn't the verdict.
                let name = cells.get(if at == 0 { 1 } else { 0 }).map_or("", |c| plain(c));
                if verdict.eq_ignore_ascii_case("flagged") {
                    flags.push(name.to_string());
                } else if !["cleared", "changed"].iter().any(|v| verdict.eq_ignore_ascii_case(v)) {
                    flags.push(format!("{name} (verdict: {verdict})"));
                }
            }
        }
    }
    flags
}

/// A cell without its Markdown emphasis and code marks.
fn plain(cell: &str) -> &str {
    cell.trim_matches(|c: char| c == '*' || c == '`' || c == '_' || c.is_whitespace())
}

/// The gate: `Ok` with what it read, or the open flags named.
pub fn check() -> Result<String, String> {
    let path = util::repo_root().join("docs/legal-review.md");
    let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let flags = open_flags(&text);
    if flags.is_empty() {
        Ok(String::from("no flag open in docs/legal-review.md"))
    } else {
        Err(format!("nothing flagged is released: {} open in docs/legal-review.md: {}", flags.len(), flags.join("; ")))
    }
}

pub fn legal_cmd(_args: &[String]) -> Result<(), String> {
    check().map(|s| println!("legal: {s}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    const REGISTER: &str = "# Legal review\n\n## The register\n\n\
        | What | Verdict | Why |\n|---|---|---|\n\
        | The kernel | cleared | ours; the word flagged in a reason doesn't count |\n\
        | **FreallyFS** | **flagged** | being read |\n\
        | `Test data` | changed | credited |\n\n\
        Some text | with a bar.\n\n\
        | Component | Licence |\n|---|---|\n| flagged | MIT |\n";

    #[test]
    fn a_flagged_verdict_is_an_open_flag_and_nothing_else_is() {
        assert_eq!(open_flags(REGISTER), ["FreallyFS"]);
    }

    #[test]
    fn a_register_with_none_flagged_passes() {
        let cleared = REGISTER.replace("**flagged**", "cleared");
        assert!(open_flags(&cleared).is_empty());
    }

    #[test]
    fn the_verdict_column_is_found_wherever_it_is_and_the_row_named_by_another() {
        let t = "| Verdict | What |\n|:--|:--|\n| Flagged | Argon2 |\n| cleared | AES |\n";
        assert_eq!(open_flags(t), ["Argon2"]);
    }

    /// A verdict is one of three words; anything else (a verdict that is
    /// half one thing and half another) is open, never quietly passed.
    #[test]
    fn a_verdict_that_isnt_cleared_changed_or_flagged_is_open() {
        let t =
            "| What | Verdict |\n|---|---|\n| USB route | cleared (now); flagged until searched |\n| AES | changed |\n";
        assert_eq!(open_flags(t), ["USB route (verdict: cleared (now); flagged until searched)"]);
    }
}
