# Build Prompts Guide — Freally OS

> ⚠ **Restored 2026-12-05.** This file was missing from `docs/` (lost on disk, never in git). It was restored from the PLAID planning session's own copy (2026-11-18, with Part III and owner instruction 19), with the licence brought up to date (AGPL-3.0-only since 2026-12-04, with a commercial licence on request). Decisions made after that copy live in `docs/product-roadmap.md` (owner instructions 20 onward) and `docs/prd.md`: where they differ from this file, they win.

How to hand a phase of Freally OS to a coding agent, and what the agent holds itself to while it works. `docs/product-roadmap.md` carries a short **phase prompt** at the top of every phase. This file is what that prompt assumes the agent already knows. Much of it is inherited from the Freally fleet (MIDI Master, Unloop, Flipcopy, Takelight, Handscore, Wavelyne), where each rule was learned the hard way. The rest is what an operating system adds.

**Public with the code** since 2026-11-30 (the owner's word: the planning documents live in the public repo and are not ignored), but ⛔ never on the docs site (the `private-docs` gate).

---

## The fleet rules this OS inherits (summary; the roadmap has them in full)

- **Two themes, no skins:** light and dark on Freally green `#79D920`, from the shared Freally UI kit, synced byte for byte and turned into Rust tokens; never edited here.
- **One hardware set:** every key, switch, fader, knob (the new dark graphite knob with its green pointer), meter and well comes from the playbook's Blender renders. Anything the OS needs that the set lacks is rendered **in the playbook first**. No flat buttons; grouped keys share one width.
- **The fleet cursor is the system pointer** (ring and dot); **toggles under the pointer** (off-away gray, off-over white, on green); **Settings in two panes**.
- **Every feature filmed in the real OS** (`cargo xtask showcase`).
- **Private docs never reach a docs site**; the site is published only on the owner's word through `publish.py`, after its file list is checked.
- **No downloads before `v1.0.0`;** testers get private builds from `v0.8.0`.
- **Contact:** freallyproducts@gmail.com everywhere.
- **Different here, by the owner's word:** the code is **open source (AGPL-3.0-only since 2026-12-04, with a commercial licence on request) in a public repo**, the Freally brand (name, logo, renders, UI kit) stays All Rights Reserved, and **pull requests are never merged**: only Mike changes Freally OS.

## The rules that are never negotiable here

1. **Every line is ours.** Never add a crate from outside this workspace, not even "just for tests" (the no-third-party gate fails). The only outside **code** is Rust's `core`/`alloc`/`compiler_builtins`, and it leaves at `v1.7.0`. Outside **data** must be MIT, Apache-2.0, CC-BY-4.0, Unicode-3.0 (Unicode's character and locale data) or, for fonts, OFL-1.1 (Noto), and 100% free (owner instructions 17 and 19). **Device firmware** is the one exception, with its own rules: it lives in the separate signed Freally firmware package, installs only for hardware that's present, is never modified or reverse engineered, and is listed with its licence and SHA-256. It's allowed only while Freally OS stays under an OSI-approved licence. Everything outside is listed in `THIRD-PARTY-NOTICES.md`. A data file whose licence doesn't clearly pass is a question for the owner, not a judgement call.
2. **No AI inside.** No model, inference runtime or "smart" feature, ever. Mike builds with Claude Code; the OS contains none of it.
3. **Signed or refused.** Nothing runs unverified. Never add a flag, environment variable or boot option that skips a signature or hash check, in any flavour.
4. **Dev-only means compiled out.** The Brain, `debug_log`, serial logging and `cdpd` are cargo features absent from `release`. Never `if dev { … }` at runtime for them. `validate` proves their absence.
5. **Write the format before the code.** Every on-disk or on-wire structure is in the PRD (or its own spec file) with a byte layout before the first line that reads or writes it.
6. **Never touch a disk you don't own.** No code writes to any storage outside a Freally partition (the interlock), and nothing writes to the laptop's internal drive in Part I. Mike's Windows install and every Freally project live there.
7. **Fast is a number.** Never merge a change that breaks the boot gate, the process budget or the memory budget. Measure, record, then optimise.
8. **Clean-room compatibility.** The Linux, Windows and macOS layers, and every layer after them, are written from public documentation and black-box tests only. Never read, paste or derive from another OS's binaries, decompiled code or leaked source, nor from Wine (LGPL), ReactOS (GPL), Darling (GPL), the Linux kernel (GPL), or the Windows and Apple SDK headers (their licences restrict use); never copy text from Microsoft Learn, Apple's documentation or the Linux man-pages into comments or docs (own words, with the source named). From another driver's source (NVIDIA's open modules, Mesa: MIT) only facts (registers, classes, sequences), each with its source; any routine that follows one is credited. (Widened 2026-12-05, the copyright check.)
9. **Watch every new gate fail before trusting it.** Plant the violation, see red, restore.
10. **Never claim a step you did not run.** The Done block says what ran, what didn't, and why. "The stick wasn't plugged in" is an honest line; a ticked box that wasn't run is not.
11. **A test is not a caller.** Before ticking, grep for the importers of what you built. If only tests call it, it isn't done.
12. **Scaling the work down is not the agent's call.** When blocked, finish everything else and say exactly what was left and why.
13. **Owner decisions are asked, never assumed.** Every phase starts with its planning questions (⛔ in tasks).
14. **CDP, never Playwright.** Both the OS leg and the docs-site leg are driven by Freally's own `cdp-runner` over the Chrome DevTools Protocol.
15. **After `v1.0.0`, nothing is published without the owner's word.** Every published asset is downloaded back and checked against its checksum, and a build that changes a stored format ships its migration and keeps *Switch back* safe.
16. **Nothing of anyone else's, checked before a task list starts (and a new project before its repository exists; the two agents at the same time)** (the owner, 2026-12-05 night; the global rule *Nothing of anyone else's* has it in full). Before **any** task of a new task list is worked on: a background agent lists what's built and what the task list, the roadmap and this guide will build; another background agent checks the patents in force against it (each near hit's own page read for its status and claims); the findings go to the owner with recommendations, and **nothing is built until he okays them and chooses**. Every feature update counts, from chat, the session before (memory, handoff, uncommitted work) or the plan. Each of his choices is written in the roadmap (his choice, dated), here where it changes the plan, and in `CHANGELOG.md`; every verdict in `docs/legal-review.md`. A patent licensed royalty-free, irrevocably, to every implementer is allowed, credited in the register; one needing a paid or negotiated licence stays out.

## THE DEFINITION OF DONE — the eleven steps (the roadmap is the source of truth)

1. `/simplify` (fix everything).
2. `/code-review` + `/security-review` together (fix every bug, failing test first; standing owner permission).
3. `cargo xtask version vX.Y.Z` + every document + the site + the videos (before CI).
4. `cargo xtask ci -- --slow` (the boot gate inside).
5. `cargo xtask ci-linux` (after 4, never beside it; the image hashes must match).
   - **5a.** `cargo xtask cdp --os --site`, the phase's features added to `coverage.json` first.
6. `cargo xtask release-local` → `scripts/install-release.ps1` (the `FREALLYBOOT` stick and the VM folder).
7. `git commit -m "Phase N: <title> [skip ci]"` + push.
8. `git tag -a vX.Y.Z` + push.
9. The release build kept off GitHub.
10. `cargo xtask target-clean`.
11. Close on paper: the Done block, `HANDOFF.md`, and a new **TEST THESE FIRST** block in `Live-To-Do.md`. The site is published on the owner's word only.

---

## Working on an operating system: what's different from the apps

- **Three targets, three flavours.** `boot/` is a UEFI app, `kernel/` is `x86_64-unknown-none`, and everything in user space uses `targets/x86_64-freally.json` with `build-std`. The flavours are `release`, `dev` and `e2e`. Always go through `cargo xtask build`, never a bare `cargo build` of an OS crate.
- **Where to look when it doesn't boot:**
  - COM1 (`cargo xtask run --flavour dev`, port 4551) has the log;
  - a black screen with no log means the bootloader: check its UEFI console output;
  - a panic screen names the stage.
  - Never guess: add a ktest that reproduces it.
- **Every kernel change gets a ktest;** every format gets a host test with a corrupt-input case; every UI feature gets a CDP spec that sweeps its controls.
- **The Brain is your eyes in the dev build** (from `v0.6.0`): `screenshot`, `read_log` and `get_faults` before and after a change. Register it once:
  `claude mcp add freally-brain -- cargo xtask brain-bridge`.
- **Real hardware is the judge:** a feature that works only in QEMU says so in its task and in `Live-To-Do.md`.

---

## Copy-paste prompts

**Phase 0 — Foundation, the CI spine and the release path (`v0.1.0`)**
> Read docs/product-roadmap.md — the owner's instructions, the fleet instructions, the charter, THE DEFINITION OF DONE and Phase 0 — and docs/build-prompts-guide.md once. Read only Phase 0's Reference sections. Ask TASK-001's questions first. Work TASK-002 onward in order; tick each only when it meets "What a checkbox means here". No crate from outside the workspace, ever. Finish with TASK-016, all eleven steps each their own: commit "Phase 0: Foundation, the CI spine and the release path [skip ci]", tag v0.1.0, release-local, install to the stick. Write the Done block.

**Phase 1 — The kernel core and the docs site (`v0.2.0`)**
> Read docs/product-roadmap.md (the charter, THE DEFINITION OF DONE, Phase 1) and only Phase 1's Reference sections. Ask TASK-017's questions first. Every kernel task lands with ktests; the docs site must match Flipcopy's and carry no download link. Finish with TASK-034, every closeout step its own; tag v0.2.0.

**Phase 2 — Services, drivers and the seal (`v0.3.0`)**
> Read docs/product-roadmap.md (the charter, THE DEFINITION OF DONE, Phase 2) and only Phase 2's Reference sections. Ask TASK-035's questions first. Every service gets a manifest with a description that passes validate; every driver gets exactly its resources. Finish with TASK-048; tag v0.3.0.

**Phase 3 — First Light: the desktop (`v0.4.0`, the MVP)**
> Read docs/product-roadmap.md (the charter, the fleet instructions, THE DEFINITION OF DONE, Phase 3) and only Phase 3's Reference sections. Ask TASK-049's questions first. Tokens come from the UI kit, controls from the hardware set; anything missing joins the playbook first. The fleet cursor is drawn from the first frame. Finish with TASK-067; record the boot gate's numbers per stage; tag v0.4.0.

**Phase 4 — The real laptop (`v0.5.0`, the 90-day goal)**
> Read docs/product-roadmap.md (the charter, THE DEFINITION OF DONE, Phase 4) and only Phase 4's Reference sections. Ask TASK-068's questions first. Nothing boots on the OMEN until the owner has ticked THE LAPTOP MATRIX's pre-flight rows (backup, BitLocker key, Secure Boot, boot menu). Nothing in the image may write to any disk. Finish with TASK-078; tag v0.5.0.

**Phase 5 — The Brain (`v0.6.0`)**
> Read docs/product-roadmap.md (the charter, THE DEFINITION OF DONE, Phase 5) and only Phase 5's Reference sections. Ask TASK-079's questions first. The Brain exists only in the dev flavour; prove it absent from release and e2e. Finish with TASK-089; tag v0.6.0.

**Phase 6 — Storage, accounts and your own files (`v0.7.0`)**
> Read docs/product-roadmap.md (the charter, THE DEFINITION OF DONE, Phase 6) and only Phase 6's Reference sections. Ask TASK-090's questions first. Write docs/ffs-format.md before any FreallyFS code; prove the partition interlock before any write path; every crypto primitive against its official vectors. Finish with TASK-107; tag v0.7.0.

**Phase 7 — The tester build (`v0.8.0`, the 6-month goal)**
> Read docs/product-roadmap.md (the charter, THE DEFINITION OF DONE, THE 10X BAR, Phase 7) and only Phase 7's Reference sections. Ask TASK-108's questions first. The release key is made only by the owner in TASK-109's ceremony; never generate, copy or print it anywhere else. Finish with TASK-120; tag v0.8.0; wave 1 goes out only on the owner's word.

**Planning a Part II phase (Phases 8–32)**
> Read docs/product-roadmap.md (the charter, the build order, the phase's goal) and docs/prd.md § 6 for its FR numbers. Use the PLAID skill for this phase: ask the owner's questions first, then write its PRD section, its tasks in the three-line format (numbered from TASK-172 upward in ladder order: TASK-172 to TASK-499 are kept for Part II, Part III owns TASK-500 and up; letter suffixes if a phase runs out; never renumber existing IDs), its coverage.json features and its closeout task with the eleven steps. Update the ladder in the roadmap and site/ladder.json together.

**Phase 33 — The beta (`v1.0.0-beta.N`)**
> Read docs/product-roadmap.md: the charter, THE ROAD TO v1.0.0, LIVE-TO-DO, then Phase 33. Ask TASK-146's questions first. Declare the freeze; write a Live-To-Do.md row for every feature naming its CDP spec or the manual check it needs. Finish with TASK-153.

**Phase 34 — The RC (`v1.0.0-rc.N`)**
> Read docs/product-roadmap.md: the fleet instructions (THE RC MARK, the Linux-container leg), LIVE-TO-DO, then Phase 34. Ask TASK-154's questions first. Run /simplify, /code-review and /security-review over every file, not the diff; fix every bug with a failing test first; trace every wire; run the full CDP OS leg on the owner's PC and the Linux-container leg on release-code builds; tick Live-To-Do.md from the runs; then THE OWNER'S GUIDED PASS in watch mode on the OMEN; then write Live-To-Do-Now.md. Finish with TASK-167.

**Phase 35 — The release (`v1.0.0`)**
> Read docs/product-roadmap.md (THE ROAD TO v1.0.0, Phase 35). Nothing is tagged, published or linked until every Live-To-Do-Now.md row is the owner's tick and he says release. Then THE END-TO-END RELEASE BUILD, the downloads, and TASK-171.

**Changing the running OS through the Brain (dev build, any time after `v0.6.0`)**
> Start the dev VM (cargo xtask run --flavour dev). Using the freally-brain MCP server: system_status and screenshot first; make the change in <service>; cargo xtask brain-swap <service>; call swap_service with the printed arguments; screenshot and read_log to confirm; rollback_service if anything's wrong. Then make the same change properly as a task with its tests; a live swap is never the record of a change.

**Adding an app from THE APP REGISTER**
> Read docs/product-roadmap.md (THE APP REGISTER, the charter) and docs/product-vision.md § 5. Use PLAID for the app: the owner picks its name from trademark-screened candidates; its file formats come from the published standards; every control from the hardware set; its features join coverage.json with sweeping specs; its strings go in the catalog.

**Adding to the Windows or Linux layer**
> Read docs/compat/windows-clean-room.md (or the Linux one). Implement only from Microsoft's public documentation (or the Linux man-pages) and black-box tests against the real behaviour. Never open a Microsoft or Linux binary in a disassembler, never read leaked or decompiled code. Each new API lands with a test program and its entry in coverage.json's @compat list.

**Closing a phase (when the tasks are done)**
> Run THE DEFINITION OF DONE in order: /simplify; /code-review + /security-review together, fixing every bug with a failing test first; cargo xtask version vX.Y.Z and every document and the site and the videos; cargo xtask ci -- --slow; then cargo xtask ci-linux; cargo xtask cdp --os --site with the phase's features in coverage.json; cargo xtask release-local and scripts/install-release.ps1; commit "Phase N: <title> [skip ci]" and push; tag vX.Y.Z and push; cargo xtask target-clean; then the Done block, HANDOFF.md and a new TEST THESE FIRST block at the top of Live-To-Do.md. Never claim a step you didn't run.

---

## Part III — after `v1.0.0`

Everything above still holds. Three things change once `v1.0.0` is out:
- **Releases are real.** Closeout step 9 publishes on the owner's word (the image, the signed `.fup`, the checksums and the release notes in every site language), then downloads every asset back and checks it. See the roadmap's *THE RELEASE STEPS AFTER v1.0.0*.
- **Must-Have and Nice-To-Have.** Every Must-Have is a task. Nice-To-Haves are promoted into letter-suffixed tasks only when the build's first task records the owner's choice, and the rest move to the next build.
- **The second mark.** THE RC MARK and the Linux-container leg come back at `v2.0.0-rc`, and only there.

**Phase 36 — The Windows layer, stage 3: .NET (`v1.1.0`)**
> Read docs/product-roadmap.md (the charter, rule 10 above all, Part III's opening, THE RELEASE STEPS AFTER v1.0.0, then Phase 36) and docs/compat/windows-clean-room.md. Read only Phase 36's Reference sections. Ask TASK-500's questions first. Build the .NET corpus and its Windows goldens before any API work; implement only from Microsoft's public documentation and black-box tests. The JIT never gets a mapping that's writable and executable at once: double-map instead. Finish with TASK-514, every closeout step its own, publishing only on the owner's word.

**Phase 37 — The Windows layer, stage 4: DirectX, and the NVIDIA GPU (`v1.2.0`)**
> Read docs/product-roadmap.md (the charter, Part III's opening, THE RELEASE STEPS AFTER v1.0.0, then Phase 37) and docs/compat/windows-clean-room.md. Read only Phase 37's Reference sections. Ask TASK-515's questions first; nothing touches the NVIDIA GPU until the owner has decided the GSP firmware question. Write docs/gpu/nvidia-ada.md before any driver code, listing a source for every register and message. Finish with TASK-529.

**Phase 38 — The rest of the register (`v1.3.0`)**
> Read docs/product-roadmap.md (THE APP REGISTER, Part III's opening, THE RELEASE STEPS AFTER v1.0.0, then Phase 38). Read only Phase 38's Reference sections. Ask TASK-530's questions first; no app ships under a name the owner didn't choose. Disk utility's destructive actions are tested in VMs only, and Windows' partitions are never offered. Finish with TASK-540.

**Phase 39 — Machines and devices (`v1.4.0`)**
> Read docs/product-roadmap.md (Part III's opening, THE RELEASE STEPS AFTER v1.0.0, then Phase 39). Read only Phase 39's Reference sections. Ask TASK-541's questions first (the name and firmware are already answered by owner instruction 19). Never write "Bluetooth" where a user or the public can see it; say wireless keyboards, mice and headphones. The owner's choice of 2026-12-05 (roadmap, Phase 39's ⚖ notes; `docs/legal/decisions-2026-12-05.md` § 8): no Bluetooth code now; TASK-547A (a USB transmitter and USB receivers) instead of TASK-544–547, which wait for TASK-BT1's patent search (about 2028). Write docs/transfer-protocol.md, with its man-in-the-middle test, before any transfer code. Finish with TASK-550.

**Phase 40 — The Freally language grows up (`v1.5.0`)**
> Read docs/product-roadmap.md (Part III's opening, THE RELEASE STEPS AFTER v1.0.0, then Phase 40) and docs/lang/. Read only Phase 40's Reference sections. Ask TASK-551's questions first. Write the specification before the feature, and the conformance test before the code. Every rewritten app must pass its existing CDP specs unchanged: never edit a spec to make a rewrite pass. Finish with TASK-564.

**Phase 41 — The services and drivers in the Freally language (`v1.6.0`)**
> Read docs/product-roadmap.md (Part III's opening, THE RELEASE STEPS AFTER v1.0.0, then Phase 41) and docs/lang/rewrite-rules.md. Ask TASK-565's questions first. One component per commit, protocols and formats byte for byte, the differential test green before the Rust version is removed, the boot gate held at every commit. Finish with TASK-575.

**Phase 42 — The kernel and bootloader in the Freally language (`v1.7.0`)**
> Read docs/product-roadmap.md (Part III's opening, then Phase 42) and docs/lang/rewrite-rules.md. Ask TASK-576's questions first. Port the ktests and prove them on the Rust kernel before writing the new one; the differential system-call suite decides when it's done. Rust's core leaves THIRD-PARTY-NOTICES.md only when the no-Rust-in-image gate is green. Finish with TASK-585.

**Phase 43 — The second beta (`v2.0.0-beta.N`)**
> Read docs/product-roadmap.md: Part III's opening, LIVE-TO-DO, then Phase 43. Ask TASK-586's questions first. Declare the freeze; prove the 1.x → 2.0 update and Switch back on real data; write a Live-To-Do.md row for every feature again. The beta goes to the nightly circle only. Finish with TASK-593.

**Phase 44 — The second RC (`v2.0.0-rc.N`)**
> Read docs/product-roadmap.md: the fleet instructions (THE RC MARK, the Linux-container leg), LIVE-TO-DO, then Phase 44. Ask TASK-594's questions first. Run /simplify, /code-review and /security-review over every file, not the diff; trace every wire; run the full CDP OS leg on the owner's PC and the Linux-container leg on release builds; tick Live-To-Do.md from the runs; then THE OWNER'S GUIDED PASS in watch mode on the OMEN; then Live-To-Do-Now.md and THE 10X BAR. Finish with TASK-605.

**Phase 45 — Freally OS in its own language (`v2.0.0`)**
> Read docs/product-roadmap.md (Part III's opening, Phase 45). Nothing is tagged, published or linked until every Live-To-Do-Now.md row is the owner's tick and he says release. Then THE END-TO-END RELEASE BUILD, the update offered to every 1.x machine (installed only on each user's yes), the announcement, and TASK-609.

**Publishing a release or a patch release (any time after `v1.0.0`)**
> The closeout is green through step 8 and the owner has said publish. Run cargo xtask release-local with the release key's USB drive mounted. ⛔ Superseded by the fleet rule *No installer on GitHub, ever* (2026-12-05): nothing is uploaded anywhere until the owner says where downloads live, after the whole legal check runs again. Was: upload the image, the .fup, SHA256SUMS.txt and the release notes in every site language. Then download every asset back and check it against SHA256SUMS.txt, and re-release until all of them match. Offer the update on its channel; it installs only when a user says yes. Record every URL and hash in the Done block.

**Working on the NVIDIA driver**
> Read docs/gpu/nvidia-ada.md first. Use only registers, classes and GSP messages it lists with a source; add a new one there, with its source, before using it. NVIDIA's open kernel modules and Mesa's code are documentation to read, never code to copy. The GSP firmware is loaded only after its SHA-256 matches THIRD-PARTY-NOTICES.md. Every GPU feature lands with a test that a hang or bad command kills only its own process.

**Rewriting a component in the Freally language**
> Read docs/lang/rewrite-rules.md. Record the component's IPC traffic (or system calls, for the kernel) with the differential harness, write the new version, and replay until every reply is identical byte for byte. Its existing specs must pass unchanged, and the boot gate and budgets must hold. Remove the Rust version in the same commit only after all of that is green. No new features inside a rewrite commit: they come after, as their own tasks.
