# Freally OS — start here

Freally OS is Mike's own operating system: UEFI bootloader, microkernel, drivers, compositor, toolkit and apps, all in Rust, all in-house. The repository is public, always (AGPL-3.0-only since 2026-12-04 with a commercial licence on request; GPL-3.0-only from 2026-12-01, Apache-2.0 before; owner, 2026-11-30: *"I want "Freally OS" to always be Public"*), and since 2026-11-30 the planning docs are public with the code: the owner's word, after the folder that kept them only on this PC was lost on 2026-11-26.

## Read, in this order
1. `HANDOFF.md`: where the last session stopped.
2. `docs/product-roadmap.md`: the owner's instructions, the charter, THE DEFINITION OF DONE, the current phase.
3. `docs/build-prompts-guide.md`, once.
4. Only the current phase's reference sections of `docs/prd.md` and `docs/product-vision.md`.

## The charter, short
- **Every line is ours:** no crate outside this workspace, ever (the no-third-party gate). Only Rust's `core`/`alloc`/`compiler_builtins`.
- **No AI inside.** **Signed or refused:** never a flag that skips a check. **Dev-only means compiled out** (cargo features).
- **Write the format before the code** (PRD § 3). **Never touch a disk you don't own.**
- **Watch every new gate fail** before trusting it. **Never claim a step you didn't run.** **A test is not a caller.**
- **CDP, never Playwright.** Planning docs, `vision.json`, `Live-To-Do*.md`, `HANDOFF.md` and this file are committed and pushed with the code (not ignored: a new doc shows in `git status`), and never reach the docs site (the `private-docs` gate).

## The eleven closeout steps
1 `/simplify` · 2 `/code-review` + `/security-review` · 3 `cargo xtask version vX.Y.Z` + every doc · 4 `cargo xtask ci -- --slow` · 5 `cargo xtask ci-linux` · 5a `cargo xtask cdp --os --site` · 6 `release-local` → `scripts/install-release.ps1` · 7 commit `[skip ci]` + push · 8 tag + push · 9 release kept off GitHub · 10 `cargo xtask target-clean` · 11 Done block, `HANDOFF.md`, TEST THESE FIRST in `Live-To-Do.md`.

## Where things live
- Build in WSL: `cd "/mnt/c/Users/miken/Desktop/Havoc Software/Freally OS"`; `xtask` sets `CARGO_TARGET_DIR=$HOME/.freally-target`.
- `boot/` (UEFI, `x86_64-unknown-uefi`), `kernel/` (`x86_64-unknown-none`), user space (`targets/x86_64-freally.json`), `lib/` (shared crates), `xtask/`, `tools/` (host: cdp-host, cdp-runner), `e2e/os/`.
- Keys: `~/.freally-keys/` in WSL (dev, staging). The release key exists only on its USB drives (Phase 7).
- CI logs: `C:\Users\miken\.claude\ci-logs\Freally OS\<leg>-<full|only>-YYYYMMDD-HHMM.log`; report with `ci-gates.mjs`.

## When stuck
- No boot: COM1 log (`cargo xtask run --flavour dev`), else the bootloader's UEFI console output.
- Never guess: add a test that reproduces it.

## The Brain (dev images, Phase 5)
- Boot a dev VM: `cargo xtask run --flavour dev` (in WSL); its COM2 is `127.0.0.1:4552` inside WSL.
- Register it once (Claude Code on Windows reaches the bridge through WSL, so the socket stays there):
  `claude mcp add freally-brain -- wsl.exe -e bash -lc "cd '/mnt/c/Users/miken/Desktop/Havoc Software/Freally OS' && cargo xtask brain-bridge"`
  (Claude Code inside WSL: `claude mcp add freally-brain -- cargo xtask brain-bridge`.)
- Swaps: `cargo xtask brain-swap <service>` prints `swap_service`'s arguments.
