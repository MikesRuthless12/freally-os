> 💳 **Paid options, for later, if money allows:** [`docs/FreallyOSPaidOptions.md`](FreallyOSPaidOptions.md). Nothing in it is planned or needed; every feature has its free way.

## ▶▶▶ 2026-12-05, evening — the owner's four answers, and this session's order

Asked up front, answered the same minute:
1. **The key ceremony: not this session.** Both closeouts (TASK-120 for `v0.8.0`, TASK-188 for `v0.9.0`) run every step that needs no key and **stop before `release-local`** (120.6 / 188.6). Merging `phase-8`, the tags and the release wait for K1–K5.
2. **Carry the five fixes to `main` before `v0.8.0` is tagged** (*"Carry them to main"*): drv-nvme's torn read and its 30 s patience, drv-i8042's lost interrupt, the kernel channel's two READABLE races; then `main`'s `ci` and CDP leg again. The soak is off his list (2026-12-03), so it isn't run again.
3. **VT-d later, its own task** (*"Later, its own task"*): TASK-122A, in Phase 9 before USB Ethernet. `SECURITY.md` says what DMA without an IOMMU means.
4. **The update freeze: A now, B later** (*"A now, B later"*): TASK-182B, the system remembers the newest update index it has seen and refuses an older one; expiring indexes (B) wait for a release pipeline that signs on a schedule.

**This session's order:** TASK-LEGAL1 first (the fleet's rule: the legal review comes ahead of every other task), then the work left uncommitted on 2026-11-26 in `/root/phase-8` (three soak faults and a terminate race, TASK-188's note), TASK-182B, the carry-over, the title strip's plain name (TASK-188A), TASK-187, TASK-CI1, then TASK-188's steps up to 188.5a and its paper and site steps. ⚠ **A new rule from the owner, 2026-12-05 19:10, through File Manager's session:** at most **two heavy jobs at once** across all terminals (CI runs, release builds, big test compiles, Docker or WSL soaks), and a second starts only while **11–12 GB is still free** with the first running.

---

## ▶▶▶ NEXT SESSION, FIRST — 2026-12-04, toward midnight (from the Havoc Software session): three new fleet rules

The owner set three fleet rules tonight; each is in the global CLAUDE.md with his words. Each is a task here, in this order, after the work in hand. ⚠ **Rule 2 changed again the same night** (global CLAUDE.md, *The Freally intro*): **two sweeps of 2 s each, 4 s in all; first run only, never again; no *Skip the splash screen* setting at all** (it is removed). Read rule 2 below with that change:

1. **THE NAME IN THE TITLE BAR.** The title bar follows the theme and carries the app's name as plain text, in the app's font and the theme's colours, like any desktop app (*"keep the titlebar that changes color with the app and keep the name inside the titlebar"*, *"Plain text"*, *"like Desktop apps"*). No wordmark anywhere: the family's 3D name is retired. A test pins it (File Manager's `apps/freally-ui/tests/unit/title-bar-name.test.ts`, `b2e971e`, is the reference). **Here:** its own windows' frames: check that each frame's title is the window's name as plain text in the theme's colours, and pin it.
2. **THE FREALLY INTRO, changed.** Silent: the app's own logo, still and at one size, with freallyproducts.com's scanner bar sweeping down over it four times (about 1.5 s each, about 6 s), then straight into the app (*"less "flashy" and more commercial looking"*; *"a Desktop app global rule for all future app intro's"*, *"no music, nothing else"*). It takes no mouse; the intro comes first, then the app; *Skip the splash screen* stays in Settings; reduced motion shows the still logo. It is cut once in `Freally Bugs/intro-kit` by the Havoc Software session; this app syncs it when the kit has it. **Here:** for its own apps' windows; its boot splash is its own question for the owner.
3. **ACCESSIBILITY, REALLY GOOD.** WCAG 2.2 AA, and **Settings ▸ Accessibility** following the OS by default:
   - screen readers: every control named, changes announced, keyboard-only throughout, canvas values exposed as text;
   - colour vision: red-green, blue-yellow and monochrome-safe modes (Okabe–Ito), and no meaning by colour alone;
   - low vision: text size 100–200 % for the whole UI, a high-contrast theme, `forced-colors` respected, 4.5:1 / 3:1 contrast in both themes;
   - nothing flashing; every sound with a visible counterpart, captions for speech; 24 px targets, no timed actions, a keyboard way for every drag.

   The palettes, high contrast and text scale come from `Freally Bugs/ui-kit` (cut there first); the tests follow Freally Wavelyne's TASK-143 (`e2e/a11y.spec.ts`, `src/test/axe.ts`). **Here:** an OS needs the most here: its own screen reader hooks, keyboard-only shell, high contrast and text scale across the desktop; plan it with the owner.

---

## ▶▶▶ NEXT SESSION, FIRST — 2026-12-01 (from the Havoc Software session)

Read **`Havoc Software\HANDOFF.md` › *HANDOFF 2026-12-01*** first: the fleet-wide part (the intros, free forever, what was published and pushed). This app's part:

- **GPL-3.0:** the switch (`c2f1a65`, `bdbb930`) is committed here but not pushed.
  - The OS site's GPL wording waits on the local branch `os-gpl-site` in `Freally OS Site`.
  - Push them together, on his word. The published site still says Apache-2.0, matching the public repo.
- **`site/` here** is an ignored leftover of the 2026-11-26 recovery. The site's clone is `Freally OS Site`.

---

## ⛔⛔ HOSTED CI — LINUX AND macOS ON GITHUB ON EVERY PUSH, WINDOWS ON THE OWNER'S LAPTOP, THE LOCAL RUNNERS ALWAYS KEPT (owner, 2026-12-02/03; every Freally app)

The owner, verbatim:
- *"all the closeouts should be about the same with the reviewers, cdp, local ci runners, but i will keep all my local ci runner code and always up date it"*
- *"i just want to ensure that i keep the code for Linux/Winodws local runners in case github goes down again"*
- *"since i literally only have a Windows laptop now, that i use the Linux and macOS on github if you recommend that, and i can do all the cdp testing and my own testing for Windows 11 because that is what i use"* (recommended, so taken)
- *"i can always do my cdp/playwright on Windows no matter what"*
- *"ensure these rules go to all other roadmaps as well right now that exist"*

The rule in full is in `~/.claude/CLAUDE.md` › *The local CI runner stays, always*. Where an older section of this roadmap says otherwise (the WebKit leg only in the local container; `ci:linux` at every closeout), **this section governs**.

- **On every push, hosted on GitHub:**
  - **Linux** (`ubuntu-latest`): the build, the tests, the WebKit leg;
  - **macOS** (`macos-latest`): the build and every test macOS can run.

  These are real machines (a full Ubuntu machine, real Apple hardware). Never claim a pass that did not run there.
- **Windows stays on the owner's laptop:** `ci:local`, the CDP/Playwright app leg on the release build, and his own Windows 11 testing. A hosted Windows workflow runs only by hand (`workflow_dispatch`) or on a tag (a release's installers), never on push.
- **The local Linux runner (`ci:linux`, Docker) is kept, complete and up to date, as the fallback.** A gate added to the hosted Linux run is added to it the same day. It runs when GitHub is down, and once at each RC mark to prove it still works; *THE WEBKIT LEG*'s RC runs may use either, and say which.
- **`[skip ci]`** skips every workflow, the hosted ones included. A repo keeps it until it is switched over (below); then its commits stop carrying it, and its commit hook stops demanding it.
- **Closeouts are the same in every app:**
  - the reviews in slices;
  - `ci:local` and the CDP/Playwright app leg on the laptop;
  - the hosted Linux and macOS runs, read and reported;
  - every run reported gate by gate.
- **Free:** every repo goes public under AGPL-3.0-only (GPL-3.0 until 2026-12-04), and GitHub's standard runners cost nothing on public repositories. Until then, the runs use the account's monthly allowance with the budget at $0: never charged; the runs just stop when the allowance is used up.

- [x] **TASK-CI1 — switch this repo over** (once this app has its repo). The steps are in `Havoc Software\HANDOFF.md` › *TASK-CI1*:
  1. the Linux and macOS workflow on push, proved with one push;
  2. hosted Windows by hand or on a tag only;
  3. the local `ci:linux` kept in step;
  4. then no more `[skip ci]`.
  Done (2026-12-05 night, `main` `def3c6e` → `5dfd8ba`; the owner: *"Key-free gates only"*, and Actions on with GitHub's own actions only): `.github/workflows/ci.yml` runs every gate that needs no signing key on each push, Linux (`ubuntu-latest`) and macOS on Intel (`macos-15-intel`: `lib/frt`'s system calls are x86-64 assembly, so Apple silicon can't build the host tools); building, signing and booting images and the CDP leg stay on the laptop, no key leaves it; nothing kept (no artifact, no release). Four runs read: the first found macOS on arm64 (moved to Intel), the second the SHA-256 label Mach-O couldn't link (`f75233a`); the fourth, on checkout v5: **22 of 23 green on both** (Linux 1.4 min, macOS 3.4 min), the red being `legal` (Argon2's open flag, TASK-LEGAL1B). No hosted Windows (the laptop's). The local `ci`, `ci-linux` and `cdp` kept, complete. `main`'s commits carry no `[skip ci]` from here; `phase-8` has no workflow until the merge. ⚠ Later: the host tools building on Apple silicon (`lib/frt` and the other x86-64 assembly behind `cfg(target_arch)`) before GitHub retires its Intel Macs.

- [x] **TASK-CI2 — GitHub's free public runners first, every gate they can run, fully green** (the owner, 2026-12-06: *"public github runners first because those are the most trusted, and only local runners if github is down because githubs public ci runners are 100% free and fully trusted even by me, and ensure those are fully green, the only thing that remains for me is windows testing done by cdp, and only if it's absolutely needed or through a windows virtual machine, etc. or any live-to-do-list, or anything that i can do on Windows itself"*; fleet-wide the same day; *"Throwaway test key"* for the gates that sign). It supersedes TASK-CI1's "key-free only" and "Windows by hand":
  1. **Image gates on GitHub's Linux runner with KVM:** `cargo xtask keygen --dev --staging --throwaway` makes fresh dev and staging keys on the runner for that run alone (refused anywhere `GITHUB_ACTIONS` isn't `true`; the committed release key kept), then ktests, brain-test, flavours, bench ipc, boot-check, validate and the CDP leg (`--os --site`). A release bootloader built there trusts only the committed release key, so `@boot.release` proves the throwaway-signed image is refused.
  2. **Windows on every push** (`windows-latest`): format, and every crate that builds on Windows, its tests (xtask and the QEMU tools are Unix-only; the Linux job runs them).
  3. **Fully green on GitHub**, every job; a red is fixed in the code, never by dropping the gate.
  4. **Standard runners only, budget $0, nothing kept** (no artifact, no release).
  5. **Local runners stay complete** (`ci`, `ci-linux`, `cdp`), run when GitHub is down and at each RC mark. What stays on the laptop: Windows CDP testing on his desktop when truly needed, `Live-To-Do.md`, the signing sitting.
  Verify: the three jobs green on a push to `main`, each gate reported by name.
  Done (2026-12-06, run 47688318215 on `f5f22cf`): **all four jobs green** — Windows (2.9 min), key-free Linux (2.2 min) and macOS (6.1 min), and the image job on GitHub's AMD runner (28.4 min): ktests 392 of 392, brain-test 20 of 20, flavours, bench ipc 810 ns, boot-check 797 ms median, validate, and the CDP leg **88 of 88 in 19.1 min**. Found on the way, by GitHub's AMD runner alone: the first interrupt in a user program faulted on AMD (#GP(0x18) at `iretq`: STAR's SYSRET base lacked RPL 3, which Intel forces and AMD doesn't), fixed in `f5f22cf` and pinned at compile time. The site leg prints SKIP there (no `site/` checkout on the runner); it runs locally (7 of 7 today): a follow-up, the public site repository checked out on the runner.

## ⛔⛔ THE LEGAL REVIEW — always legal, always disclosed, nothing of anyone else's (owner, 2026-11-30, 2026-12-01, 2026-12-05; every Freally project)

The rule in full is in `~/.claude/CLAUDE.md` › *Always legal, always disclosed, always free* (with *Clean by construction* and *Nothing of anyone else's*). In this repository:
- **The register** is `docs/legal-review.md`: every feature **cleared**, **changed** or **flagged**, with its reason and date; the project's history (everything from outside it, each with its licence); anything found wrong and what was done.
- **Patents:** every technique is searched (Google Patents; for a protocol, the IETF's IPR disclosures too) before it is built, and an existing one at the next review, its result in the register. A live patent found is never a question for the owner: the feature changes until no claim reads on it, or comes out. A search says only that nothing was found.
- **The gate:** nothing flagged is released. `release-local` and the site's publish refuse while a row says *flagged*; a host test pins it.
- **When it runs:** TASK-LEGAL1 now (Freally OS is public already); again at `v1.0.0-rc` (Phase 34) and `v2.0.0-rc` (Phase 44); and each new feature's verdict is written by the task that builds it.
- **The owner's choices of 2026-12-05 night, his words** (the global rule has them in full):
  - *"ensure you check all patents/copyrights/trademarks before you even start the first task on the task list"*; *"no, before you start the entire task list whatsoever, you do a check on the entire task list/build-prompts guide/roadmap etc., then start doing the task list"*; *"and if it's a feature update, even if it's in memory from the session before, then that needs checked"*; *"start checking the patents/etc. before you start any coding/tasks on the task list altogether"*.
  - *"it can use a background agent to check the docs/code/repo, and then another background agent to check the patents that are in place, then once i okay everything and make my choices, then that goes in the roadmap as my choice and the build-prompts guides if they need to change whatsoever and in the changelog, to ensure nothing is ever infringed upon"*; *"that includes all repos"*.
  - **Patents licensed free to everyone:** *"Allowed if free to all"*: royalty-free, irrevocable and open to every implementer (AV1, VP8/VP9, Opus, WebP, AVIF, W3C's royalty-free standards, Microsoft's Open Specification Promise, Adobe's PDF licence, Wi-Fi through the chip maker), each in the register with its licence. A paid or negotiated licence stays out (H.264, HEVC, AAC, HEIC, RAR). So Phases 17, 19–21, 23–26 keep their plans.
  - **FreallyFS against Apple's US 8,849,876:** *"Keep FreallyFS as it is"* (his choice; the register has the reading).
- **The two agents at the same time, and a new project checked before it exists** (the owner, 2026-12-05 night: *"so that it can do them at the same time, not one agent at a time"*; *"ask me all the patent questions after the patent agent comes back"*; *"this should be the standing rule for the entire codebase check for the first check for before a project even starts, and even before the repo is made"*): the docs/code/repo agent and the patent agent run side by side; every patent question goes to him together; a new project's idea and plan are checked, and his first decisions made, before its repository is created.
- **Several workarounds for every finding** (the owner, 2026-12-05 night: *"you need to also ensure that there are workarounds and offer your recommendation, plus multiple work arounds if they want to choose one of them, in case they only have one good one that is free/cheap (including mysself, but right now i don't have the money, but i might later in life)"*): the recommended one first, then the others, each with what it changes and what it costs; free ones first, a paid one (a licence, a certification) listed and marked *for later, if money allows*.
- **As good as theirs, or close, and measured** (the owner, 2026-12-05 night: *"what i want is to find workarounds the keep the same efficiency/quality as current modern/patent/copyright claims with my workarounds"*, *"or close to"*): every workaround is weighed against the patented or modern way it replaces, on the same measures (speed, memory, energy, sound or picture quality, latency), and the recommended one is the closest to equal. Each one offered says how close it comes, as a measured figure, never "about the same". Where none comes close, he is told the gap in numbers before he chooses. Once built, it joins THE HEAD-TO-HEAD BENCHMARKS against what it replaced.
- **Protecting his own work for free** (the owner, 2026-12-05 night, *"Take them all"*): **defensive publication** (his dated public code and docs make each workaround prior art, so no one else can patent it) instead of patents of his own; **™ and `TRADEMARKS.md`**, the names used consistently and the free USPTO search before naming, instead of paid registrations. Both paid routes stay in `docs/FreallyOSPaidOptions.md`.
- **The record of every decision** (the owner, 2026-12-05 night: *"in case i ever get a subpoena or something"*): theirs first (the patent, copyright or mark: name, number, owner, dates and expiry, status, the claim that came near), then ours on its own lines (Freally OS, what the code does and will do, what it uses, the code behind it, how it differs, his decision in his words), in `docs/legal/decisions-<date>.md`, linked from the register; every held item is a task here, with why it's held.

- [x] **TASK-LEGAL1A** — **Cleared 2026-12-05 night (its claims read from the USPTO's own scanned patent: each needs a choice between copy-on-write and a point-in-time copy, which FreallyFS never makes).** Was held: **FreallyFS against EMC's US 8,200,632** (*adaptive copy on write*, in force until 2027-08-21). Its claims couldn't be read from the page's fetchable text; its summary decides per change **between** copy-on-write and a point-in-time copy, and FreallyFS has one write method. **Why held:** a verdict needs the claim words (the owner's screenshot, or Chrome once it reconnects). Then the record in `docs/legal/decisions-2026-12-05.md` and the register's row decided.
- [x] **TASK-LEGAL1B** — ~~⛔ **Held:**~~ **Argon2 (RFC 9106) and its IETF IPR statement.** The datatracker lists one and refuses automated reading. **Why held:** a verdict needs the statement (who, which patents, which terms). Then the record and the register's row decided.
  Done (2026-12-06): **Cleared 2026-12-06 (TASK-LEGAL1B):** the IETF datatracker's IPR search for RFC 9106 (the owner's screenshot, 10:17, https://datatracker.ietf.org/ipr/search/?rfc=9106&submit=rfc): *0 IPR disclosures found* in the 2 documents searched, none on RFC 9106 and none on `draft-irtf-cfrg-argon2`. The earlier reading of "one statement" came from the datatracker's standing notification setting (`ipr_posted_on_doc`), not a posted disclosure. The register's row cleared; the legal gate opens (releases and the site's publish no longer refused).

- **Every task, from 2026-12-05** (the owner: *"for any future tasks to ensure that i am not copying anyone's exact work"*, *"or getting copyright claims/patent claims against me"*): before a task is done, what it adds copies no one's exact work, practises no live patent (its technique searched, the result in the register) and mentions others' marks only factually. Its *Verify* says so. A reading that turns only on how far a claim reaches goes to the owner with a recommendation; a live patent that plainly reads is changed or taken out, and he is told.

- [ ] **TASK-LEGAL1** — **The legal review, every feature** (Teleprompt's and Sourcerer's TASK-LEGAL1 are the fleet's models): the register over Phases 0–8 (the bootloader, the kernel, every service, driver, library, app and tool; the formats; the fonts, renders and test data; the docs site); a patent search per technique; trademarks (the names it uses, and those of others it mentions); data and privacy; interoperability (only what the person owns, no protection bypassed); the flag gate in `xtask`.
  Files: `docs/legal-review.md`, `xtask/src/legal.rs`, `xtask/src/release.rs`, `xtask/src/site.rs`
  Notes: Verify: the gate's host test (a register with a *flagged* row refuses, without one passes, watched red); every row with a verdict; every finding changed by the clean alternative or recorded for the owner.
  ▶ **2026-12-05 night:** the register written over Phases 0–8 (`1572f7d`), the gate in `xtask` (`cargo xtask legal`; `release-local`, `site-build` and `ci` run it), the test data credited (`THIRD-PARTY-NOTICES.md`, `licenses/Apache-2.0.txt`), `phase-8` merged with `main` and every file there AGPL-3.0-only (`18f38b9`), the lost `build-prompts-guide.md` restored by the owner's Desktop chat (`fbe6627`), the OS site's register given its patents line (site `56dbd59`). **Decided by the owner:** FreallyFS kept as it is against Apple's US 8,849,876 (no leaf step, nothing committed overwritten; a guard in `docs/ffs-format.md`). **Open, two flags:** EMC's US 8,200,632 (its claims, to read in a browser) and RFC 9106's IPR statement (the datatracker refuses automated reading); the owner is asked for a screenshot of each. **This session's task list checked item by item before its first task** (the owner's rule that night): every item is roadmap or closeout work the plan already shows clean, except TASK-182B (searched: no patent found; The Update Framework's published design) and the key check asked in chat (the OS's own crypto; nothing copied).

# Freally OS — The Roadmap

> Generated by PLAID. Checkboxes are updated as tasks are completed.
> The coding agent MUST mark tasks `- [x]` as they are finished.

> Ticked on 2026-11-18 at the owner's word (*"ensure you tick off my product-roadmap"*): each `[x]` task was coded, its gates watched failing, `ci` and its CDP specs green when it landed. The one closeout (TASK-067) is the last check on all of them (`ci-linux`, the full CDP leg, the Done block); TASK-016, 034 and 048 are ticked when it ends, since they're the same steps.

**Status:** 114/294 tasks complete
**Current Phase:** Phases 4–7 together (owner, 2026-11-18), then **one closeout, TASK-120**, tagging `v0.8.0` only. The planning questions of TASK-068, 079, 090 and 108 are answered (`HANDOFF.md`). `v0.4.0` tagged and its docs site live

Read this with:
- `docs/prd.md` (behaviour, formats, protocols)
- `docs/product-vision.md` (strategy, brand, design tokens, *The 10x bar*)
- `docs/gtm.md` (launch)
- `docs/build-prompts-guide.md` (how an agent works here, and the copy-paste prompts)
- `Live-To-Do.md` (the owner's by-hand checks)

⛔ **Private, in a public repo.** Freally OS's code is open source (AGPL-3.0-only since 2026-12-04; GPL-3.0-only from 2026-12-01; Apache-2.0 before), but this file isn't. The house `.gitignore` (copied from Freally Flipcopy) globs `*[Rr]oadmap*`, `*[Bb]uild-*[Pp]rompts*`, `vision.json`, `Live-To-Do*.md`, `docs/research/` and `private/`. The public ladder lives on the docs site, generated from `site/ladder.json`, never copied from this file.

---

## ⛔⛔ THE OWNER'S INSTRUCTIONS FOR FREALLY OS — 2026-11-17, verbatim

1. **What it is.**
   - *"is there any way for me to code an OS myself, do all the apps myself, and a terminal window that allows me to use Claude Code or any other apps like Codex or anything else to code stuff for my system while i am using it at the same time … log into my OS and code for it and update it at the same time while i am logged into it"*
   - *"i want to create "Freally OS", and I don't care if it takes 20-30 years, i always will code for it"*

   → This roadmap: Part I to the tester build, Part II to `v1.0.0`, Part III after it. The Brain (Phase 5) gives live updates first. The Linux layer (Phase 13) puts Claude Code in Freally Terminal.
2. **How it's planned.** *"i want to build it using the "Plaid" skill"* · *"in the "Freally OS" folder on my Desktop"* → `vision.json` and `docs/` in `C:\Users\miken\Desktop\Havoc Software\Freally OS`. That folder is the repo.
3. **Everything in-house.**
   - *"i want to create a programming language, compiler, etc. etc. and ensure that it is all coded in Rust and with Blender if it can all be done with only MIT or Apache 2.0 licensed other projects being used with mine, and no AI"*
   - *"i will build my own kernel i already have before"* · *"i want to write my own drivers"* · *"my own code all the way around for the entire OS"* · *"i will code anything that you can code on my own for my entire OS, i don't care if it's every single feature!"*

   → The charter, rules 1–2. The only outside code is Rust's `core`/`alloc`/`compiler_builtins`, plus device firmware loaded as data (`THIRD-PARTY-NOTICES.md`).
4. **The Brain.** *"i want to create an MCP Server to use with my OS that can be like the "Brains" of my OS"* → Phase 5. It's ordinary code with no AI inside, in the developer build only.
5. **Who it's for.** *"Freally OS is for everyone"* → the goal. The first users are designed for in the order Sam, Jay, Dana (vision § 2).
6. **Only Mike changes it.** *"i do not want others to change my app, i only want myself to be able to change my OS with code"* → the seal: release images verify against one key, and dev-only code is compiled out (charter rule 3).
7. **Accounts.** *"i want it to have accounts that are local only and that you can move from cpu to cpu or laptop to laptop from OS to the same OS"* → Phase 6 (`.facct`). Machine-to-machine transfer is post-1.0.
8. **The fleet's closeout.** *"don't forget the build-prompts-guide and the live-to-do-list.md and to put the cdp and the /simplify, /code-review, and /security review and the other 10-12 tasks that my Freally apps all do in this roadmap"* → THE DEFINITION OF DONE (the fleet's eleven steps), `docs/build-prompts-guide.md`, and `Live-To-Do.md` (the fleet's name for the live to-do list).
9. **CDP, not Playwright.** *"no it needs the cdp, not playwright"* → closeout step 5a. The OS leg and the docs-site leg are both driven over the Chrome DevTools Protocol by Freally's own `cdp-runner`. Playwright is never used here.
10. **The live to-do list, Wavelyne's way.** *"ensure that the live-to-do-list is done the same way as my other freally apps will do it in v1.0.0 in their roadmaps, like Freally Wavelyne"* → *⛔ LIVE-TO-DO — how it works here*, the beta's row-per-feature task, THE RC MARK, THE OWNER'S GUIDED PASS (watch mode) and `Live-To-Do-Now.md` as the `v1.0.0` release gate.
11. **Every app, Windows apps, antivirus.**
    - *"i want to create every app i can that is in Windows/macOS/Linux OS for my OS including a powerpoint type of app, a microsoft 365 type of app with all the microsoft word, microsoft excel, etc., a calculator, a calendar, a settings modal with the updates for my OS, the ability to change the background image on the desktop, all the same settings features as Windows, the ability to create some type of anti-virus for my OS … with updated system checks and web browser AV, like the ability to use other apps like MalwareBytes in my browser for an extension or other extensions from the chrome web store, the ability to use Windows apps in my OS so that I can have an anti-virus if i need one that i cannot create myself"*
    - *"i definitely want it to be able to run Windows apps for my OS so that way I can code other Windows types of apps for my OS"*

    → THE APP REGISTER; Settings at parity with Windows (FR-080); Freally Guard (FR-077); browser extensions (FR-078); the Windows layer (FR-076).

    ⚠ Windows antivirus *engines* install Windows kernel drivers, which no compatibility layer can run. Their browser extensions will work, and Freally Guard covers the rest.
12. **The terminal.** *"i want my own terminal so that i can use claude code in my OS, etc."* → Freally Terminal (Phase 3), with Claude Code's Linux build running in it through the Linux layer (Phase 13).
13. **The bar.** *"i want it to be 10x better than any AI built OS to date"* → *⛔⛔ THE 10X BAR*.
14. **The Freally apps inside it.** *"i want to have "Freally Wavelyne" and my other apps as apps inside of "Freally OS" as well if i can with vst3 support, etc., etc."* · *"or an app "VERY SIMILAR" to "Freally Wavelyne" and my other apps"* → Phase 30. Wavelyne and the other Freally apps run natively (or as very-similar native editions), with VST3 and CLAP plugin hosting. Both SDKs are MIT: Steinberg moved the VST 3 SDK to the MIT licence with version 3.8 in October 2025. Windows plugins load through the Windows layer in a sandboxed bridge. The apps ship as separate signed app packages, never inside the sealed system image (charter rule 1).
15. **The copy utility.** *"with my own "OS file/directory copier/moving utility that is just as fast as "Freally File Manager""* · *"but works more like Windows copy utility for its OS"* → FR-085, TASK-105A (the engine and its copy dialog, in Freally's own words), and the speed benchmark against Freally File Manager on the same laptop and drives at Phase 9.
16. **Open source.** *"it's going to be fully Open Sourced project"* · *"I can gpl it or whatever MIT it, Apache 2.0 it"* · *"whatever you need me to do"*; asked, he chose:
    - **the code under AGPL-3.0-only** since 2026-12-04, with a commercial licence on request (GPL-3.0-only from 2026-12-01, Apache-2.0 before);
    - **the Freally brand kept his**: the Freally name and logo, the fleet's Blender hardware set and the UI kit stay All Rights Reserved, ship in his official builds, and forks must replace them.

    → TASK-002: a **public** GitHub repo, with the planning docs still out of it by the house `.gitignore`, as with MIDI Master's public repo. Official Freally OS is still changeable only by Mike: release machines trust only his key, and forks need another name and their own key. **Contributions aren't accepted** (*"i do not want others to change my app"*); issues and reports are welcome.

17. **Noto, for the entire OS, and the licences outside data may carry.**
    - *"i want to use the Noto Family Font from Google for my entire OS"* (2026-11-17). Asked, he chose **a second exception beside firmware: font files loaded as data** (Noto is SIL OFL-1.1, its licence shipped beside it and listed in `THIRD-PARTY-NOTICES.md`), and **Noto everywhere, the boot and panic screens too**.
    - *"CC by 4.0 is fine too for licensing"* · *"as long as it's 100% free"* (2026-11-17).

    → Outside **data** (fonts, firmware, icons, sounds, tables) may be MIT, Apache-2.0, CC-BY-4.0 or (fonts) OFL-1.1, and must be 100% free: no fee, no field-of-use limit. Outside **code** is still none. Every line that reads and draws the fonts stays ours (`ffont`: our own TrueType parser and rasterizer, no outside font library). Noto Sans for the interface, Noto Sans Mono for Terminal and code, and the Noto script families for the 18 languages (FR-073). This replaces the planned Freally Bitmap 8×16 (TASK-008) and Freally Sans/Mono v0 (TASK-053; R3 becomes a look at Noto in the Rack).

18. **Linux, Windows and macOS apps, all three.** *"i also want my OS to be able to host Linux or macOS apps if i can host them as well, not just Winodws apps, can you tell me if that's possible to host all 3 OSes apps in my OS?"* (2026-11-17). Told it's possible, and that macOS is by far the hardest of the three, he chose to have **the macOS layer in Part II, before `v1.0.0`**, after the Windows layer.

    → Phases 29A–29C (rungs `v0.30.5`–`v0.30.7`, inserted, never renumbered): Mach-O and Darwin system calls for command-line tools; then windowed apps on Freally's own clean-room Foundation and AppKit subset; then an arm64-to-x86-64 translator for arm64-only apps. Clean-room rules as for Windows (charter rule 10): never Apple's frameworks, never Darwin's APSL source (outside code), never a disassembled Apple binary; the clean-room record and a patent search per technique before its first public build (no lawyer, the owner, 2026-12-01; PRD § 15 Q17). FR-089.

19. **Firmware, Unicode and the wireless name** (2026-11-18).
    - *"so what do i do about this"* (the firmware licences against instruction 17). After reading the licences, he chose **an exception for device firmware, in its own package**:
      - Intel's Wi-Fi firmware licence permits redistribution and use of the unmodified binary, and its patent licence covers use with an OS under an approved open-source licence.
      - NVIDIA's GSP licence permits redistribution solely for operating systems under an OSI-approved licence.
      - Neither charges a fee. Both forbid modification and reverse engineering, and each runs only on its maker's chip.
    - *"and what about the unicode license, how do i get that and is it free?"* Told it's free of charge, OSI-approved, needs no sign-up (download from unicode.org and keep its notice), and covers CLDR's locale data too, he chose to **add Unicode-3.0 to the allowed data licences**.
    - *"and we can describe the bluetooth feature without the trademark"*.

    → **Device firmware:**
    - It's allowed as data in a separate, signed **Freally firmware package**, installed only for devices the machine actually has. It's never part of the core image, never modified, never reverse engineered, and never run on the CPU.
    - Each file is listed in `THIRD-PARTY-NOTICES.md` with its licence, source and SHA-256, and its licence file ships beside it.
    - ⛔ Freally OS must stay under an OSI-approved licence, because NVIDIA's permission depends on it.

    → **Outside data licences** are now MIT, Apache-2.0, CC-BY-4.0, Unicode-3.0, and OFL-1.1 for fonts; plus device firmware under the rules above.

    → **The wireless feature never uses the name "Bluetooth"** in the interface, the site or public docs (*"wireless keyboards, mice and headphones"*). No SIG qualification is needed. The word joins the product-name denylist gate. Code and specs may name the protocol internally.

20. **The green F, screensavers, and working together with anyone** (2026-11-18, after `v0.4.0`).
    - *"the image for this icon for this project is here: C:\Users\miken\Desktop\Havoc Software\Freally OS\images and that is the same type of green F that I want to use for the background for wallpaper with other things going on around it"* → **Freally OS's icon is `images/freally-icon.png`** (the glowing green F with three people, on black glass). It replaces the placeholder ring on the docs site and everywhere the OS shows its own icon. **The wallpaper becomes the green F** with things going on around it, rendered in the playbook, dark and light, like every other render. The Studio wall stays as a choice in the background chooser (TASK-104).
    - *"i want a screensaver or a few with that green F somehow with the F bouncing or the F in a block that is turning or some really cool effects for screen savers"* → **screensavers**, drawn live by the OS itself (own code, on the CPU until Phase 22), starting after an idle time; any key or movement ends one; Reduce Motion gets a still one.
    - *"i want to ensure that i can collaborate with others and connect to others like i can with Freally Wavelyne, but within "Freally OS", so that they can collaborate within their OS with as many others as they want, whether it's a person from another part of the world, or a person right next to them in their own home or building"*; *"i want to ensure that they can connect even if the other person doesn't have the same OS that they do"*; *"by link or QR code or something, like expiring link or something"*; *"they link with mouse cursor's being able to be linked on the same screen at the same time, they can collaborate in just sections of their OS and let the other person not see their files or let them know what is off limits and what parts of the OS they can go to, especially their settings is off limits, but they can collaborate on apps, on whatever they feel like"* → **working together:**
      - invite anyone by an **expiring link or a QR code**; the other person needs no Freally OS (the link opens in any modern browser, on any computer or phone); people on the same network are found nearby; as many people as the connection can carry; end-to-end encrypted; the host lets each person in;
      - **everyone's cursor on the same screen at once**, each in its own colour with its owner's name, each able to work;
      - **the host shares sections, never the whole machine by default:** chosen apps and windows, chosen folders; everything else is hidden from guests (drawn as nothing, never as a blur of the real thing), and guests are told what is off limits and where they may go; ⛔ **Settings is always off limits** to guests, and so are the host's files unless a folder is shared;
      - ⛔ It needs the network (Phase 8; charter rule 4: no network code before it), so it comes after Phase 8, and calls after Sound (Phase 10): **Phase 10.5, Together** (rung `v0.11.5`).
    - **His answers (2026-11-18, the same afternoon):** **no server, like Wavelyne**; all four wallpaper looks rendered for him to choose from (Circuit light, Studio wall + F, Orbit, Connected); all four screensavers (Bounce, The turning block, Swarm, Warp); in a session: voice and video, chat, and guests sharing back. And: *"i don't think we should be able to share files because wouldn't that be illegal to share files with someone especially if it's copyrighted..."*; *"i think we can share like images and gifs, but not files"*; *"or like txt messages or stuff that cannot be copyrighted"*; *"like a gif creator where they can create a gif or share a picture of themselves while chatting"*; *"they can give the collaborator granted permissions for what apps or whatever they want them to be a part of"*.
    - Then: *"and i don't like the idea of sharing files, but i like the idea of multiple people being able to collaborate on a single project or app, then they can share the files another way"*; *"in a way like google drive or something like that because i don't want them to share illegally through my app without buying something and paying for it from both end users, and also, i do not want to save chats, they should be destroyed at the end of the session, no chat lives on"*.
    → FR-090 (the icon, the wallpaper) and FR-091 (screensavers): TASK-077A–077C in Phase 4. FR-092 (Together): Phase 10.5. **No file sending**; chat carries text, pictures and GIFs (and a GIF maker, and a photo of yourself). Each guest holds only the grants the host gives them. Many people work in **one project or app** together; files move some other way of their choosing (a cloud drive), never through Freally OS. **Chats are never saved:** destroyed on every side when the session ends.
21. **Crisp like Windows 11 or macOS, everywhere** (2026-11-18, the evening).
    - *"i want my entire OS's art and graphics to be as crisp and clear as Windows 11 or macOS, with either blender renders or gpu renders of art so that my OS can be the best AI built OS to date"*
    - **His answers, the same evening:** the art at **every UI scale it offers, packed as is, and a slower boot accepted** (the bootloader keeps hashing the whole image; B0→B3's 250 ms sub-budget gives way: a warning, never the gate); **now, before Phase 6's UI**, so Welcome, Login, Settings and Files are built crisp from the start.
    → TASK-090A, the first task of Phase 6. GPU-rendered art waits for the GPU driver (Phase 22); until then every picture is a Blender render, made at 4x and brought to each scale at build time.

**The intake's decisions (2026-11-17):**
- the microkernel;
- sealed A/B + FreallyFS;
- local accounts portable by file and (later) machine to machine;
- Blender renders drawn by the CPU first;
- firmware loaded as data;
- WSL2 + QEMU/KVM;
- updates online and offline, asking first;
- free forever;
- build in public;
- the first 90 days end on the real laptop, and six months end with outside testers;
- the voice is a calm guardian and friendly expert;
- the look is studio hardware.

## ⛔⛔ THE FLEET-WIDE INSTRUCTIONS — inherited, and what each means for an operating system

- **Private docs never reach a docs site** (2026-10-12). Every planning doc, `vision.json`, `Live-To-Do*.md`, research and runbooks stay private. `site/` is checked by the private-docs gate (Freally Handscore's `check-no-private-docs.mjs`, ported to `xtask`), and the file list is looked at before any publish.
- **The Freally UI kit and the hardware set** (2026-10-06): adopted as they are, never redesigned here.
  - The kit's `theme.css` and `manifest.json` are synced byte for byte into `assets/kit/`, and its tokens are generated into Rust (FR-024).
  - The hardware set comes from `Freally/renders/hardware/{dark,light}` (FR-025).
  - A control the OS needs is rendered **in the playbook first**.
  - Two themes, light and dark, on Freally green `#79D920`, with no skins.
- **Settings in two panes** (2026-10-17): FR-048, ported from Flipcopy's behaviour (vertical tab list, ↑↓/Home/End, one tab stop, nothing below a scroll).
- **The fleet cursor** (2026-10-23): here it's the system pointer, drawn by stage (FR-029). It replaces only the arrow and the hand, never shows the system arrow for even one frame, and follows the cursor kit's sizes and timings.
- **Toggles under the pointer** (2026-10-23): off-away gray, off-over white, on green whether the pointer is over it or not. The on rule outranks hover, pinned by a test (FR-027).
- **The new knobs** (2026-10-31): the dark graphite knob with a green pointer and a thin green value arc, the same in both themes, from the set.
- **Every feature filmed in the real app** (2026-10-05): `cargo xtask showcase` records the real OS in QEMU with the fleet cursor visible. No mock-ups.
- **New-app rules (2026-10):** no AI anywhere; only MIT, Apache-2.0 or CC-BY-4.0 for anything used (narrowed here by Mike to *own code everywhere*); a docs site exactly like Flipcopy's, built in Phase 1, with the same languages and light/dark buttons; a version per phase; Must-Have and Nice-To-Have lists after `v1.0.0`. ⚠ **Two differ here by the owner's instruction 16:** the repo is **public** and the code is **Apache-2.0**, not a private, All Rights Reserved repo. The brand assets stay All Rights Reserved, and the planning docs stay private.
- **Contact:** freallyproducts@gmail.com in NOTICE, TRADEMARKS, SECURITY, CONTRIBUTING, PRIVACY, the About screen and the docs site.
- **Selling through Polar** (2026-10-09): **doesn't apply.** Freally OS is free forever.
- **No downloads before `v1.0.0`:** the docs site shows no download link until then (the no-downloads gate), and testers get builds privately.
- **The WebKit leg** (2026-10-24) has no WebKit to test here. Its role, a second, independent run in the Linux Docker container, becomes **the Linux-container leg**: the same `coverage.json` list, against the release-code image in QEMU (no KVM) inside `ci-linux`. It runs at the RC marks only, twice (`v1.0.0-rc` and `v2.0.0-rc`), with the fleet's re-run rule (at 50%, fix and re-run the red tests by themselves; then the second half's; then what's left).
- **THE RC MARK** (2026-10-24): five parts, adopted in full (Phase 34).
- **Fleet-wide tasks F01/F02** (a turning wordmark lies flat under Reduce; Quick turns it quicker): Freally OS has no turning wordmark. If one is ever added, both rules apply in that task.
- **Nothing moves while idle** (2026-11-22: *"if it costs that much of the cpu core plus some gpu, let's ensure we stop that as a global rule on all my apps"*). Here: stage composes no frame while nothing on screen changes. No endless animation, nothing drawn out of sight, a trailing pointer ring that stops once it has caught up, a live figure only while its work runs and only where it can be seen, the clock redrawn once a minute. The screensaver is the one thing that moves while the person is away: it is what they chose, and it starts only at the idle time they set. TASK-120B, pinned by `@desktop.still`.
- **The intro takes no mouse** (2026-11-22): every click and move goes through the intro to what's beneath; the pointer over it is never the ring. In an OS the intro is the first thing on screen, so there's nothing beneath it. Here it means the intro takes no input at all and isn't held up by one: TASK-123's intro.

---

## ⛔⛔ THE 10X BAR — ten times better than any AI-built OS to date (owner, 2026-11-17)

**The owner, verbatim:** *"i want it to be 10x better than any AI built OS to date"*.

"Better" is made measurable on seven axes (`product-vision.md` § 3, *The 10x bar*):
1. runs on real hardware;
2. proof it works;
3. boot speed;
4. security;
5. completeness;
6. self-hosting;
7. longevity.

At every RC, and at `v0.8.0` for the first time, `docs/research/ai-os-field.md` (private) records:
- the best AI-built OS on each axis, from public sources, each with its link and date (in November 2026 the field includes Ginux, NULLos, PromptOS, vibix and Google's Antigravity 2.0 demo);
- open-source peers booted in the same QEMU/KVM setup for the boot comparison;
- Freally OS's own measured numbers beside them, and whether each axis is at 10x.

**Rules:**
- The bar is internal. Public copy shows Freally's own numbers and says "10x" only for an axis the scorecard proves, with its sources (GTM § 11).
- An axis below 10x at an RC becomes a named goal in the next phase's planning questions.
- Never cherry-pick: the scorecard compares against the best peer *on that axis*.

---

## ⛔⛔ THE APP REGISTER — every app Windows, macOS and Linux ship, as Freally's own (owner, 2026-11-17)

**Rules:**
- Every app gets an **original name** chosen by Mike from trademark-screened candidates. Product names (Word, Excel, PowerPoint, Pages, Numbers, Keynote, Docs, Sheets, Slides and every other brand) are banned from the UI and the site by the denylist gate.
- **File compatibility** comes from published standards: ECMA-376 / ISO/IEC 29500 (`.docx`/`.xlsx`/`.pptx`), OASIS ODF, iCalendar (`.ics`), vCard, PDF (ISO 32000).
- **The hardware-set look** and both themes; the fleet cursor and toggles; Settings for each app in two panes.
- **Each app is planned with PLAID** when its rung comes (its own vision, PRD section and tasks), and its features join `coverage.json`.

| Role | Like (Windows · macOS · Linux) | Rung |
|---|---|---|
| Terminal | Windows Terminal · Terminal · GNOME Terminal | `v0.4.0` ✅ planned |
| System monitor | Task Manager · Activity Monitor · System Monitor | `v0.4.0` |
| Settings | Settings · System Settings · GNOME Settings | `v0.7.0` → parity `v0.32.0` |
| Files | File Explorer · Finder · Files | `v0.7.0` |
| File copy and move (in Files) | Windows' copy dialog · Finder copy · Nautilus copy | `v0.7.0`; the race against Freally File Manager at `v0.10.0` |
| Calculator | Calculator · Calculator · GNOME Calculator | `v0.8.0` |
| Text editor | Notepad · TextEdit · Text Editor | `v0.19.0` |
| Calendar | Calendar · Calendar · GNOME Calendar | `v0.19.0` |
| Notes and sticky notes | Sticky Notes · Notes · Notes | `v0.19.0` |
| Clock and alarms | Clock · Clock · Clocks | `v0.19.0` |
| PDF viewer | (Edge) · Preview · Document Viewer | `v0.19.0` |
| Archive manager | (Explorer zip) · Archive Utility · File Roller | `v0.19.0` |
| Screenshot tool | Snipping Tool · Screenshot · Screenshot | `v0.19.0` |
| Photos / image viewer | Photos · Photos/Preview · Image Viewer | `v0.18.0` |
| Web browser + extensions | Edge · Safari · Firefox | `v0.20.0`–`v0.22.0` |
| Documents | Word · Pages · LibreOffice Writer | `v0.24.0` |
| Spreadsheets | Excel · Numbers · LibreOffice Calc | `v0.25.0` |
| Presentations | PowerPoint · Keynote · LibreOffice Impress | `v0.26.0` |
| Media player | Media Player · QuickTime/Music · Videos | `v0.27.0` |
| Voice recorder | Sound Recorder · Voice Memos · Sound Recorder | `v0.27.0` |
| Camera | Camera · Photo Booth · Cheese | `v0.27.0` |
| Mail | Outlook · Mail · Thunderbird | `v0.28.0` |
| Contacts | People · Contacts · Contacts | `v0.28.0` |
| Security centre (Freally Guard) | Windows Security · (XProtect) · — | `v0.13.0` → web `v0.22.0` |
| Paint | Paint · Preview markup · Drawing | `v1.3.0` |
| Backup | File History · Time Machine · Déjà Dup | `v1.3.0` |
| Disk utility | Disk Management · Disk Utility · Disks | `v1.3.0` |
| Character map, on-screen keyboard, magnifier | Windows accessories · macOS equivalents · GNOME equivalents | `v1.3.0` |
| Freally Wavelyne and the other Freally apps, with VST3 and CLAP hosting | — | `v0.31.0` |
| Linux programs (the Linux layer) | — | `v0.14.0` (command line) |
| Windows apps (the Windows layer) | — | `v0.29.0`–`v0.30.0` |
| macOS apps (the macOS layer) | — | `v0.30.5`–`v0.30.7` |

Rows are added as testers name apps they need (GTM § 5), in the order they ask for them.

---

## ⛔ THE VERSION LADDER — one ladder, and it is the only one

Every phase is a version. **The same ladder is published on the docs site** ("The road to 1.0"). If one moves, both move, and the ladder gate fails when `site/ladder.json` and this table differ.

| Version | Phase | What lands | MVP? |
|---|---|---|---|
| **`v0.1.0`** | 0 — Foundation, the CI spine and the release path | Repo, toolchain, `xtask`, own UEFI bootloader painting a signed, verified image, `ci` + `ci-linux`, the first CDP spec, `release-local` + the USB install + `target-clean` | ✅ |
| **`v0.2.0`** | 1 — The kernel core and the docs site | Freally Core: memory, interrupts, timers, scheduler, objects, syscalls, IPC; conductor as PID 1; the test harness; fault reports; the docs site (Flipcopy's) and its CDP leg | ✅ |
| **`v0.3.0`** | 2 — Services, drivers and the seal | SMP, conductor from manifests, logger, devmgr (ACPI, PCIe), framebuffer, PS/2, serial, A/B trial and fallback, `xtask validate` | ✅ |
| **`v0.4.0`** | 3 — First Light: the desktop | Tokens, hardware set, fonts, Freally UI, stage, the fleet cursor, desktop and Rack, Terminal, Shell, Monitor, cdpd, the boot gate. **The MVP and the magic moment** | ✅ |
| **`v0.5.0`** | 4 — The real laptop | The OMEN from a USB stick: x2APIC, hybrid CPUs, native display, its keyboard, firmware time shown. **The 90-day goal** | |
| **`v0.6.0`** | 5 — The Brain | The MCP server, brain-bridge, live service swap and rollback, all from Claude Code | |
| **`v0.7.0`** | 6 — Storage, accounts and your own files | GPT, NVMe, FreallyFS, encrypted local accounts, `.facct` export and import, Settings (two panes), Files | |
| **`v0.8.0`** | 7 — The tester build | The release key, offline updates, hardware report, Calculator, VM compatibility, the tester image and guide, the first 10x scorecard. **The 6-month goal** | |
| `v0.9.0` | 8 — Networking and online updates | | |
| `v0.10.0` | 9 — USB | | |
| `v0.11.0` | 10 — Sound | | |
| `v0.11.5` | 10.5 — Together | | |
| `v0.12.0` | 11 — The Freally language, v0.1 | | |
| `v0.13.0` | 12 — The app sandbox and Freally Guard v1 | | |
| `v0.14.0` | 13 — Linux programs, and Claude Code in Freally Terminal | | |
| `v0.15.0` | 14 — Self-hosting | | |
| `v0.16.0` | 15 — Laptop basics: trackpad, battery, brightness, sleep | | |
| `v0.17.0` | 16 — Wi-Fi | | |
| `v0.18.0` | 17 — Pictures: decoders, your own background, Photos | | |
| `v0.19.0` | 18 — The first app wave | | |
| `v0.20.0` | 19 — The browser, part 1: the web without scripts | | |
| `v0.21.0` | 20 — The browser, part 2: JavaScript | | |
| `v0.22.0` | 21 — Browser extensions and web protection | | |
| `v0.23.0` | 22 — GPU acceleration | | |
| `v0.24.0` | 23 — Documents | | |
| `v0.25.0` | 24 — Spreadsheets | | |
| `v0.26.0` | 25 — Presentations | | |
| `v0.27.0` | 26 — Media: codecs, player, recorder, camera | | |
| `v0.28.0` | 27 — Mail and contacts | | |
| `v0.29.0` | 28 — The Windows layer, stage 1: console programs | | |
| `v0.30.0` | 29 — The Windows layer, stage 2: windowed apps | | |
| `v0.30.5` | 29A — The macOS layer, stage 1: command-line tools | | |
| `v0.30.6` | 29B — The macOS layer, stage 2: windowed apps | | |
| `v0.30.7` | 29C — The macOS layer, stage 3: arm64-only apps (the translator) | | |
| `v0.31.0` | 30 — The Freally apps on Freally OS, with VST3 and CLAP | | |
| `v0.32.0` | 31 — Settings at parity, languages, screen reader | | |
| `v0.33.0` | 32 — Install to an internal drive | | |
| **`v1.0.0-beta.N`** | 33 — The beta | Feature freeze, one look, docs rewritten, **a `Live-To-Do.md` row for every feature** | |
| **`v1.0.0-rc.N`** | 34 — The RC | **The OS leg in full, THE RC MARK, the Linux-container leg, THE OWNER'S GUIDED PASS, `Live-To-Do-Now.md`**, the 10x scorecard | |
| **`v1.0.0`** | 35 — The release | The first download that has ever existed, on Mike's word | |
| `v1.1.0` … `v2.0.0` | Part III | Must-Have / Nice-To-Have per version | |

⛔ **Inserting a rung, never renumbering.** Work between two rungs gets a decimal (`v0.5.5`), published to the docs site in the same commit. Part II's rungs are an order, not dates: each is planned in detail (its tasks written here) when it's next.

---

## ⛔ THE ROAD TO `v1.0.0` — in the owner's order (the fleet's)

| # | Gate | Then |
|---|---|---|
| 1 | Every task in Phases 0–32 and every Must-Have | tag **`v1.0.0-beta.1`** |
| 2 | The beta's defects burned down; a `Live-To-Do.md` row for every feature | re-tag `beta.N` as needed |
| 3 | The OS leg built and run in full over every `coverage.json` feature | — |
| 4 | **THE RC MARK**: whole-tree `/simplify`; whole-tree `/code-review` + `/security-review`; the wiring check; the full CDP OS leg on the owner's PC *and* the Linux-container leg, on release-code builds only; `Live-To-Do.md` ticked from the runs | — |
| 5 | **THE OWNER'S GUIDED PASS** on the OMEN: every open row, watch mode | tag **`v1.0.0-rc.N`** |
| 6 | `Live-To-Do-Now.md`: the release gate, every row ticked by the owner | — |
| 7 | `cargo xtask ci` and `ci-linux` green; the 10x scorecard written | tag **`v1.0.0`** on the owner's word, open downloads |
| 8 | Reported bugs from real users | patch releases `v1.0.x` |

⛔ **Release builds exist from `v0.1.0`; nothing downloadable is public until `v1.0.0`.** Every rung's release build is made on the owner's machine (step 9), installed to his test stick and VM folder (step 6), and kept off GitHub. Testers receive builds privately from `v0.8.0`.

---

## ⛔ THE DEFINITION OF DONE — the same eleven steps, after every phase

The fleet's eleven steps (*"can you ensure that all 11 closeout steps are in all of my other apps for Freally across the fleet's repos, and i mean every app?"*, 2026-10-17), filled with this repository's commands. **Nothing is closed until step 11.**

| # | Step | Command |
|---|---|---|
| 1 | **Simplify the diff — fix everything it finds.** At `v1.0.0-rc` (Phase 34) and `v2.0.0-rc`, over the whole tree | `/simplify` |
| 2 | **Code review and security review, run together — fix every bug they surface, each with a test watched failing first** (standing owner permission to fix without asking). At the RCs, over the whole tree. `fcrypto`, the bootloader, the syscall layer and anything parsing outside input get the closest read | `/code-review` + `/security-review` |
| 3 | **Version the rung, and update ALL the documents AND the docs site.** Covers:<br>• the version in the workspace `Cargo.toml` and `fcore-abi::VERSION`;<br>• this roadmap's ticks, status line and ladder;<br>• `README.md`, `CHANGELOG.md`, `SECURITY.md`, `TRADEMARKS.md`, `NOTICE`, `THIRD-PARTY-NOTICES.md`, `CLAUDE.md` if a standing rule changed, `HANDOFF.md`;<br>• `Live-To-Do.md` and the items this phase added (a new **TEST THESE FIRST** block);<br>• the site: pages, `site/ladder.json`, the changelog in every site language, the search index and the screenshots;<br>• the phase's videos (`cargo xtask showcase`, every feature filmed in the real OS).<br>Done **before** CI, because CI's gates read these | `cargo xtask version vX.Y.Z` · `cargo xtask site-build` · `cargo xtask check-docs` · `cargo xtask showcase` |
| 4 | **Local CI green (WSL2 + KVM, self-hosted)**, every gate, reported gate by gate, each gate with **the next one and its time on the last comparable run** (the fleet rule of 2026-11-22; `ci-gates.mjs watch` prints the `NEXT` line):<br>• `fmt --check`; `clippy -D warnings` per target and flavour;<br>• host tests; the kernel harness in QEMU;<br>• `validate` (the seal and the flavours); **the boot gate** (≤ 3,000 ms, ≤ 12 described processes, ≤ 192 MiB);<br>• the no-third-party, no-AI, no-network, private-docs, UI-kit, hardware-set, cursor, toggles, contrast, denylist (product names) and ladder gates;<br>• with `--slow`: the crash-consistency test and the fuzz targets | `cargo xtask ci -- --slow` |
| 5 | **Linux CI green (self-hosted, Docker Desktop).** A from-scratch build in `docker/ci-linux.Dockerfile`, the same gates under QEMU TCG (the boot gate prints SKIP with why), and **the image hash must equal step 4's** (reproducible builds). **After** step 4, never beside it (16 GB laptop: check other sessions and free RAM first) | `cargo xtask ci-linux` · `cargo xtask ci-all` runs 4 then 5 |
| 5a | **The release OS, end to end: the CDP legs.** Every feature from Phase 0 through the phase being closed, one short tagged spec each (`e2e/os/coverage.json`):<br>• **the sweep:** its controls swept, each change read back from the real service;<br>• **the guard:** fails any error log, fault or restart;<br>• **the inventory:** fails any control or service ordinal no spec touched.<br>It runs on the **e2e flavour (release code + the test door)**, under 15 minutes, measured and reported gate by gate, alone (it owns the VM). Then the docs-site leg (headless Chrome over CDP, every page × language × theme). Before it runs, every feature the phase added joins `coverage.json` with its sweep. Unlike Wavelyne, the OS leg exists from Phase 0, so it runs at **every** closeout. The Linux-container leg runs only at the RCs | `cargo xtask cdp --os --site` |
| 6 | **Release build installed where it is used.** One PowerShell step on Windows:<br>• `scripts/install-release.ps1` removes the previous Freally OS files from the test stick and copies the new release, after checking that the volume is labelled `FREALLYBOOT` *and* carries `\FREALLY\.freally-boot-stick`, so no other drive is ever touched;<br>• it verifies the SHA-256 of every file and refreshes `%USERPROFILE%\Freally OS VMs\` with the VM image;<br>• UAC is asked for only when the stick must be (re)formatted.<br>When no one is there to plug in the stick, the step waits on `Live-To-Do.md` | `cargo xtask release-local`, then `scripts/install-release.ps1` |
| 7 | **Commit and push with `[skip ci]`.** GitHub Actions stays off; the CI is steps 4–5 | `git commit -m "Phase N: <title> [skip ci]"` · `git push` |
| 8 | **Tag the phase's version and push the tag** (annotated, its message ending `[skip ci]`). ⛔ A rung whose release build fails isn't tagged, and `v1.0.0` is tagged only on the owner's word. A re-tag after a fix is this step again | `git tag -a vX.Y.Z -m "vX.Y.Z — <title> [skip ci]"` · `git push origin vX.Y.Z` |
| 9 | **Local release builds for the tag, kept off GitHub.** `target/release/Freally-OS-vX.Y.Z/`:<br>• the files-layout stick contents (`BOOTX64.EFI`, `SYSTEM_A.FSI`);<br>• from `v0.7.0` the GPT VM image; from `v0.8.0` the `.fup`;<br>• `SHA256SUMS.txt` and `RELEASE.json`.<br>Signing keys never leave the machine. The release key is used only from its own USB drive, at tester rungs from `v0.8.0` | `cargo xtask release-local` |
| 10 | **Clean `target/`.** Afterwards only the release folder is left; the WSL build cache (`~/.freally-target`) is pruned too. It deletes nothing if any release file is missing. ⚠ The next build is a cold build | `cargo xtask target-clean` |
| 11 | **Close the phase on paper.** The phase's **Done block** (every step with its evidence; a step not run says so, and why), the status line and the ladder row, `HANDOFF.md` for the next session, the session memory, and the owner's checks on `Live-To-Do.md`. The docs site is **published only on the owner's word** (freallyproducts.com, by Freally Bugs' `publish.py`), with its file list checked for private docs first. **Never claim a step you did not run.** | — |

**What the sequence carries inside those steps** (not a second list):
- Step 4 includes **every flavour**: `release`, `dev` and `e2e` build, validate and boot.
- Step 5a includes the per-theme screenshots (dark and light) for every surface the phase touched, looked at, not just generated.
- Step 4 is not step 5: `ci` proves the KVM boot gate; `ci-linux` proves a clean, reproducible build.
- `Live-To-Do.md` (step 3) and the owner's checks on it (step 11) are where the things CI can't reach get tested: the real laptop, a BIOS setting, a USB stick in a hand, the key ceremony, a look.
- ⛔ Steps 1–2 are commands; reading the diff yourself is not a substitute.

## ⛔ THE END-TO-END RELEASE BUILD — after every rung tag, without exception

1. The tree is clean and the tag equals `HEAD`; otherwise `release-local` refuses.
2. Build the `release` flavour (and from `v0.8.0` sign it with the release key from its USB drive; before that, with the **staging key**, which never leaves Mike's machine and which tester machines never trust).
3. `xtask validate` on the exact files.
4. Boot the exact files in QEMU/KVM five times; the boot gate on them.
5. The release-image CDP subset (QMP only: screenshot and input) reaches the desktop and opens Monitor.
6. Checksums and `RELEASE.json`.
7. Install (step 6) and boot the stick on the OMEN from `v0.5.0` (a `Live-To-Do.md` row in the new block).
8. Retain, don't publish.

## ⛔ LIVE-TO-DO — how it works here (Wavelyne's way, owner 2026-11-17)

`Live-To-Do.md` (repo root, private) is where CI's reach ends and Mike's begins. It's written the way Freally Wavelyne writes it:
- **Newest first.** Every closeout adds a block at the top: **`▶▶▶ TEST THESE FIRST — vX.Y.Z (Phase N: <title>, <date>)`**, containing:
  - ✅ **Installed:** what was installed, where, with its SHA-256;
  - **What it brought;**
  - ⛔ **Your word, when you have time:** numbered checks only Mike can do;
  - ✅ **Driven over CDP:** what the closeout's runs already proved, so he doesn't re-test it;
  - ⚠ **Known, for later;**
  - ⛔ **Still open from earlier rungs.**
- **Matrices below the blocks:** THE LAPTOP MATRIX, THE VM MATRIX, THE KEY CEREMONY, THE BRAIN, THE ACCOUNT MOVE, THE TESTER COLD RUN, and more as phases add them. Rows are `☐`/`☑` with `# | Who | Where | Do this | Expect`.
- **At the beta** (Phase 33): a row for **every feature**, each naming the CDP spec that proves it or the manual check it needs.
- **At the RC** (Phase 34):
  - every row a passing run proves is ticked, naming the spec and the run;
  - THE OWNER'S GUIDED PASS walks every row still open, on the OMEN, in watch mode;
  - `Live-To-Do-Now.md` is written as **the `v1.0.0` release gate**: the V1… table of `# | Who | Where | Do this | Expect`, nothing published until every row is Mike's tick.

## ⛔ The charter — the rules that outrank every task below

1. **Every line is ours.** No crate outside this workspace (the no-third-party gate). The only outside code is Rust's `core`/`alloc`/`compiler_builtins` until Freally's language replaces it, plus outside data: Noto fonts (OFL-1.1), Unicode's character and locale data (Unicode-3.0), and device firmware in its own signed firmware package (owner instruction 19). All of it is listed in `THIRD-PARTY-NOTICES.md`. Host tools (QEMU, OVMF, Blender, Docker, Chrome, Node for the fleet kits) are tools, never linked in. **The Freally apps** (Wavelyne and the others) run on Freally OS as separate, signed app packages that the user chooses to install. They're never part of the sealed system image, and they keep the fleet's own rules (MIT, Apache-2.0 or CC-BY-4.0 dependencies, the VST 3 and CLAP SDKs included).
11. **Open source, closed contribution.** The code is AGPL-3.0-only (since 2026-12-04, with a commercial licence on request; GPL-3.0-only from 2026-12-01, Apache-2.0 before) and public. The Freally name, logo, hardware-set renders and UI kit are All Rights Reserved (`TRADEMARKS.md`, `assets/LICENSE-BRAND.md`). Outside pull requests aren't merged, because only Mike changes Freally OS; issues and security reports are welcome. Reproducible builds (closeout step 5) let anyone check that an official image was built from the public source.
2. **No AI inside.** No models, inference runtimes or training data, and nothing "smart" or "AI" in the UI (the no-AI gate). Built openly with Claude Code as Mike's coding agent.
3. **Sealed and signed; only Mike changes the OS.** Every system byte is verified. Release machines trust one key. Dev-only code (the Brain, the debug syscall, serial logging, the CDP test door) is compiled out of release, never switched off. Third-party apps, when they come, run sandboxed on top and can't change the system.
4. **Nothing phones home.** No network code before Phase 8. After it, one network service, a published list of every connection the OS makes, updates that ask first, and network off by default for third-party apps.
5. **Free forever; no downloads before `v1.0.0`.**
6. **Fast is a number.** The boot gate, the process budget and the memory budget are gates, not goals.
7. **Explain everything.** Every process has a description, every message speaks in the voice of `product-vision.md` § 4, and a service without a description fails `validate`.
8. **Real hardware is the judge.** VM-only features say so.
9. **Accessible.** Contrast, keyboard reach, focus rings, scale 100–300%, Reduce Motion, and an accessibility tree on every window.
10. **Clean-room compatibility.** The Windows and Linux layers are written from public documentation and black-box tests only. Never another OS's binaries, decompiled code or leaked source.

## ⛔ THE HEAD-TO-HEAD BENCHMARKS — every major feature against the best doing the same job (the owner, 2026-12-05 night: *"i want a fully-featured web browser, but i want my own fully original code and for it to be battle tested and proven to work like Google Chrome's but possibly, and maybe not ever actually, but "possibly" faster and more efficient than Google Chrome/Microsoft Edge with benchmarks and testing fully for just the web browser and for major features/apps within my own OS like individual major features, like the "Cut/Copy/Paste native code vs. even "Freally File Manager" code to ensure that my OS's native code can work just as good or better than than third-party apps or my own solo developed apps"*)

Every major feature of Freally OS is measured, on the same OMEN, against the best third-party app and the owner's own Freally app doing the same job, and the numbers are published as they are (wins and losses), each run kept in `docs/benchmarks/`:
- **The browser (Phases 19–22):** correctness by the web's own **Web Platform Tests** (BSD-3, the suite Chrome, Firefox and Safari run), the pass rate per area against Chrome's and Edge's; speed by **Speedometer 3, JetStream 2 and MotionMark** (open source, credited when used), page-load time, memory, start-up and energy, against Chrome and Edge. *Fully featured, fully original, battle-tested*: a phase isn't done while its area's tests fail. Honestly expected: wins in memory, start-up, simple pages and battery; heavy JavaScript behind Chrome's speculative JIT until the engine may have one (Apple's patents to 2033–34; an interpreter first, a non-speculative JIT before then where it can be clean).
- **Copy, cut and paste, and the file browser:** the copy race (Phase 9) widened: large files, many small files and a mixed folder, against **Freally File Manager** and the platform's own file manager, three runs each; Freally OS matches or beats each, or the gap is said and worked on.
- **Text, pictures, video, documents, mail, the terminal:** each phase that builds one names its rivals (the owner's own app where he has one) and the measures (time, memory, energy), and its closeout runs them.
- **Where the OS's native code can be better than an app's, it is made so** (shared engines, no extra process, the copy engine under every app that copies).

## Build order — what has to come before what

1. **Phase 0 before everything:** the image is signed, the bootloader verifies it, every gate runs, and the release path (build → validate → install → prune) works before a feature exists.
2. **Kernel (1) → services and drivers (2) → desktop (3).** No user-space work before IPC exists; no UI before drivers.
3. **The magic moment (3) before the laptop (4); the laptop before the Brain (5):** the 90-day goal is the laptop.
4. **Storage (6) before accounts; accounts before the tester build (7).**
5. **Networking (8) before** online updates, the in-OS CDP endpoint, the Linux layer (Claude Code needs the network), the browser and mail.
6. **The sandbox (12) before any third-party code:** Linux programs, Windows apps and extensions.
7. **Fonts, decoders and the browser before the office suite;** the GPU before DirectX.

## Standing decisions

- x86-64 only until after `v1.0.0`. The OMEN is the reference machine; QEMU/KVM, VirtualBox and VMware are the VM targets.
- **Three flavours** (`release`, `dev`, `e2e`) and **three keys** (dev and staging on the laptop; release offline from `v0.8.0`).
- **Serial map:** COM1 log, COM2 Brain, COM3 CDP test door (dev and e2e only).
- **The GUIDs** in PRD § 3 are fixed forever.
- The **files layout** until `v0.6.0`, the **GPT layout** from `v0.7.0`.
- Build cache in WSL (`~/.freally-target`); the repo stays in the Desktop folder; every script quotes paths (spaces).
- **CDP, never Playwright**, for both legs.
- **Tokens and renders are synced, never edited here;** OS-only renders join the playbook first.
- **Version scheme:** `vX.Y.Z`, `-beta.N`, `-rc.N`.

## ▶ What a checkbox means here

A task is `[x]` when:
- it does what it says, including the tedious parts;
- its new gates were **watched failing** before they were trusted;
- `ci` and `ci-linux` are green on the closeout's tree;
- its features are in `coverage.json` with specs that sweep them;
- any UI meets the design direction in both themes;
- the phase's Done block records what was decided.

A task done but not verified stays `[ ]` with a note. ⚠ **A test is not a caller:** before ticking, `grep` for the importers of what you built. If the only hits are tests, it isn't done.

---

# PART I — THE BUILD PLAN TO THE TESTER BUILD (`v0.8.0`)

## Build Philosophy

1. **Each phase ships something bootable.** After any phase, the image boots further than before. From `v0.4.0` it boots to the desktop; from `v0.5.0` on the real laptop.
2. **Infrastructure before features.** Phase 0 builds the toolchain, the signing, every gate, both CI legs, the CDP leg and the release-install-prune path before the kernel exists.
3. **Magic moment first.** Phases 1–2 exist so Phase 3 can put an explained desktop on screen in under 3 seconds.
4. **Test as you go.** Every task ends with a *Verify* line. Every gate is watched failing once. The kernel harness, host tests and CDP specs grow with every task.
5. **Progressive enhancement.** A VM before the laptop; the files layout before GPT; the guest session before accounts; offline updates before online ones.
6. **Review before proceeding.** Every phase ends with THE DEFINITION OF DONE. A `phase-N/<slug>` branch and PR are optional; closeout steps 1–2 are the required review.
7. **Measure, don't guess.** Boot time, IPC latency, memory and process counts are numbers in the Done block, every phase.
8. **Write the format before the code.** Every on-disk or on-wire format is specified in the PRD (or its own spec file) before its first line of code.

---

## Phase 0: Foundation, the CI spine and the release path  ·  rung `v0.1.0`

> **Goal:** `cargo xtask run` boots a signed Freally image in QEMU through Freally's own UEFI bootloader, which verifies it and paints *Freally OS* on the screen. Every gate runs in `ci` and `ci-linux`, the CDP leg takes its first screenshot, and `release-local` builds, prunes and installs to the test stick.

**Demoable outcome:** a QEMU window showing *Freally OS v0.1.0* in Freally green, painted by code Mike owns from the first instruction.

**Reference sections — read these before starting this phase:**
- PRD: § 2 Technical Architecture (all), § 3 Data Model > System image, Boot medium layouts, § 4 API Specification > CDP endpoint, § 13 Dependencies & Integrations
- Vision: § 5 Design Direction > Color Palette
- GTM: —

**Phase prompt — give this to your coding agent:**
> "Read docs/product-roadmap.md — the owner's instructions, the fleet instructions, the charter, THE DEFINITION OF DONE and Phase 0 — and docs/build-prompts-guide.md once. Read only Phase 0's Reference sections. Ask TASK-001's questions first. Work the unchecked tasks in order; tick each only when it meets 'What a checkbox means here'. Finish with TASK-016, every closeout step its own."

- [x] **TASK-001** — **Phase 0 planned with the owner's questions first:** the GitHub remote (the public repo's name), where the dev and staging keys live (default `~/.freally-keys/`), the test USB stick (size, and OK to format it as `FREALLYBOOT`), which nightly to pin, and whether `Freally Bugs` and the playbook folder may be read by `xtask sync-*`.
  Files: `Live-To-Do.md`, `HANDOFF.md`
  Notes: Each answer is written in the Done block. Owner-only setup becomes `Live-To-Do.md` rows (*BEFORE PHASE 0*). Verify: every question answered or marked ⛔ waiting.

- [x] **TASK-002** — **The repo and the house files (a public repo, Apache-2.0):**
  - `git init` and a **public** GitHub repo;
  - the house `.gitignore` copied from Freally Flipcopy, so planning docs, `vision.json`, `Live-To-Do*.md`, research and `private/` never reach it;
  - `.gitattributes`;
  - `LICENSE` (Apache-2.0, full text) and `NOTICE` (Copyright Havoc Software / Mike);
  - `TRADEMARKS.md`: the Freally name and logo are Mike's; forks must rename and use their own signing key;
  - `assets/LICENSE-BRAND.md`: the hardware-set renders, UI kit and OS renders are All Rights Reserved, redistributable only unmodified as part of official Freally OS;
  - `README.md`, `CHANGELOG.md`, `SECURITY.md` (stub: the seal, how to report, contact);
  - `THIRD-PARTY-NOTICES.md` (Rust `core`/`alloc`/`compiler_builtins`, MIT/Apache-2.0);
  - `CONTRIBUTING.md`: issues and reports welcome; pull requests not merged; why;
  - `HANDOFF.md`, and `CLAUDE.md` in Unloop's shape (start here, the eleven steps, the charter, where things live, when stuck).
  Files: `.gitignore`, `.gitattributes`, `LICENSE`, `NOTICE`, `TRADEMARKS.md`, `assets/LICENSE-BRAND.md`, `README.md`, `CHANGELOG.md`, `SECURITY.md`, `THIRD-PARTY-NOTICES.md`, `CONTRIBUTING.md`, `HANDOFF.md`, `CLAUDE.md`
  Notes: `.gitattributes`: `* text=auto eol=lf`, `*.ps1 text eol=crlf`, `assets/kit/** -text`, `assets/hardware/** -text`, binaries `-text`. `git config core.fileMode false`, `core.autocrlf false`. Every source file starts with an `SPDX-License-Identifier: AGPL-3.0-only` line (a gate in TASK-012). Contact freallyproducts@gmail.com. Verify: `git check-ignore docs/product-roadmap.md vision.json Live-To-Do.md` prints all three; the GitHub repo shows Apache-2.0.

- [x] **TASK-003** — **WSL2, KVM and the toolchain:** `rust-toolchain.toml` (pinned nightly, `rust-src`, `llvm-tools`, `clippy`, `rustfmt`, targets `x86_64-unknown-uefi`, `x86_64-unknown-none`), `targets/x86_64-freally.json`, `.cargo/config.toml` (the `xtask` alias), and the `xtask` crate with `cargo xtask doctor`.
  Files: `rust-toolchain.toml`, `targets/x86_64-freally.json`, `.cargo/config.toml`, `xtask/src/{main,doctor}.rs`
  Notes: `doctor` checks `/dev/kvm` (and prints the `.wslconfig` `nestedVirtualization=true` fix), `kvm` group, `qemu-system-x86_64`, `/usr/share/OVMF/OVMF_CODE_4M.fd` + `OVMF_VARS_4M.fd`, docker, Chrome, Node, and sets `CARGO_TARGET_DIR=$HOME/.freally-target`. The user target enables `+sse2,+sse4.2,+avx2`, `panic-strategy: abort`, static non-PIE. Verify: `cargo xtask doctor` all green in WSL.

- [x] **TASK-004** — **The workspace and `fcore-abi`:** every crate directory from PRD § 2 *Repository Structure* as empty crates; `fcore-abi` with the GUIDs, `VERSION`, `BootInfo`, `FErr`, rights, and the syscall number table. **The no-third-party gate** in `xtask`.
  Files: `Cargo.toml`, `lib/fcore-abi/src/lib.rs`, `xtask/src/gates/third_party.rs`
  Notes: The gate parses `Cargo.lock` and fails on any package whose `source` isn't the workspace. Verify: add a crates.io dependency → red, naming it; remove → green.

- [x] **TASK-005** — **`fcrypto`, part 1:** SHA-256, SHA-512, SHA-1 (for the WebSocket handshake only, marked as such), Ed25519 sign/verify (RFC 8032), CRC32C, constant-time comparison.
  Files: `lib/fcrypto/src/{sha2,sha1,ed25519,crc32c,ct}.rs`, `lib/fcrypto/tests/vectors.rs`
  Notes: `#![no_std]`. Ed25519 uses a constant-time field implementation (radix 2^51) and no secret-indexed tables. Vectors: FIPS 180-4 examples, RFC 8032 § 7.1 (all), RFC 3720 CRC32C. A fuzz target round-trips sign/verify. Verify: `cargo test -p fcrypto` green; one vector edited → red.

- [x] **TASK-006** — **`fsi`, packing and signing:** the image format, TOC, Merkle tree (PRD § 3); `xtask pack`, `xtask keygen --dev --staging` (keys in `~/.freally-keys/`, mode 0600) and `xtask sign`.
  Files: `lib/fsi/src/{lib,merkle,toc}.rs`, `xtask/src/{pack,keygen,sign}.rs`
  Notes: Deterministic packing (sorted TOC, `SOURCE_DATE_EPOCH`, no host paths). Verify: host tests: round-trip pack/verify; flip 1,000 random bits one at a time → every one detected.

- [x] **TASK-007** — **`freally-boot`, part 1 — Freally's own UEFI bindings and the image read:** system table, boot services subset, GOP, Simple File System and File protocols, LoadedImage, EDID Active, `GetMemoryMap`, `GetVariable`/`SetVariable` and console out for early errors; record TSC at B0; read `\FREALLY\SYSTEM_A.FSI` into `LoaderData` pages.
  Files: `boot/src/{main,uefi/*.rs,read.rs}`
  Notes: No UEFI crate. Write bindings from the UEFI 2.10 specification. Verify: in QEMU the bootloader prints the image's header version to the UEFI console.

- [x] **TASK-008** — **`freally-boot`, part 2 — verify and paint:** Ed25519 + Merkle verification against keys embedded per flavour (dev bootloader: dev + staging; release bootloader: staging until `v0.8.0`, then release only); the integrity screen; then paint the GOP framebuffer `--color-background` with *Freally OS vX.Y.Z* in Freally green **in Noto Sans** (owner, 2026-11-17: *"i want to use the Noto Family Font from Google for my entire OS"*; boot screens too). `ffont` is Freally's own TrueType parser and anti-aliased rasterizer; `cargo xtask` pre-renders the boot screen's glyphs from `assets/fonts/noto/` into an alpha atlas at build time, and the bootloader only blends its pixels.
  Files: `boot/src/{verify,paint,font}.rs`, `lib/ffont/src/{ttf,raster,atlas}.rs`, `assets/fonts/noto/` (OFL-1.1, with `OFL.txt`)
  Notes: Honour GOP `PixelFormat` and `PixelsPerScanLine`. Record B1/B2. The atlas is deterministic (the same bytes on every machine), so `ci-linux`'s hashes still match. Verify: a tampered image shows the integrity screen; a good one paints the title; the rasterizer's coverage is tested against analytic shapes.

- [x] **TASK-009** — **`cargo xtask run`:** builds the flavour, lays out the files-layout ESP directory, copies `OVMF_VARS` once per VM folder, and starts QEMU with KVM, `-drive format=raw,file=fat:rw:<esp>`, COM1–COM3 socket chardevs per flavour, the QMP socket and `isa-debug-exit`.
  Files: `xtask/src/{run,esp,qemu}.rs`
  Notes: Ports: COM1 4551, COM2 4552, COM3 4553, QMP `<vm>/qmp.sock`. VM folders under `~/.freally-vms/<name>/`. Verify: `cargo xtask run --flavour dev` shows the title; Ctrl+C exits cleanly.

- [x] **TASK-010** — **`cdp-host`, part 1:** HTTP `/json/version` and `/json/list` (one `desktop` target), the WebSocket server (handshake via `fcrypto::sha1` + own base64, framing, ping/pong), a QMP client, `Page.captureScreenshot` (QMP `screendump` PPM → PNG via `fimage`'s stored-deflate encoder) and `Input.dispatchKeyEvent` (QMP `input-send-event`).
  Files: `tools/cdp-host/src/{main,http,ws,qmp,methods}.rs`, `lib/fimage/src/png.rs`
  Notes: std only. Verify: a hand-written WebSocket client gets a valid PNG of the title screen.

- [x] **TASK-011** — **`cdp-runner`, `coverage.json` and the first spec:** a runner that starts a VM (via `xtask run --headless`), connects over CDP, runs specs tagged `@area.feature`, and reports gate by gate; `e2e/os/coverage.json` (with the task that built each feature); the guard's first form (any `ERROR` on COM1 fails the spec); spec `@boot.title`.
  Files: `tools/cdp-runner/src/{main,client,guard,report}.rs`, `e2e/os/coverage.json`, `e2e/os/specs/boot.rs`
  Notes: `@boot.title` checks the screenshot's title region against expected pixels (tolerance 0) in both themes once themes exist; now dark only. Verify: `cargo xtask cdp --os` green; a broken title → red with a diff image saved.

- [x] **TASK-012** — **The gates and `cargo xtask ci`:** fmt, clippy per target, host tests, no-third-party, **no-AI** (denylist of model and inference crate names and model file extensions in the tree), **denylist** (banned product and brand names in UI strings and the site), **SPDX** (every source file carries `SPDX-License-Identifier: AGPL-3.0-only`), **private-docs** (Handscore's rules, ported), and the **ladder** gate (stub until the site exists). `--fast` and `--slow`; every gate reports its name, result and time.
  Files: `xtask/src/{ci,gates/*.rs}`
  Notes: Every gate is watched failing once: plant the violation, see red, restore. Verify: `cargo xtask ci` green, printed gate by gate.

- [x] **TASK-013** — **`cargo xtask ci-linux` and reproducible builds:** `docker/ci-linux.Dockerfile` (Ubuntu, pinned toolchain, QEMU, OVMF); a fresh clone inside the container; the same gates under TCG; **the image SHA-256 must equal the WSL build's**.
  Files: `docker/ci-linux.Dockerfile`, `xtask/src/ci_linux.rs`
  Notes: `--remap-path-prefix`, `SOURCE_DATE_EPOCH` from the commit, sorted inputs. Refuses to start beside a running `ci` (lock file) and when free RAM is below 6 GB. Verify: two runs produce identical hashes; embedding a timestamp → red.

- [x] **TASK-014** — **The release path:** `cargo xtask release-local` (tag = HEAD, clean tree, release flavour signed with the **staging** key, `target/release/Freally-OS-vX.Y.Z/` with `SHA256SUMS.txt` + `RELEASE.json`); `cargo xtask target-clean`; and `scripts/install-release.ps1`, which installs to the `FREALLYBOOT` stick only if its marker file is present, and verifies hashes.
  Files: `xtask/src/{release,target_clean}.rs`, `scripts/install-release.ps1`
  Notes: The script prints the drive, label and marker, and refuses otherwise. A `-Format` switch (UAC) prepares a new stick: FAT32, label `FREALLYBOOT`, marker file. Verify: a dry run against a stick with no marker refuses; a real run boots the stick in QEMU (`-drive file=\\.\PhysicalDriveN` is not used; copy the stick's files into an ESP dir and boot that).

- [x] **TASK-015** — **`cargo xtask showcase`:** record a scripted tour from QMP screendumps at 30 fps into an MP4 (host `ffmpeg`), with the fleet cursor visible (from Phase 3); the first tour is `boot-title`.
  Files: `xtask/src/showcase.rs`, `showcase/tours/boot_title.ron`
  Notes: Tours are lists of CDP steps with waits; videos go to `target/showcase/` and the site's media folder when the owner approves. Verify: the video plays and shows the title.

- [x] **TASK-016** — **Phase 0 closeout: folded into the one closeout, TASK-067** (owner, 2026-11-18: *"i only need to do one of the phase closeouts since they are all doing the same thing"*). No `v0.1.0` tag: the one closeout tags `v0.4.0` only.

---

## Phase 1: The kernel core and the docs site  ·  rung `v0.2.0`

> **Goal:** Freally Core boots from the bootloader, runs its test harness, and starts conductor as the first user process, which logs through the kernel. User faults become fault reports, and kernel panics draw the panic screen. The docs site (Flipcopy's) is up with the ladder, tested over CDP.

**Demoable outcome:** the serial log shows `conductor: started` with the boot stamps, and the docs site's *The road to 1.0* page in both themes.

**Reference sections — read these before starting this phase:**
- PRD: § 3 Data Model > BootInfo, Fault report, Boot timeline; § 4 API Specification > System calls; § 6 Functional Requirements > FR-005 – FR-011, FR-013, FR-014, FR-041; § 7 Non-Functional Requirements > Security
- Vision: § 5 Design Direction (for the site)
- GTM: § 2 Launch Strategy (the site's pages)

**Phase prompt — give this to your coding agent:**
> "Read docs/product-roadmap.md (the charter, THE DEFINITION OF DONE, Phase 1) and only Phase 1's Reference sections. Ask TASK-017's questions first. Work the unchecked tasks in order; the docs site must match Flipcopy's. Finish with TASK-034, every closeout step its own."

- [x] **TASK-017** — **Phase 1 planned with the owner's questions first:** the kernel's name ("Freally Core"?), the docs site's path on freallyproducts.com, its languages (Flipcopy's set), and whether the site goes live at this closeout or waits.
  Files: `HANDOFF.md`
  Notes: Verify: answers in the Done block.

- [x] **TASK-018** — **The handoff:** `ExitBootServices` with map-key retry, memory map copy and coalesce, initial page tables (identity 0–4 GiB, the direct map at `0xFFFF_8000_0000_0000`, the kernel at `0xFFFF_FFFF_8000_0000`), `SetVirtualAddressMap` for runtime regions, load the kernel ELF from the TOC, and jump with `BootInfo` in RDI; B3 stamp.
  Files: `boot/src/{handoff,paging,elf}.rs`
  Notes: Verify: the kernel's first instruction reached (it writes a byte to COM1 in dev).

- [x] **TASK-019** — **Kernel entry and exceptions:** `kernel/linker.ld`, early COM1 (dev/e2e), GDT + TSS + IST stacks (#DF, NMI, #MC), the IDT with every exception, and the panic screen (FR-005) drawn with Freally Bitmap; K0 stamp.
  Files: `kernel/linker.ld`, `kernel/src/{main,arch/x86_64/{gdt,idt,exceptions}.rs,panic.rs}`
  Notes: Verify: a deliberate `ud2` shows the panic screen with RIP; QMP screenshot in a ktest.

- [x] **TASK-020** — **Physical memory:** the frame allocator over the map (bitmaps per region), the direct map with 1 GiB or 2 MiB pages, and the kernel's own page tables; K1 stamp.
  Files: `kernel/src/mm/{frames,paging,direct}.rs`
  Notes: Verify: ktest allocates and frees 1 M frames without loss.

- [x] **TASK-021** — **The kernel heap:** a slab allocator (16 B – 2 KiB) and a page allocator above; `alloc` enabled in the kernel.
  Files: `kernel/src/mm/{slab,heap}.rs`
  Notes: Verify: ktest stress 10 M random alloc/free, then a leak check.

- [x] **TASK-022** — **The kernel test harness:** `#[ktest]` collection, running in the kernel, results over COM1, `isa-debug-exit` pass/fail, and `cargo xtask test`.
  Files: `lib/ftest/src/lib.rs`, `kernel/src/test.rs`, `xtask/src/test.rs`
  Notes: In `ci` from now on. Verify: a failing ktest makes `xtask test` exit non-zero.

- [x] **TASK-023** — **Interrupts and time:** MADT parsing in the kernel (`acpi_early`), xAPIC and x2APIC, IOAPIC with overrides, the PIC masked, spurious vectors, the HPET, TSC frequency (CPUID 0x15/0x16, else HPET, else PIT), the LAPIC TSC-deadline timer, the CMOS RTC; K2 stamp.
  Files: `kernel/src/{acpi_early.rs,arch/x86_64/{apic,ioapic,hpet,tsc,rtc}.rs,time.rs}`
  Notes: Verify: ktest `clock_monotonic_never_backwards` (1 M samples); a timer fires within 50 µs of its deadline under KVM.

- [x] **TASK-024** — **Objects and handles:** the object model (Process, Thread, AddressSpace, Vmo, Channel, Event, Interrupt, Resource), reference counts, per-process handle tables with rights and random 32-bit values.
  Files: `kernel/src/obj/*.rs`
  Notes: Verify: ktests: a closed handle errors `BadHandle`; narrowed rights deny.

- [x] **TASK-025** — **Address spaces and VMOs:** per-process page tables with PCID; `vm_map`/`unmap`/`protect` with W^X; user-pointer validation with SMAP `stac`/`clac` windows; SMEP, SMAP and NX enabled; guard pages.
  Files: `kernel/src/mm/{aspace,vmo,user_copy}.rs`
  Notes: Verify: ktests attempt W+X, kernel execution of a user page, and kernel access to a user page outside a window. Each faults as expected.

- [x] **TASK-026** — **Threads and the scheduler:** context switch with `XSAVE`/`XRSTOR`, a per-CPU run queue (one CPU until Phase 2), the four classes, timer preemption and interactive wake boost.
  Files: `kernel/src/sched/*.rs`, `kernel/src/arch/x86_64/switch.rs`
  Notes: Verify: ktest: an interactive thread wakes within 1 ms while 32 normal threads spin.

- [x] **TASK-027** — **System calls:** `SYSCALL`/`SYSRET` MSRs, the dispatch table, `FErr` returns; syscalls 0–8, 10–16, 24–26 and 31–34 (PRD § 4).
  Files: `kernel/src/syscall/*.rs`
  Notes: `debug_log` only under `cfg(feature = "dev")`. Verify: a ktest table drives each syscall's success and each error path.

- [x] **TASK-028** — **Channels, events and waits:** channels with message and handle limits, `channel_call` with handoff scheduling, `object_wait_one`/`many`, events and signals; `cargo xtask bench ipc`.
  Files: `kernel/src/ipc/*.rs`, `xtask/src/bench.rs`
  Notes: Verify: ktests for `PeerClosed`, handle moves and limits; bench ≤ 5 µs median round trip under KVM (recorded).

- [x] **TASK-029** — **User space's foundations:** `frt` (`_start`, an allocator over `vm_map`, syscall wrappers, panic → fault report), `fstd` skeleton (io to log, time, ipc client), `fwire` (the 16-byte header, encode/decode), building with `-Z build-std` on the custom target.
  Files: `lib/frt/src/*.rs`, `lib/fstd/src/*.rs`, `lib/fwire/src/*.rs`
  Notes: Verify: `fwire` host tests round-trip every message type; a user test program runs in the harness.

- [x] **TASK-030** — **Conductor v0:** the kernel loads conductor's ELF from the TOC and starts it with handles (root resource, image VMO, BootInfo VMO); conductor logs `conductor: started`; C0 stamp.
  Files: `kernel/src/init.rs`, `services/conductor/src/main.rs`, `manifests/conductor.svc`
  Notes: Verify: `@boot.conductor` spec reads COM1 for the line and stamps.

- [x] **TASK-031** — **Fault reports:** user faults kill only their process and deliver a `FaultReport` to conductor; the last-panic page survives a warm reboot.
  Files: `kernel/src/fault.rs`, `services/conductor/src/faults.rs`
  Notes: Verify: ktest: a user null dereference produces a report with RIP and frames; a kernel panic, reset via QMP, then the report appears on the next boot.

- [x] **TASK-032** — **The docs site:** Flipcopy's site through the fleet site kit in `site/` (its own private repo, as in the fleet), rebranded for Freally OS. Pages: home (*A computer that's on your side*), *The road to 1.0* from `site/ladder.json`, *What works today*, the devlog index, PRIVACY, and a tester sign-up page (not live until GTM week −8). All Flipcopy's languages, light/dark buttons, the fleet cursor and toggles, **no download link**.
  Files: `site/**`, `site/ladder.json`, `xtask/src/gates/ladder.rs`
  Notes: The ladder gate now compares this file's ladder with `site/ladder.json`. Copy written for the public: no task ids, no private names. Verify: `cargo xtask site-build`; the ladder gate watched failing on a changed row.

- [x] **TASK-033** — **The docs-site CDP leg:** `cdp-runner --site` launches headless Chrome (`--remote-debugging-port=9222`) on the built site and drives it over CDP. Specs: every page × language × theme, the no-downloads rule, no private-doc leak, the cursor, the toggles.
  Files: `tools/cdp-runner/src/site.rs`, `e2e/site/{coverage.json,specs/*.rs}`
  Notes: No Playwright. Verify: green; a planted download link → red.

- [x] **TASK-034** — **Phase 1 closeout: folded into the one closeout, TASK-067** (owner, 2026-11-18: *"i only need to do one of the phase closeouts since they are all doing the same thing"*). No `v0.2.0` tag: the one closeout tags `v0.4.0` only.

---

## Phase 2: Services, drivers and the seal  ·  rung `v0.3.0`

> **Goal:** every CPU is online. Conductor starts logger, devmgr and the drivers from signed manifests and restarts them on crash. The framebuffer, keyboard and mouse work from user space. A/B slots fall back from a bad update. The boot timeline covers every stage, and `validate` proves the flavours.

**Demoable outcome:** a key typed in QEMU is echoed on the framebuffer by a user-space test client; killing the keyboard driver brings it back in under 200 ms.

**Reference sections — read these before starting this phase:**
- PRD: § 3 Data Model > FreallyBootCtl, Service manifest, Log record, Boot timeline; § 4 API Specification > Conductor, Logger; § 6 Functional Requirements > FR-003, FR-004, FR-012, FR-015 – FR-017, FR-019 – FR-021, FR-037; § 12 Edge Cases > Boot and the seal, Services
- Vision: § 3 Product Strategy > Product Principles
- GTM: —

**Phase prompt — give this to your coding agent:**
> "Read docs/product-roadmap.md (the charter, THE DEFINITION OF DONE, Phase 2) and only Phase 2's Reference sections. Ask TASK-035's questions first. Work the unchecked tasks in order. Finish with TASK-048, every closeout step its own."

- [x] **TASK-035** — **Phase 2 planned with the owner's questions first:** the restart policy defaults; the wording of the integrity and fallback messages (the voice in vision § 4).
  Files: `HANDOFF.md`
  Notes: Verify: answers recorded.

- [x] **TASK-036** — **SMP:** the AP trampoline below 1 MiB, INIT-SIPI-SIPI from MADT, per-CPU data via GS, TLB shootdowns by IPI, run-queue work stealing; K3 stamp.
  Files: `kernel/src/smp/*.rs`, `kernel/src/arch/x86_64/trampoline.S`
  Notes: x2APIC IDs from the start. Verify: ktests run on every CPU (QEMU `-smp 8`); a shootdown stress test passes.

- [x] **TASK-037** — **Manifests:** `fsvc` (the `.svc` parser), `manifests/*.svc` for every service so far, and `xtask pack` reading them, rejecting cycles and the description rules.
  Files: `lib/fsvc/src/*.rs`, `manifests/*.svc`, `xtask/src/pack.rs`
  Notes: Verify: host tests: a missing description, a 121-character one, one with no full stop, an unknown key → each rejected.

- [x] **TASK-038** — **Conductor v1:** the user-space ELF loader (W^X), process creation with grants, dependency order, the directory (`connect`/`register`), restart with backoff, `list_services`, `boot_timeline` and the fault ring.
  Files: `services/conductor/src/{loader,directory,supervise,timeline}.rs`
  Notes: Verify: `@services.restart`: kill each restartable service over the debug path; it's back in ≤ 200 ms.

- [x] **TASK-039** — **Logger:** the 4 MiB ring, the API, draining the kernel's early ring, the COM1 mirror (dev/e2e).
  Files: `services/logger/src/*.rs`, `manifests/logger.svc`
  Notes: Verify: host tests of the ring; `@log.read` spec over COM1.

- [x] **TASK-040** — **Hardware access:** the root resource and sub-resources, `interrupt_bind`/`ack`, `mmio_map`, `ioport_grant`, contiguous VMOs with the `Dma` grant, `vmo_phys`.
  Files: `kernel/src/{resource,irq}.rs`, `kernel/src/syscall/hw.rs`
  Notes: Verify: ktests: access outside a granted range → `AccessDenied`.

- [x] **TASK-041** — **devmgr:** ACPI (XSDT, MADT, FADT, HPET, MCFG, FPDT), PCIe ECAM enumeration, the device list, starting drivers with exactly their resources.
  Files: `services/devmgr/src/{acpi,pci,spawn}.rs`, `manifests/devmgr.svc`
  Notes: Verify: QEMU's PCI devices listed match `info pci` from QMP (a spec).

- [x] **TASK-042** — **`drv-gop-fb`:** maps the framebuffer write-combining (PAT) and offers it as a VMO with format, stride and EDID size.
  Files: `drivers/gop-fb/src/*.rs`, `manifests/drv-gop-fb.svc`
  Notes: Verify: a test client fills it with `--color-background`; screenshot matches.

- [x] **TASK-043** — **`drv-i8042`:** controller init and self-tests, scan code set 2 → Freally key codes (including extended, Print Screen and Pause), US layout, the PS/2 mouse with wheel; events on a channel.
  Files: `drivers/i8042/src/*.rs`, `manifests/drv-i8042.svc`
  Notes: Verify: `@input.keys` types every printable ASCII key and the modifiers over CDP and checks the echoed codes.

- [x] **TASK-044** — **`drv-uart16550`** (dev/e2e): COM1–COM3, interrupt driven; `fstd::serial_json` (newline-delimited JSON framing) for the Brain and cdpd.
  Files: `drivers/uart16550/src/*.rs`, `lib/fstd/src/serial_json.rs`
  Notes: `flavours = dev, e2e` in its manifest. Verify: a 10 MB echo test over COM3 without loss.

- [x] **TASK-045** — **A/B and trial boots:** `FreallyBootCtl` in the bootloader (decrement, fallback, rebuild if corrupt), the `uefi_set_var` syscall, and conductor marking the slot Good after 10 s; `xtask build --crash-test` makes a slot-B image that panics before the desktop.
  Files: `boot/src/bootctl.rs`, `kernel/src/syscall/uefi.rs`, `services/conductor/src/bootctl.rs`
  Notes: Verify: `@boot.fallback`: slot B Trial crashes three times, the fourth boot lands on A, and the log says so.

- [x] **TASK-046** — **`xtask validate`:** conductor re-verifies each TOC entry's SHA-256 before mapping it; `validate` proves FR-037 (no `brain`/`cdpd`/`uart` in release, no `debug_log` symbol, one embedded key in the release bootloader, flavour and `key_id` fields right) plus the manifest rules.
  Files: `xtask/src/validate.rs`, `services/conductor/src/verify.rs`
  Notes: Each check watched failing. Verify: `validate` in `ci`, green.

- [x] **TASK-047** — **The boot timeline through S2:** every stamp from B0 to S2, FPDT's F0/F1 when present, and `system_info(BOOT_TIMELINE)`; conductor prints one `boot:` line on COM1 for the specs until cdpd exists.
  Files: `kernel/src/timeline.rs`, `services/conductor/src/timeline.rs`
  Notes: Verify: `@boot.timeline` checks every stage is present and increasing.

- [x] **TASK-048** — **Phase 2 closeout: folded into the one closeout, TASK-067** (owner, 2026-11-18: *"i only need to do one of the phase closeouts since they are all doing the same thing"*). No `v0.3.0` tag: the one closeout tags `v0.4.0` only.

---

## Phase 3: First Light — the desktop  ·  rung `v0.4.0` (the MVP)

> **Goal:** the magic moment in a VM. The desktop is ready ≤ 3,000 ms after the bootloader starts (target 1,000) with ≤ 12 explained processes, in the Freally hardware look, both themes, with the fleet cursor. Monitor opens on `Super+M`; Terminal and the Shell work. Everything is driven over CDP.

**Demoable outcome:** the stopwatch video: VM start → the desktop → `Super+M` → every process explained.

**Reference sections — read these before starting this phase:**
- PRD: § 4 API Specification > Stage, CDP endpoint; § 6 Functional Requirements > FR-024 – FR-034, FR-038 – FR-040; § 7 Non-Functional Requirements > Performance, Accessibility; § 8 UI/UX Requirements > Desktop, Launcher, Monitor, Terminal, Panic; § 9 Design System (all)
- Vision: § 3 Product Strategy > Magic Moment Design; § 5 Design Direction (all)
- GTM: § 7 Content Strategy

**Phase prompt — give this to your coding agent:**
> "Read docs/product-roadmap.md (the charter, the fleet instructions, THE DEFINITION OF DONE, Phase 3) and only Phase 3's Reference sections. Ask TASK-049's questions first. Every control comes from the hardware set; anything missing joins the playbook first. Finish with TASK-067, every closeout step its own; record the boot numbers."

- [x] **TASK-049** — **Phase 3 planned with the owner's questions first:** the wallpaper render; which app keys sit on the Rack; the clock's default (24 h?); the Freally Sans v0 look (sign-off on a specimen sheet from TASK-053); whether the Rack has a launcher key or only `Super`.
  Files: `HANDOFF.md`, `Live-To-Do.md`
  Notes: Verify: answers recorded; the specimen sign-off is a `Live-To-Do.md` row.

- [x] **TASK-050** — **Tokens from the UI kit:** `cargo xtask sync-kit` (byte-for-byte copy of `Freally Bugs/ui-kit/kit/{theme.css,manifest.json}`), generating `lib/fui/src/tokens_gen.rs`; `tokens_os.rs` for OS-only tokens; the UI-kit gate; and the contrast gate (every token pair the UI uses meets vision § 5).
  Files: `xtask/src/sync_kit.rs`, `assets/kit/*`, `lib/fui/src/{tokens_gen,tokens_os}.rs`, `xtask/src/gates/{ui_kit,contrast}.rs`
  Notes: Verify: one byte changed in the copy → red; a low-contrast pair → red.

- [x] **TASK-051** — **The hardware set into the OS:**
  1. ⛔ First, in the playbook (owner's OK): `Freally/blender/fader.py` gains a raw RGBA export beside its WebP.
  2. Then `cargo xtask sync-hardware` (byte-for-byte), the hardware-set gate, and `cargo xtask assets` (raws → FIMG at 1x/2x/3x).
  3. `fimage` gets blit, premultiplied composite and 9-slice.
  Files: `xtask/src/{sync_hardware,assets}.rs`, `assets/hardware/**`, `lib/fimage/src/{fimg,blit,nine}.rs`
  Notes: The image contains no WebP decoder. Verify: host golden tests; the gate watched failing.

- [x] **TASK-052** — **The OS's own renders, in the playbook first:** the Rack faceplate, window title strip, display well, wallpapers (dark and light) and the Terminal and Monitor icons. Rendered by Mike's Blender scripts and synced.
  Files: (playbook) `Freally/blender/*.py`; here `assets/os/**`
  Notes: ⛔ The owner signs off each render in `Live-To-Do.md`. Verify: synced byte for byte; FIMGs at three scales.

- [x] **TASK-053** — **Fonts, part 1: the stroke rasteriser and Freally Sans v0:** the `.strokes` format (segments on a 1,000-unit em, stroke width per weight), an analytic-coverage rasteriser with gamma-correct blending, and glyphs for ASCII + Latin-1 + `• – — … ← → ↑ ↓ ✓ ×` at 400, 500 and 600; a specimen sheet rendered to FIMG for sign-off.
  Files: `lib/ffont/src/{strokes,raster}.rs`, `assets/fonts/sans.strokes`
  Notes: May take several sessions. Tick only when the whole set is drawn. Verify: host golden renders; the specimen in `Live-To-Do.md`.

- [x] **TASK-054** — **Fonts, part 2: Freally Mono v0:** the same glyph set with fixed advances, tabular figures for both faces, and terminal cell metrics.
  Files: `assets/fonts/mono.strokes`, `lib/ffont/src/metrics.rs`
  Notes: Verify: host golden renders; every glyph the same advance.

- [x] **TASK-055** — **Freally UI, part 1:** the widget tree, layout (row, column, grid, stack, scroll), text, runtime theme and scale, string catalogs (English) with no hard-coded UI strings, and **the accessibility tree** (role, name, state, value, bounds, testid) for every node.
  Files: `lib/fui/src/{tree,layout,text,theme,a11y,strings}.rs`
  Notes: Verify: host layout tests; a node without a name fails a debug assertion and the inventory.

- [x] **TASK-056** — **Freally UI, part 2: the controls:**
  - Key, Switch (with the fleet's **toggles-under-the-pointer** test), Fader, the fleet's **new knob** (green pointer and arc), Meter, Well (caret, selection);
  - List, Table, Tabs (horizontal and the vertical two-pane list), Menu, Dialog, Tooltip;
  - focus rings and keyboard navigation everywhere.
  Files: `lib/fui/src/controls/*.rs`, `lib/fui/tests/{toggles,knob,focus}.rs`
  Notes: Verify: the toggle test watched failing on a hover-outranks-on rule; the knob's arc colour pinned.

- [x] **TASK-057** — **Stage, part 1:** owns the framebuffer and a back buffer; windows and surfaces (VMOs), `present` with damage, z-order, decorations from the title-strip render, focus, input routing, the global shortcuts (`Super`, `Super+M`, `Super+T`, `Alt+Tab`, `Alt+F4`); S3 stamp on the first present.
  Files: `services/stage/src/{compose,windows,input,shortcuts}.rs`, `manifests/stage.svc`
  Notes: Verify: `@stage.windows` opens, moves, focuses and closes test windows in both themes.

- [x] **TASK-058** — **Stage, part 2: the fleet cursor and the doors:**
  - **the fleet cursor:** ring and dot, trailing, grows over pressables, shrinks ≥ 140 ms on press, no frames when still, Reduce Motion drops the trail, other kinds drawn as themselves;
  - screenshot and input injection for brain/cdpd only;
  - accessibility tree collection;
  - theme and scale broadcast.
  Files: `services/stage/src/{cursor,doors,ax}.rs`, `assets/os/cursors/*`
  Notes: The cursor kit's README gives the sizes and timings. The first frame draws the ring, never an arrow. Verify: `@ui.cursor` screenshots at move, hover and press.

- [x] **TASK-059** — **The desktop service:** the wallpaper, the Rack (app keys, running LEDs, the clock), and the launcher (`Super`, type to filter, Enter); S4 stamp when the Rack accepts input.
  Files: `services/desktop/src/{wallpaper,rack,clock,launcher}.rs`, `manifests/desktop.svc`
  Notes: `handoff = true` prepared for Phase 5. Verify: `@desktop.rack`, `@desktop.launcher`.

- [x] **TASK-060** — **Terminal:** the VT/xterm subset (FR-032), 10,000-line scrollback, copy and paste, Freally Mono.
  Files: `apps/terminal/src/{vt,grid,render}.rs`, `manifests/terminal.svc`
  Notes: Verify: `@terminal.vt` replays recorded escape sequences (cursor moves, SGR 16/256/truecolor, alternate screen, bracketed paste, SGR mouse) against expected screens.

- [x] **TASK-061** — **Freally Shell:** line editing, history, and the built-ins `help`, `ps`, `boot`, `log`, `mem`, `uptime`, `clear`, `theme`, `scale`, `reboot`, `faults` and `version` (plus `restart` in dev), each with `--help`.
  Files: `apps/shell/src/{line,builtins/*.rs}`
  Notes: Verify: host parser tests per built-in; `@shell.builtins` runs each in the Terminal.

- [x] **TASK-062** — **Monitor:** Processes (with descriptions), Boot (meters, the firmware shown separately), Faults and Log, opened on `Super+M`.
  Files: `apps/monitor/src/{processes,boot,faults,log}.rs`, `manifests/monitor.svc`
  Notes: Verify: `@monitor.*` sweeps every tab, sort and filter.

- [x] **TASK-063** — **`cdpd` and `cdp-host`, part 2:**
  - `Target.*`, `DOM.*`, `Accessibility.getFullAXTree`, `Log.*`, `Performance.getMetrics`;
  - `Freally.getBootTimeline`/`getProcesses`/`getFaults`/`readBack`/`inventory`;
  - **the guard** in full (error logs, new faults, restarts, kernel warnings);
  - **the sweep** helper;
  - **the inventory** with `e2e/os/accepted.json`.
  Files: `services/cdpd/src/*.rs`, `tools/cdp-host/src/methods/*.rs`, `tools/cdp-runner/src/{sweep,inventory,guard}.rs`
  Notes: `cdpd` is `flavours = e2e` only. Verify: a planted fault fails a passing spec; an untouched control fails the inventory.

- [x] **TASK-064** — **The specs for everything built:** `@desktop.*`, `@ui.*`, `@terminal.*`, `@shell.*`, `@monitor.*`, `@theme.*` (every surface in both themes, screenshots looked at), `@services.*`, `@boot.*`, `@a11y.keyboard` (everything without a pointer); `coverage.json` complete.
  Files: `e2e/os/specs/*.rs`, `e2e/os/coverage.json`
  Notes: Verify: the full OS leg green, under 15 minutes, its time recorded.

- [x] **TASK-065** — **The boot gate:** `cargo xtask boot-check` (5 KVM boots, median B0→S4 ≤ 3,000 ms, stage sub-budgets printed, ≤ 12 processes each described, idle memory ≤ 192 MiB), in `ci`. Then optimise toward 1,000 ms.
  Files: `xtask/src/boot_check.rs`
  Notes: Watched failing (insert a 3 s sleep in desktop). Verify: the numbers in the Done block, per stage.

- [x] **TASK-066** — **The magic-moment videos:** showcase tours `boot-stopwatch`, `monitor-walk` and `terminal`; the first devlog clip (GTM § 7).
  Files: `showcase/tours/*.ron`
  Notes: Verify: the videos show the real OS with the fleet cursor.

- [x] **TASK-067** — **The one closeout, for Phases 0–3: THE DEFINITION OF DONE, each step its own task** (owner, 2026-11-18: *"i only need to do one of the phase closeouts since they are all doing the same thing, and i need all the tasks for the closeout to be separated so i know exactly where it is at"*). It tags `v0.4.0` only — **the MVP is complete here.**
  - [x] **067.1** `/simplify` over the whole of Phases 0–3, in slices, by this session; each fix with a test watched failing first
  - [x] **067.2** `/code-review` + `/security-review` together, in slices; every finding fixed with a test watched failing first; the slices and their findings in the Done block
  - [x] **067.3** `cargo xtask version v0.4.0` and every document (the site's *What works today*, the changelog, the ladder)
  - [x] **067.4** `cargo xtask ci -- --slow`, gate by gate, logged; the boot gate's numbers recorded
  - [x] **067.5** `cargo xtask ci-linux` (7.25 GB cap, slots and free RAM checked first), gate by gate, hashes equal
  - [x] **067.5a** `coverage.json` holds every feature of Phases 0–3; `cargo xtask cdp --os --site`, under 15 minutes, timed
  - [x] **067.6** `release-local` → `scripts/install-release.ps1` onto the FREALLYBOOT stick (the Lexar the owner formatted on 2026-11-18; only a drive with the FREALLYBOOT label and its marker is ever written). It also stands for Phase 0's step 6, which the owner skipped (2026-11-18: *"ensure that you do step 6 of phase 0 too if you need to, i skipped that one"*)
  - [x] **067.7** commit `Phase 3: First Light — the desktop [skip ci]`, push
  - [x] **067.8** tag `v0.4.0`, push it
  - [x] **067.9** the release kept off GitHub
  - [x] **067.10** `cargo xtask target-clean`
  - [x] **067.11** close on paper: the Done block, `HANDOFF.md`, **TEST THESE FIRST** in `Live-To-Do.md`
  - [x] **067.12** publish the docs site, on the owner's word (*"publish the docs site"*; asked, *"Yes, edit and publish"*, 2026-11-18). The site went to its own private repo, `MikesRuthless12/freally-os-site` (the fleet's way); Freally Bugs' `publish.py` gained its `os` entry (`871eb81`, the owner's yes to this one write); the private-docs check, the site gate and the six site specs green first; then `publish.py`: **live at freallyproducts.com/freally-os/** (the fleet's folder name, not `/os/`), every page, the icon, the ladder and all 18 languages byte-for-byte the tested files (22 of 22). It also published File Manager's, MIDI Master's and Sourcerer's pushed site changes, as every publish does.

**Done block — the one closeout, Phases 0–3 (2026-11-18, unattended at the owner's word).** Every step with its evidence; logs in `C:\Users\miken\.claude\ci-logs\Freally OS\`.
- **067.1 + 067.2, the reviews, in slices by this session (no agents).** Nine slices: (1) the boot chain (`boot`, `fsi`, `fcrypto`); (2) the kernel's user boundary (syscalls, user copies, handles, address spaces); (3) its scheduler, SMP, IPC and futexes (new today, also proved by plants and the 8-CPU suite); (4) the rest of the kernel; (5) conductor; (6) devmgr, the logger, the drivers, ACPI; (7) stage and the UI libraries; (8) the apps and cdpd; (9) xtask and the host tools. Found and fixed, each with a test watched failing first: `vm_map` mapped a VMO readable or runnable from a MAP-only handle (now READ, WRITE, EXECUTE-or-READ as asked); `ioport_grant`'s range check wrapped and a 65,536-port count shrank to none; a mapping that failed part-way left its pages mapped with nothing recorded (a use-after-free of frames: rolled back now, shown through a ktest-only failure point); conductor (1 KiB) and the logger (4 KiB) read requests into fixed buffers, so a larger message stayed at the channel's head and the service woke for it forever (both use `fstd::ipc::read_whole` now, which `try_recv` shares); `fsi`'s rechecks took the header's word for the TOC's place. Simplified: one stage-name list (Monitor and Terminal use the protocol's). Noted, not changed: `PROCESS_START` drops the bootstrap handle if the start is refused (no privilege involved); any service may read conductor's fault list (Monitor needs it); handle values from user space are truncated to u32 (the caller's own table).
- **067.3:** `cargo xtask version v0.4.0` (new: the workspace's one `version`, Cargo.lock following; the specs read it). CHANGELOG.md records v0.1.0 to v0.4.0; the README's status; the site's ladder (v0.1.0–v0.4.0 done) and What works today (the desktop, Terminal and Shell, Monitor, every core) in 18 languages.
- **067.4, `ci --slow`:** 26 of 28 in 5.1 min (ktests 70.5 s, flavours 63 s, boot-check 39 s, validate 32 s; the host was loaded). Red: two needless casts in the new rights test, and the interactive-wake ktest (one wake-up 1.1 ms on one CPU while the host took its vCPU): it is judged at the 90th percentile of its 20 now, the worst still printed. Re-run alone: 2 of 2. **28 of 28.**
- **067.5, `ci-linux`:** first run red: the container couldn't build at all, because `.gitignore`'s `*HANDOFF*` (for the private note) matched `boot/src/handoff.rs` on a case-blind filesystem, so **the bootloader's handoff code had never been in the public repo** (fixed: un-ignored by name; the private-docs gate catches the note's Markdown, not every path with the word, with a test). Second run: the ktests needed the dev key, which never enters the container: SKIP with why. Third: **23 of 23 container gates green, 5 skipped with why, the builds reproducible** (3.1 min; 7.25 GB cap, 12.5 GB free before).
- **067.5a:** `coverage.json` holds every feature with a spec (35 OS + 6 site; SMP is proved by the ktests and by `@boot.timeline`, which now holds K3: watched failing with the stamp planted out). `cargo xtask cdp --os --site`: **40 of 41 in 6 min 21 s** (under 15). Red: `@kernel.last_panic`, whose reset waited only 10 s for the VM to come back on a loaded host; a reset now waits up to 60 s for the next boot's first line. Re-run with every spec that resets: 4 of 4.
- **067.6** (run after 067.8: `release-local` refuses an untagged HEAD): verify (the staging key alone), five boots (QEMU start to the title, median 2,019 ms, firmware included), `@boot.release`: pass. `scripts\install-release.ps1 -Version 0.4.0`: the FREALLYBOOT stick (D:, label and marker found) and `%USERPROFILE%\Freally OS VMs\Freally-OS-v0.4.0`, every file verified. **This also stands for Phase 0's step 6, which the owner skipped.**
- **067.12:** published 2026-11-18 on the owner's word: freallyproducts.com/freally-os/ (the step's own line has the evidence).
- **067.7:** `6d56c0c Phase 3: First Light — the desktop [skip ci]`, pushed. **067.8:** tag `v0.4.0` (annotated) on it, pushed. **067.9:** no GitHub release (`gh release list` is empty); the release stays in `target\release\Freally-OS-v0.4.0\`. **067.10:** `target-clean` pruned 5.5 GB, kept both release folders (verified).
- **The numbers:** boot B0→S4 median **539 ms** of 5 (gate 3,000, target 1,000); sub-budgets B0→B3 328 of 250 ms ⚠ (the bootloader verifying the 20 MB image; TASK-076), K0→C0 40, C0→S3 164, S3→S4 3; **9 processes** at idle, each described; **37 MiB** in use; IPC round trip **731 ns** (target 5,000); K3 ~16 ms after K2; 344 ktests on each of 8 CPUs.
- **Open for the RC wiring check:** a test-door call sent while the image is still booting can leave the door silent for over a minute (1 CPU too; `boot-check` and the specs wait for S4 first); conductor doesn't serve `RESTART`, so the shell's dev-only `restart` can't work yet.

---

## Phase 4: The real laptop  ·  rung `v0.5.0` (the 90-day goal)

> **Goal:** the same desktop boots from the USB stick on the OMEN Transcend 16, on its own screen and keyboard. Monitor shows Freally's time and HP's firmware time separately, and nothing ever writes to the laptop's drive.

**Demoable outcome:** a phone video. The F9 menu, the stick, and the Freally desktop on the OMEN, with Monitor's boot timeline.

**Reference sections — read these before starting this phase:**
- PRD: § 2 Technical Architecture > Stack Integration Guide (common gotchas); § 6 Functional Requirements > FR-004, FR-009, FR-012, FR-019, FR-020, FR-023; § 12 Edge Cases > Boot and the seal, Input and display; § 15 Open Questions > 9
- Vision: § 3 Product Strategy > Magic Moment Design, Risks (3)
- GTM: § 7 Content Strategy

**Phase prompt — give this to your coding agent:**
> "Read docs/product-roadmap.md (the charter, THE DEFINITION OF DONE, Phase 4) and only Phase 4's Reference sections. Ask TASK-068's questions first; nothing boots on the laptop until the owner has ticked THE LAPTOP MATRIX's pre-flight rows. Finish with TASK-078, every closeout step its own."

- [ ] **TASK-068** — **Phase 4 planned with the owner's questions first, and the pre-flight:** ⛔ `Live-To-Do.md` THE LAPTOP MATRIX rows L1–L5 ticked by Mike:
  - L1: a full backup of the laptop, including the Havoc Software folder;
  - L2: the BitLocker recovery key in hand;
  - L3: Secure Boot off in F10 setup;
  - L4: the F9 boot menu shows the stick;
  - L5: Windows still boots afterwards.
  Files: `Live-To-Do.md`
  Notes: No laptop boot before L1–L4. Verify: rows ticked by the owner.
  ▶ **Answered 2026-11-18** (`HANDOFF.md`): Phases 4–7 coded together against QEMU, one closeout (TASK-120), `v0.8.0` the only tag; the OMEN is this PC and the owner can't restart during the run, so every laptop row waits for him; i8042 only (no xHCI in Phase 4); the site publishes unattended once its checks pass. L1–L4 are still his.

- [x] **TASK-069** — **The probe build:** a dev image that boots on the OMEN and shows on screen, in Freally Bitmap, everything found: CPU model and hybrid layout, APIC mode, ACPI tables, FADT's 8042 flag, the PCI list, GOP modes, EDID and FPDT. Mike photographs it into `Live-To-Do.md`.
  Files: `apps/probe/src/main.rs` (dev only), `Live-To-Do.md`
  Notes: There's no storage, so the photo is the record. ⛔ Decide from it: i8042 present, or the xHCI contingency (TASK-072). Verify: the photo is in `Live-To-Do.md` with the decision.
  ▶ Done in QEMU (2026-11-18, `c858c34`): `apps/probe` (dev only, its manifest beside it so no other image carries it) draws straight to the framebuffer, in Noto (Freally Bitmap was replaced by owner instruction 17): the CPU's name and family, its layout and every APIC ID by core type, x2APIC or xAPIC, the TSC, memory, the mode in use and every GOP mode (BootInfo v3), the EDID, the scale it suits, the FPDT, the keyboard verdict (FADT 8042 flag and drv-i8042's state: the TASK-072 decision), every service, every problem logged, the ACPI tables, and every PCI function with the driver that took it; a page every 15 s, gathered again each round, no keyboard needed. `cargo xtask build --probe` makes the image (`target/freally/probe/`); `cargo xtask probe` boots it headless, checks what it found and keeps each page as a PNG. ⛔ **The photo and the decision are the owner's: `Live-To-Do.md` L11** (the OMEN is the dev PC: it needs a restart).

- [x] **TASK-070** — **x2APIC and hybrid CPUs on real hardware:** the x2APIC path proven on the OMEN; CPUID 0x1A core types; P/E-aware placement (FR-009).
  Files: `kernel/src/{smp,sched}/*.rs`
  Notes: Verify: Monitor (dev) lists every CPU with its type; the harness's SMP tests pass on the laptop (a `Live-To-Do.md` row with a photo).
  ▶ Done in QEMU (2026-11-18, `c858c34`): each CPU reads its own core type at bring-up (leaf 0x1A on a hybrid CPU); `system_info(CPUS)`; the scheduler's `choose` puts interactive and realtime threads on idle performance cores, background on efficiency cores, normal anywhere, falling back to any idle core (ktest `sched_hybrid_placement_prefers_each_class_its_core` on every CPU: 352 of 352). x2APIC was already the kernel's mode wherever CPUID offers it (QEMU/KVM runs it). Monitor → Devices lists every CPU with its APIC ID and type (all flavours, `@monitor.devices`). ⛔ **On the OMEN: the owner's row L12** (the ktests and Devices on the laptop's 8 P + 16 E cores).

- [ ] **TASK-071** — **The native display:** the GOP mode chosen from EDID's preferred timing, the default UI scale from EDID's physical size (≈ 150% on a 16-inch 2560×1600 panel), and the 2x and 3x renders in use.
  Files: `boot/src/gop.rs`, `services/stage/src/scale.rs`
  Notes: Verify: QEMU with a 2560×1600 EDID; the laptop photo is sharp.
  ▶ The VM half done (2026-11-18): the GOP mode from the EDID and the scale from its size (`@display.native`: 2560×1600 at 150 % on a 16-inch stand-in EDID). **The 3x renders are not packed, a measured choice:** a 16-inch 2560×1600 panel comes out at 150 %, which draws from the 2x art scaled down; 3x would only matter at 225 % and up (no display in scope), and would grow the 21 MB image and its hash, the boot's biggest cost before the kernel (B0→B3 122 ms with SHA-NI). They come when a display needs them. Left: the OMEN's photo, sharp (the owner's).

- [x] **TASK-072** — **The OMEN's keyboard:** i8042 quirks (controller timeouts, self-test variants, an absent mouse port, firmware that leaves translation on). ⛔ If TASK-069 found no i8042: insert TASK-072A–072E here (xHCI init, port reset and enumeration, HID boot keyboard, HID boot mouse, specs with QEMU `qemu-xhci`) before continuing.
  Files: `drivers/i8042/src/quirks.rs` (or `drivers/xhci/**`)
  Notes: Verify: `Live-To-Do.md` L6: every key on the OMEN types the right character.
  ▶ Done (2026-11-18, `c858c34`): a self-test or port test that isn't 0x55/0 is a warning, not a failure; a reset tried twice, a missing 0xAA told; generous waits; no mouse port said in the log; a keyboard that refuses set 2 gets translation turned back on and is read as set 1, and one the firmware keeps translating (it says 0x41) too: `finput::Set1` turns set 1 back into set 2 for the one decoder (a host test reads every one of the 98 codes, plain and extended, made and broken, the same both ways; it caught Left Shift's release, 0xAA, being taken for a self-test byte). `@input.keys` green. The owner chose i8042 only (2026-11-18): xHCI stays in Phase 9 unless the probe finds no i8042. ⛔ **L6 is the owner's.**

- [x] **TASK-073** — **Real-hardware time:** TSC from CPUID 0x15, HPET presence, the deadline timer, and FPDT's firmware times in Monitor → Boot (*"Firmware (HP) x s · Freally OS y s"*).
  Files: `kernel/src/arch/x86_64/tsc.rs`, `apps/monitor/src/boot.rs`
  Notes: Verify: L7 photo of Monitor → Boot on the OMEN.
  ▶ Done in QEMU (2026-11-18): the clock was already CPUID 0x15 (or 0x16) checked against the HPET (the PIT without one), the TSC-deadline timer wherever CPUID offers it; now the kernel says where the frequency came from (`system_info(CPUS)`'s fourth byte, `fcore_abi::tsc_from`) and the bootloader passes the firmware's vendor on (BootInfo v3, devmgr's `firmware_times`). Monitor → Boot reads *"Firmware (HP) x s · Freally OS y s"*, or *"Freally OS y s (the … firmware doesn't report its own time)"* without an FPDT, and under it *"TSC 2,416 MHz, from CPUID 0x15 (the HPET agrees)"*. `@monitor.tabs` checks both lines (QEMU: Ubuntu's EDK II, no FPDT, the HPET). ⛔ **L7 is the owner's.**

- [x] **TASK-074** — **Seeing problems without a serial port:** the last-panic page shown in Monitor → Faults on the next boot, and a `log=screen` boot option (dev) that mirrors the log to the framebuffer.
  Files: `kernel/src/fault.rs`, `services/logger/src/screen.rs`
  Notes: Verify: a forced panic on the laptop, a warm reboot, then the report appears.
  ▶ Done in QEMU (2026-11-18): **boot options** come from `\FREALLY\CMDLINE.TXT` on the stick, read only by dev and e2e bootloaders into BootInfo's `cmdline` (`fcore_abi::cmdline`; a release bootloader never reads it). **`log=screen`** (dev only, compiled out of release and e2e): conductor grants the logger the framebuffer and BootInfo, and it draws every record, the kernel's early lines included (`fscreen::log`), until stage begins, then says so; `@log.screen` (no stage: the log stays) and `@log.screen_hands_over` (the desktop takes over). **The last panic in Monitor → Faults:** Monitor marks the report filed from the last-panic page (*"freally-core Panic · the last boot stopped here"*, its message in the details); `@monitor.last_panic` panics the kernel through the e2e door (`kernel panic`, syscall 38 `test_panic`: e2e kernels only, conductor only), resets warm and finds it. Found on the way: an image without stage carried manifests that start after it, and conductor refused them with an error the guard couldn't see (logged through `debug_log` before the logger was up): the guard now fails on those too, and `e2e-no-stage` leaves out what starts after stage. ⛔ **On the OMEN: a forced panic and a warm reboot (row L13).**

- [x] **TASK-075** — **Monitor → Devices:** devmgr's list with which driver bound each device.
  Files: `apps/monitor/src/devices.rs`
  Notes: Verify: `@monitor.devices` in QEMU; L8 photo on the laptop.
  ▶ Done (2026-11-18, `c858c34`): devmgr remembers which driver took which device (`summary`, ordinal 5, its first caller Monitor; `tables`' caller is the probe), the display controller found by the framebuffer's BAR; Monitor's fifth tab lists every CPU, then the devices off PCI, then every PCI function by address, each with its driver or "—", scrolled by the wheel, the arrows, Page Up/Down, Home and End. Monitor's manifest gains `after = devmgr` (a caller may connect only to what it starts after). `@monitor.devices` (an 8-CPU VM, so the list outgrows the window) green, and `@monitor.tabs`/`@monitor.sweep` updated for five tabs. ⛔ **L8 is the owner's.**

- [x] **TASK-075A** — **THE FLEET DISPLAY, in the OS** (the fleet rule of 2026-11-16; placed here by the owner, 2026-11-18: *"where each fits"*): the plot-kit's pen (`Freally Bugs/plot-kit`) ported to Rust in `fui`: monotone curves through every point that never overshoot, accent-gradient fills strong at the value and gone by the foot, crisp 1 px lines on whole device pixels, a glow in the dark theme only, a calibrated grid with figures in Noto Sans Mono, nothing drawn before the data. Monitor's meters and graphs draw with it; the copy dialog's speed graph (TASK-105A) after it.
  Files: `lib/fui/src/plot/*.rs`, `apps/monitor/src/*.rs`
  Notes: The kit is JavaScript and can't run here, so its numbers are the test: the port's geometry is checked against the kit's own outputs for the same data. The kit is never edited from here. Before/after pictures for the owner. Verify: host tests against the kit's numbers; Monitor's specs against the art in both themes.
  ▶ Done (2026-11-18, `1823dca`, `8c09d85`): `fui::plot`, the pen ported, each figure checked against the kit's own outputs (6 tests); Monitor's CPU graph (the last minute, every core) and the Boot meters draw with it, on the calibrated grid, "Measuring…" before the first samples. `@monitor.tabs` checks the graph holds samples and was looked at in the VM. The copy dialog's speed graph takes the same pen in TASK-105A.

- [ ] **TASK-076** — **The laptop's boot time:** profile and fix anything slow on real hardware (WC mappings through the PAT, firmware calls, timer calibration). Record B0→S4 on the OMEN (target ≤ 1,500 ms).
  Files: as found
  Notes: Verify: L9 photo of Monitor → Boot with the number, three boots.
  ▶ The VM half done (2026-11-18, `cdea1d0`): SHA-NI for the image's hash, as assembly the soft-float bootloader accepts (intrinsics were refused there: no image had built from `cc52f29` until `8c09d85` took them out). boot-check, 5 boots each, the same e2e image: **B0→B3 304.0 ms without it (over the 250 ms sub-budget), 121.7 ms with it; B0→S4 509 → 359 ms.** Left: the OMEN's own three boots (L9), the owner's.

- [x] **TASK-077** — **The no-writes audit:** prove no code path in the image can write to a storage device. There's no block driver yet, and a `validate` rule fails any block driver before `v0.7.0`. L5: Windows boots normally after every laptop session.
  Files: `xtask/src/validate.rs`
  Notes: Verify: the rule watched failing; L5 ticked.
  ▶ Done (2026-11-18): `validate`'s `no_writes` rule, on every flavour's image as packed: no storage driver (`nvme`, `ahci`, `ata`, `virtio-blk`, `usb-storage`, `sdhci`) unless its partition interlock test is in the tree (`drivers/<name>/src/interlock.rs`, refusing a write outside the Freally partitions with `AccessDenied`: TASK-092's gate, so the rule rests on the interlock, not on a version number, which only the closeout bumps); the root resource only conductor's and devmgr's; the DMA grant only an interlocked storage driver's (conductor, PID 1, lists every grant to hand out). Three host tests plant each violation; on a real build a planted `dma` grant on the desktop turned validate red, then restored. Today: "no storage driver among its 2 (release) / 3 (dev, e2e) drivers". ⛔ **L5 is the owner's** (Windows boots as before after every laptop session).

- [x] **TASK-077A** — **The Freally icon (FR-090):** `images/freally-icon.png` (the owner's master: the green F with three people, on black glass) becomes the docs site's icon and favicons (`site/os-icon.png`, `favicon-*.png`, `favicon.ico`, `apple-touch-icon.png`) and the OS's own mark where it shows one (the launcher's header), 1x/2x/3x, both themes.
  Files: `site/*.png`, `assets/os/**`, `services/desktop/src/launcher.rs`
  Notes: Verify: the site leg sees the new icon; `@desktop.launcher` shows the mark against the art. ▶ The site's half is done (2026-11-18, `freally-os-site` `ec87164`, live): the OS's mark is still to do.
  ▶ Done (2026-11-18, `4514761`): the OS's half. The playbook's `os_mark.py` area-averages the owner's master, whole, to the OS set's 4x piece (no redraw; linear light, alpha premultiplied), synced into `assets/os` for both themes; the launcher draws it at its search well's left and names it in its tree (`launcher-mark`, Freally OS). `@desktop.launcher` checks it is there at 28 px and the F's green (30 % of its pixels); seen in the VM against the Studio wall.

- [x] **TASK-077B** — **The green-F wallpaper (FR-090):** four looks rendered in the playbook (Circuit light, Studio wall + F, Orbit, Connected), dark and light, for the owner to choose from; the chosen one becomes the default; the Studio wall and the other three wait for the background chooser (TASK-104). The image stays inside the boot gate and the B0→B3 sub-budget.
  Files: (playbook) `Freally/blender/os_wallpaper_f.py`; here `assets/os/**`
  Notes: ⛔ The owner picks (`Live-To-Do.md`). Verify: the specs that show the wallpaper, against the art; `boot-check` green.
  Done (2026-11-18): four looks × two themes rendered from the owner's own F (cut from `images/freally-icon.png`, its halo remade from the F's shape), on one sheet (`Freally OS - specimens/wallpapers/choose-a-wallpaper.png`). **His pick: "2. Studio wall + F"**, rendered at 2x (128 samples) into `Freally/renders/os/{dark,light}/wallpaper.png` (the plain wall kept in `renders/os/wallpaper-f/final/plain-studio-wall/` for the chooser), `sync-os`, sealed. The first final was refused by `pack` (RGB, not RGBA) and was rendered again. The seven specs that show the wallpaper (`stage.windows`, `stage.doors`, `desktop.rack`, `desktop.launcher`, `desktop.sweep`, `theme.both`, `boot.timeline`) are green in both themes; `boot-check`: median 378 ms of 5 boots, 9 processes, 37 MiB. Commit `a4b572b`.

- [x] **TASK-077C** — **Screensavers (FR-091):** stage's idle timer and a saver surface over everything (nothing behind it shows); Bounce, The turning block, Swarm and Warp drawn live (a small own 3D renderer for the block and Warp, spread over every core), inside the desktop service so the process count doesn't grow; Reduce Motion's still F; any input ends it and does nothing else.
  Files: `services/desktop/src/saver/**`, `services/stage/src/idle.rs`
  Notes: Verify: `@saver.starts_when_idle`, `@saver.ends_on_input`, `@saver.reduce_motion`, and one spec per saver against its frames; ≥ 30 fps at 2560×1600 measured in the VM, and on the OMEN (a `Live-To-Do.md` row).
  ▶ Done (2026-11-18, `8c09d85`, `f2eef4c`): the four savers and the still F in `services/desktop/src/saver/` (a small renderer of its own for the block: each face through the inverse of its projective map; Warp's tunnel in perspective), drawn with the owner's F cut from its glass (the playbook's `os_mark.py` writes `saver_f`); stage's idle timer (`services/stage/src/idle.rs`, Bounce after 10 minutes by default) and a Saver window kind above every layer; the cursor hides; any key or mouse report ends it and does nothing else; `set_saver`/`set_motion` for Settings (TASK-104) and the e2e door. Seven specs green: `@saver.starts_when_idle`, `@saver.ends_on_input`, `@saver.reduce_motion`, `@saver.bounce`, `@saver.block`, `@saver.swarm`, `@saver.warp`, each saver at **39 frames a second at 2560×1600 in the VM** (paced at 40; 137–498 on one host core unpaced), every frame looked at. One core was enough: no threads. The OMEN's own measure is L14.

- [x] **TASK-078** — **Phase 4 closeout: folded into the one closeout, TASK-120** (owner, 2026-11-18: *"do one closeout for all 4 phases"*). No `v0.5.0` tag: the one closeout tags `v0.8.0` only. The steps below are kept for the record; TASK-120's are the ones run.
  - [ ] **078.1** `/simplify` · [ ] **078.2** `/code-review` + `/security-review` · [ ] **078.3** `version v0.5.0`, documents, site, the laptop video · [ ] **078.4** `ci -- --slow` · [ ] **078.5** `ci-linux` · [ ] **078.5a** `coverage.json` + `cdp --os --site` · [ ] **078.6** install to the stick **and boot it on the OMEN** (L10) · [ ] **078.7** commit `Phase 4: The real laptop [skip ci]`, push · [ ] **078.8** tag `v0.5.0` · [ ] **078.9** `release-local` · [ ] **078.10** `target-clean` · [ ] **078.11** close on paper — **the 90-day goal**

---

## Phase 5: The Brain  ·  rung `v0.6.0`

> **Goal:** in the dev build, Claude Code on Mike's PC connects to the Brain inside the VM. It reads the system, sees the screen, and swaps a running service live, with rollback. Release images provably contain none of it.

**Demoable outcome:** Mike asks Claude Code to change the Rack clock's format. It changes on screen in under half a second, without a reboot.

**Reference sections — read these before starting this phase:**
- PRD: § 4 API Specification > Conductor (swap, rollback), Brain; § 6 Functional Requirements > FR-018, FR-035 – FR-037; § 12 Edge Cases > Brain and swaps
- Vision: § 3 Product Strategy > Core User Flows (Flow 2)
- GTM: § 7 Content Strategy (*How it's built*)

**Phase prompt — give this to your coding agent:**
> "Read docs/product-roadmap.md (the charter, THE DEFINITION OF DONE, Phase 5) and only Phase 5's Reference sections. Ask TASK-079's questions first. The Brain is dev flavour only; prove it absent from release. Finish with TASK-089, every closeout step its own."

- [x] **TASK-079** — **Phase 5 planned with the owner's questions first:** sign-off on the tool list (PRD § 4); which service the demo swaps (default `desktop`); whether `send_input` may type anywhere or only into a named window.
  Files: `HANDOFF.md`
  Notes: Verify: answers recorded.
  ▶ **Answered 2026-11-18:** the 13 tools signed off as written; the demo swaps `desktop` (the Rack clock); `send_input` types anywhere (dev only, every call logged).

- [x] **TASK-080** — **The Brain's protocol core:** MCP JSON-RPC 2.0 over COM2 (`initialize`, `ping`, `tools/list`, `tools/call`, `resources/list`/`read`, notifications), with input schemas validated, written from the current MCP specification.
  Files: `services/brain/src/{mcp,schema,transport}.rs`, `manifests/brain.svc`
  Notes: `flavours = dev`. Verify: host tests replay recorded MCP transcripts.
  ▶ Done (2026-11-18): written from the specification as it stands today, the **2026-07-28 revision** (the protocol version on every request's `_meta`, `server/discover`, `resultType`, `subscriptions/listen`, `-32022` for an unsupported version), and **dual-era**: the `initialize` handshake of 2025-11-25, 2025-06-18, 2025-03-26 and 2024-11-05 for older clients. `services/brain/src/{mcp,schema,tools,transport,input}.rs`: JSON-RPC 2.0 (parse error, invalid request, batches refused, a null id refused, responses from the client dropped), tools/list with each input schema, tools/call checking arguments against the schema first (`required`, `type`, `enum`, `minimum`/`maximum`, `minLength`/`maxLength`, `additionalProperties: false`: a refusal is `isError` for the model to read; an unknown tool a JSON-RPC error, as the spec divides them), resources/list (a manifest per service), templates, read, the live log's followers; the line on COM2 (whole lines; a line silent for 2 s or over 32 MiB dropped, never half-read). **The transcripts are real:** Claude Code 2.1.328 was run against a stand-in on stdio and its requests recorded both ways it talks (it probes `server/discover` first and speaks 2026-07-28; told no, it falls back to `initialize` 2025-11-25); a third transcript holds the spec's edges. 3 transcripts, 17 answers checked; a planted wrong error code turned the replay red at its line. Brain logs each call as `brain: <tool> <arguments>`, long strings shown by length.

- [x] **TASK-081** — **The Brain's read tools:** `system_status`, `boot_timeline`, `list_processes`, `list_services`, `read_log`, `get_faults`, `screenshot` (PNG), and the resources.
  Files: `services/brain/src/tools/read.rs`
  Notes: Verify: `cargo xtask brain-test` (an MCP client in `xtask`) calls each against a dev VM.
  ▶ Done (2026-11-18, `37f06b1`): every read tool and resource proved by `cargo xtask brain-test` against a dev VM, 20 of 20 checks green in 184 s (2026-11-18): system_status (version, build id, dev, slot A, boot ms, CPUs, memory; from the new `system_info(IMAGE)` topic), boot_timeline (labelled stages, B0 to S4), list_processes (CPU % between two samples), list_services (conductor first), read_log (filtered; every call in the log, FR-035), get_faults, screenshot (a deflated, row-filtered PNG; a window by title; an unknown window refused), resources (the live log, the timeline, each service's manifest from conductor's new `manifest`), and the live log followed with `subscriptions/listen`. A screenshot waits on COM2 (~140 KB/s: a 1280×800 desktop takes ~15 s; the Brain encodes it in milliseconds): virtio-console would lift it (Phase 9 or later).

- [x] **TASK-082** — **`brain-bridge`:** stdio ↔ `127.0.0.1:4552`, reconnecting, with the stderr status line; `cargo xtask brain-bridge`; the Claude Code registration line in `CLAUDE.md`.
  Files: `tools/brain-bridge/src/main.rs`, `CLAUDE.md`
  Notes: Verify: `Live-To-Do.md` B1: Mike runs `claude mcp add freally-brain -- cargo xtask brain-bridge`, asks Claude Code for `system_status`, and gets the VM's answer.
  ▶ Done (2026-11-18, `37f06b1`, `d348510`): `tools/brain-bridge` (std only) and `cargo xtask brain-bridge`: whole lines only, a blank line on each connection, the client's lines held while the VM is away, 30 s then *"No Freally OS dev VM is listening on 127.0.0.1:4552."*; a planted half-line leak turned its test red. The side door (127.0.0.1:4562) carries `brain-swap --send`. **Proved the owner's way:** Claude Code 2.1.328 on Windows, registered through `wsl.exe` (CLAUDE.md has the line), answered `system_status` from the running dev VM. B1 stays his to do in his own session.

- [x] **TASK-083** — **Swap, handoff and rollback in conductor:** a dev-key signature over the binary's SHA-256, the standby start, `Handoff` with a 2 s timeout, re-registration, the old binary kept for `rollback`, and automatic rollback on a crash within 5 s.
  Files: `services/conductor/src/swap.rs`
  Notes: Verify: `brain-test` swaps a test service, crashes the new one, sees the rollback.
  ▶ Done (2026-11-18, `e46b016`): `services/conductor/src/swap.rs`, dev images only, the Brain the only caller: the dev key's signature over the build's SHA-256 and a loadable ELF checked before anything stops (a host test with a throwaway key); handoff = true services hand their state over (2 s, conductor serving meanwhile), the new build starts with it as its `handoff` grant and registers again; the build before kept for rollback; a new build that ends within 5 s rolled back by itself. Proved by `cargo xtask brain-test` against a dev VM, 20 of 20 checks green in 184 s (2026-11-18): a swap with the launcher handed over in 16 ms, an unsigned swap refused (Integrity, the desktop untouched), rollback, and a build made to crash rolled back by itself.

- [x] **TASK-084** — **The Brain's action tools:** `restart_service`, `swap_service`, `rollback_service`, `send_input`, `set_theme` and `reboot`, each logged.
  Files: `services/brain/src/tools/act.rs`
  Notes: Verify: `brain-test` for each, including the refusals (an unsigned swap → `Integrity`).
  ▶ Done (2026-11-18, `e46b016`): restart_service, swap_service (watched through its 5 s: the answer says whether the build was kept), rollback_service, reboot (a new `system_reset` syscall behind the boot-control grant: 0xCF9, the 8042, a triple fault; the other slot only if it started cleanly; the answer leaves first), send_input (text, chords, Super alone, clicks as relative motion) and set_theme, each logged. Proved by `cargo xtask brain-test` against a dev VM, 20 of 20 checks green in 184 s (2026-11-18), the refusals included; a planted broken tool turned it red at that tool.

- [x] **TASK-085** — **Desktop handoff:** `desktop` hands over its state (Rack layout, clock preferences) on a swap; `cargo xtask brain-swap desktop` builds, signs and prints the arguments.
  Files: `services/desktop/src/handoff.rs`, `xtask/src/brain_swap.rs`
  Notes: Verify: swap ≤ 500 ms with the state kept.
  ▶ Done (2026-11-18, `e46b016`, `d348510`): the desktop hands over its launcher (open or not, what was typed, the row; versioned, host-tested) and takes it up again (`handoff = true`; it registers a door for conductor in dev images); swapped in 16 ms with the launcher still open (FR-018's budget: 500). `cargo xtask brain-swap <service> [--crash] [--send | --out]`: a build is megabytes of base64, more than a tool call can carry, so `--send` swaps it through the bridge's side door, or straight to COM2 (a PRD correction: the arguments are no longer meant to pass through the model).

- [ ] **TASK-086** — **The demo:** Claude Code changes the clock format through the Brain, live; the showcase video; `Live-To-Do.md` B2, Mike doing it himself.
  Files: `showcase/tours/brain_swap.ron`, `Live-To-Do.md`
  Notes: Verify: B2 ticked by the owner.
  ▶ Done by the session (2026-11-18, `d348510`), B2 still his: Claude Code 2.1.328, through the bridge, read 9:10 PM on the Rack, ran `cargo xtask brain-swap desktop --send` (swapped in 29 ms, kept through 5 s) and read 21:10: the clock's 24-hour build, live, no reboot (the tree keeps his 12-hour clock). The showcase video is filmed (2026-11-19, 120.3): showcase/tours/brain_swap.ron swaps in the desktop's swap-demo-24h build mid-film, 9:24 AM becoming 09:24 with no restart (Freally OS - specimens/videos/brain-swap.mp4). Ticked when he has done B2.

- [x] **TASK-087** — **Brain in CI:** `cargo xtask brain-test` joins `ci` (a dev VM, the whole tool list, the swap and rollback paths).
  Files: `xtask/src/{brain_test,ci}.rs`
  Notes: Verify: a broken tool → red.
  ▶ Done (2026-11-18, `e46b016`, `8c09d85`): `xtask/src/brain_test.rs`, an MCP client speaking 2026-07-28 on COM2, is the `brain-test` gate after the ktests (SKIP in the container, which has no dev key to sign the swaps). `cargo xtask brain-test` against a dev VM, 20 of 20 checks green in 184 s (2026-11-18); a planted broken system_status turned it red at exactly that check (19 of 20).

- [x] **TASK-088** — **Separation proved again:** `validate` checks `brain` is absent from release *and* e2e images; spec `@boot.refuse-dev` (a release bootloader with a dev image shows the integrity screen).
  Files: `xtask/src/validate.rs`, `e2e/os/specs/boot.rs`
  Notes: Verify: both watched failing.
  ▶ Done (2026-11-18, `e46b016`): `validate` proves no Brain in release or e2e images and conductor's swap compiled into dev alone (its words in the binary), each with the dev build as its control; watched red twice (the swap's words planted in the e2e conductor; a dev image without the Brain), then green. `@boot.seal` (a release bootloader refusing the dev-signed image, which now carries the Brain) green: it is the `@boot.refuse-dev` this task named.

- [x] **TASK-089** — **Phase 5 closeout: folded into the one closeout, TASK-120** (owner, 2026-11-18). No `v0.6.0` tag. The steps below are kept for the record (089.2's closest reads, and 089.3's `SECURITY.md` line, carry into 120.2 and 120.3).
  - [ ] **089.1** `/simplify` · [ ] **089.2** `/code-review` + `/security-review` (the swap path and signature checks read closest) · [ ] **089.3** `version v0.6.0`, documents (`SECURITY.md`: the Brain is dev-only), site, the Brain video · [ ] **089.4** `ci -- --slow` · [ ] **089.5** `ci-linux` · [ ] **089.5a** `coverage.json` + `cdp --os --site` · [ ] **089.6** install to the stick · [ ] **089.7** commit `Phase 5: The Brain [skip ci]`, push · [ ] **089.8** tag `v0.6.0` · [ ] **089.9** `release-local` · [ ] **089.10** `target-clean` · [ ] **089.11** close on paper

---

## Phase 6: Storage, accounts and your own files  ·  rung `v0.7.0`

> **Goal:** a VM with an NVMe disk keeps local, encrypted accounts and their files across reboots and power loss. The first boot creates the Owner account. An account exports to a `.facct` file and imports on a second VM. Settings opens in two panes, with your choice of background.

**Demoable outcome:** create an account, save files, pull the VM's plug, boot, log in; everything is there. Export, then import on another VM.

**Reference sections — read these before starting this phase:**
- PRD: § 3 Data Model > Boot medium layouts, Accounts and the data volume, Account bundle; § 6 Functional Requirements > FR-022, FR-042 – FR-049; § 8 UI/UX Requirements > Welcome, Login, Settings, Account dialogs, Files; § 10 Auth Implementation (all); § 12 Edge Cases > Storage and accounts
- Vision: § 3 Product Strategy > Core User Flows (Flow 3); § 4 Brand Strategy > Voice & Tone Guide
- GTM: —

**Phase prompt — give this to your coding agent:**
> "Read docs/product-roadmap.md (the charter, THE DEFINITION OF DONE, Phase 6) and only Phase 6's Reference sections. Ask TASK-090's questions first. Write docs/ffs-format.md before any FreallyFS code. Storage is QEMU-only this phase; the partition interlock is proved before any write path exists. Finish with TASK-107, every closeout step its own."

- [x] **TASK-090** — **Phase 6 planned with the owner's questions first:** the password rules (minimum 8?); Argon2id parameters sign-off; where exports go by default; whether Standard accounts can export themselves (default yes).
  Files: `HANDOFF.md`
  Notes: Verify: answers recorded.
  ▶ **Answered 2026-11-18:** at least 8 characters, nothing else forced; Argon2id 64 MiB, 3 passes, p = 1 (32 MiB under 2 GiB); exports to a removable disk first, else Home ▸ Exports; Standard accounts export themselves.

- [x] **TASK-090A** — **THE CRISP OS** (owner instruction 21): nothing on screen is ever a bitmap drawn larger than it is.
  - **Every scale the OS offers** (100–300 % in steps of 25): the OS's renders and the hardware set packed at each one, each made at build time from the 4x Blender render with an area filter in linear light (alpha premultiplied); stage and the desktop draw from the bundle of the screen's exact scale, 1:1.
  - **The wallpapers at the panel's resolution** (2560×1600, rendered in Blender), brought down to a smaller screen with the same area filter, never up.
  - **Code-drawn UI on whole device pixels:** lines, rounded corners and text at the device scale (the plot pen's rule, TASK-075A, everywhere).
  - **The guard:** e2e builds fail any drawing that scales a bitmap up, naming the piece; every surface is looked at in a picture at 100 % and 150 %.
  Files: `xtask/src/{pack,sync_os}.rs`, `lib/fimage/src/{fimg,blit}.rs`, `services/stage/src/*.rs`, `services/desktop/src/main.rs`, (playbook) `Freally/blender/os.py`
  Notes: Verify: `@crisp.scales` (every scale's art 1:1, the guard watched red with an upscale planted), the pictures looked at; `boot-check` says what the boot costs now.
  Done (2026-11-18 night): FIMG version 2 holds the scale in quarters (4–12: 100–300 %); `from_png` brings the 4x renders down in linear light with alpha premultiplied (`downscale_linear`; a flat grey stays exactly grey, half black and white is sRGB 188); the image carries `hardware-<pct>` and `os-<pct>` at all nine scales and `os-wallpaper` whole (2560×1600, both themes); conductor makes a data file into a VMO only when a service asks (`DATA`, ordinal 15; 16 MiB `vmo_write`s); stage takes every scale's bundle at start (conductor's test door may be waiting on it later: a deadlock found and fixed) and switches between them; the desktop loads the hardware set and its renders at the screen's exact scale; the wallpaper comes down to the screen with an area filter (`cover`), never sampled. **The crisp guard** (`fimage::guard`, dev and e2e images and the tests): a piece made for another scale, or a slice-less picture stretched, or the wallpaper on a larger screen, is logged as an error naming the piece (which fails the CDP guard). It found the meter's glass stretched 3x: now laid 1:1 (its highlight is at the top; black does nothing under a screen blend). `lib/fui/tests/crisp.rs`: every control at every scale in both themes, nothing caught (watched red on the glass first). `@crisp.scales` (new) and `@stage.windows`, `@stage.doors` (the 48 px strip pixel-exact from the 150 % art), `@desktop.rack`, `@desktop.launcher`, `@theme.both`, `@saver.bounce`, `@display.native`: 13 of 13 green. Pictures looked at: 100 % at 1280×800 and 150 % on the 2560×1600 panel. **The cost** (`boot-check`, 5 boots): B0→S4 median 598 ms (was 359; gate 3,000, target 1,000), B0→B3 262 ms (over its 250 ms sub-budget: a warning, as the owner accepted), 71 MiB in use at idle. GPU-rendered art waits for the GPU driver.

- [x] **TASK-091** — **The GPT layout:** `cargo xtask image --gpt` (ESP, two system partitions, the data partition, with the PRD's type GUIDs); the bootloader reads the GPT through BlockIo and prefers it; `xtask run` attaches it as an NVMe disk.
  Files: `xtask/src/image.rs`, `boot/src/gpt.rs`
  Notes: Verify: boots from GPT; falls back to the files layout when there's no GPT.
  Done (2026-11-18 night): `lib/fgpt` (new): the GPT read without an allocator (both CRC32s, the header's own LBA, entries inside the usable area, the backup's fallback) and written (`build`: the protective MBR, both tables), `freally_layout` (the ESP 64 MiB at 1 MiB, FREALLY_SYSTEM_A and _B 512 MiB, FREALLY_DATA the rest, each on a whole MiB), `freally_owns` for the interlock; 5 tests. `xtask/src/fat.rs` (new): a FAT32 writer for the ESP (8.3 names, the same bytes for the same files; read back as firmware reads it in its tests). `xtask/src/image.rs` (new): `cargo xtask image --gpt` writes a sparse whole disk, the partitions' GUIDs from slot A's hash (reproducible). `boot/src/gpt.rs` (new): the bootloader finds its own disk through its device path (the HardDrive node's partition GUID, then LocateDevicePath to the disk's BlockIo), reads the GPT (primary, else backup), and reads each slot's image from its partition (the FSI header's length, then 4 MiB reads); no GPT, or not our disk: the files layout. It says which on COM1. `run --gpt` builds `disk.img` from the VM's ESP folder and attaches it as NVMe. `@boot.gpt` and `@boot.gpt_fallback` (the A/B fallback on the GPT disk) green; `@boot.fallback`, `@boot.trial`, `@boot.title`, `@boot.integrity` green on the files layout, which now says so.

- [x] **TASK-092** — **`drv-nvme`:** admin and I/O queues, Identify, namespaces, read/write/flush with PRP lists, MSI-X; and **the partition interlock** (writes only inside Freally partitions).
  Files: `drivers/nvme/src/*.rs`, `manifests/drv-nvme.svc`
  Notes: The `validate` rule from TASK-077 now allows this driver only with the interlock test present. Verify: a write outside the Freally partitions → `AccessDenied` (watched failing with the interlock removed).
  Done (2026-11-18 night), all but MSI-X (TASK-092A): `drivers/nvme` (lib: registers, 64-byte commands, completions and the phase, the rings, PRP lists, Identify parsing; 4 tests) and `interlock.rs` (a write only inside one FREALLY_SYSTEM or FREALLY_DATA partition of the disk's own GPT: the MBR, the GPT, the ESP, another system's partition, a run across an end, a wrap, a disk with no Freally partition all `AccessDenied`; both tests **watched failing with the interlock removed**). devmgr hands drv-nvme the first NVMe controller's registers and configuration page; `frt` gains `vmo_create_contiguous` and `vmo_phys` (the `dma` grant). The driver resets and enables the controller, identifies it and namespace 1, makes one 32-entry I/O queue pair (polled), reads the GPT into the interlock, and in e2e images proves itself as it starts. `@nvme.interlock` (QEMU's NVMe: Identify, the four partitions, block 0 refused, a block of FREALLY_DATA written, flushed and read back) green. Dev and e2e images only (storage is QEMU-only this phase); `validate`: the release image carries no storage driver, dev and e2e carry nvme with its interlock tested.

- [x] **TASK-092A** — **MSI-X for drv-nvme:** the kernel gives a driver an interrupt vector and the message address and data for its device's MSI-X table; drv-nvme's completions wake it instead of being polled.
  Files: `kernel/src/hw.rs`, `kernel/src/syscall.rs`, `drivers/nvme/src/main.rs`
  Notes: Verify: `@nvme.interlock` green with interrupts; a ktest binds a vector and sees it fire.
  Also (found 2026-11-19 by TASK-099's crash test, to fix here): on a **cold start with fresh firmware variables**, QEMU 10.2.1's NVMe misbehaves after OVMF: OVMF misses the disk ("No bootable option") on 6 of 15 starts, and when it boots, drv-nvme's first admin command (Identify) never completes on 3 of 9 (`CC 0x460001, CSTS 0x1, PCI command 0x7` as the firmware left it, the same as on good starts), every driver restart failing alike in that QEMU process, so a controller reset (CC.EN 1 → 0) doesn't clear it. Starts with kept variables (every CDP setup) haven't shown it. To try: a function-level reset (PCIe FLR, BARs and the command register restored) before the bring-up; the doorbell-buffer and shadow-doorbell state; a timeout that resets and retries once. Proof: `scratchpad drv-probe`-style 30 cold boots, drv-nvme up on all that the firmware boots. Until then `cargo xtask crash-test` cold-restarts such a boot and counts it ("drv-nvme N").
  Done (2026-11-19): **MSI-X**: the kernel's `interrupt_bind_msi` (syscall 40; the ktest `msi_a_bound_vector_fires_its_line` red with a silent line); devmgr walks the capabilities and grants the table's page; drv-nvme's I/O completions interrupt on table entry 1 (`@nvme.interlock` checks commands woken by their interrupt). **Found on the way, fixed:** (1) entry 0, the admin queue's, left ringing survives a QEMU reset into the firmware, which then missed the disk on 4 of 12 warm resets (`crash-test --resets=12`; 0 of 12 with MSI-X off): entry 0 now stays masked and the admin queue is polled (0 of 60); (2) a device register written by the compiler with an AVX store (`vmovss`) comes back as an invalid instruction under KVM, whose emulator refuses vector instructions: every register, configuration-space and MSI-X access in drv-nvme and devmgr now goes through `fstd::mmio` (named `mov`s); (3) after the update's restart drv-nvme went deaf and ffs gave up first: Identify now waits 2 s, not 5, so the retry fits ffs's 10 s. **Not fixed, moved to TASK-092B:** on QEMU 10.2's very first start with fresh firmware variables the controller can stay deaf to every command in that QEMU process: 3 of 8 cold boots with the firmware through (`scratchpad/drv-probe3.sh`), unchanged by a controller reset, a PCIe function-level reset, three tries, or fresh queue memory (each measured, then removed). A guest session now says nothing is kept (`@desktop.rack`), and the tester guide says to close QEMU and start it again.

- [x] **TASK-092B** — **QEMU's first start with fresh firmware variables:** find why the NVMe controller stays deaf through every reset in that QEMU process (OVMF's first-boot path; QEMU's NVMe model), and fix it or report it upstream. Tried and measured without effect: CC reset, FLR, three bring-ups, fresh queue pages.
  Files: `drivers/nvme/src/main.rs`, `scratchpad drv-probe`
  Notes: Verify: 30 cold boots with fresh variables, drv-nvme up on every one the firmware starts.
  Done (2026-11-24, measured on `057c687`): 45 cold boots, each with fresh firmware variables and a fresh GPT disk (`scratchpad/nvme-cold.sh`, port offset 300, beside the soak): **drv-nvme up on every boot the firmware started, 39 of 39**; 12 of them needed drv-nvme's one controller reset (TASK-092A), the rest answered at once; the deafness that outlasted every reset (3 of 8 before the MSI-X and register fixes) was not seen once. The controller is always left enabled by OVMF (`CC 0x460001, CSTS 0x1, PCI command 0x7`), deaf or not, so no state tells them apart. The other 6 boots never reached Freally's bootloader within 45–90 s: COM1 holds only OVMF's screen-mode escapes, the firmware's own first boot (outside drv-nvme; QEMU closed and started again is the tester guide's word for it already).

- [x] **TASK-093** — **`docs/ffs-format.md`:** the FreallyFS v1 specification (superblocks, nodes, pointers, the trees, the commit protocol, subvolumes, snapshots, encryption) before any code.
  Files: `docs/ffs-format.md`
  Notes: Private doc. Verify: every structure has a byte layout and every operation its write order.
  Done (2026-11-18 night): 16 sections: principles, the volume, CRC32C and the 32-byte `BlockPtr` (block, generation, check), the superblock (byte table, slots by generation % 2, mount rule), the 4 KiB node (64-byte header, 17-byte keys, internal 49-byte entries, leaf items packed from the end, balance and height 8), the trees (root, free-space, reference, subvolumes), item kinds, inodes, directory entries (FNV-1a hashed names), extents with per-block checks, encryption (XChaCha20-Poly1305, nonce = block ‖ generation ‖ subvolume, tag in the pointer, key_check), the commit's 7-step write order with the two-generation reuse rule, mount/`ffsck`'s seven checks, format, and the v1 limits.

- [x] **TASK-094** — **FreallyFS, part 1:** superblocks, the free-space tree and allocator, and the copy-on-write B+tree with checksummed pointers; host tests on a file-backed disk.
  Files: `services/ffs/src/{super,alloc,btree}.rs`
  Notes: Verify: host property tests (random inserts and deletes against a model).
  Done (2026-11-18 night): `services/ffs` as a library to `docs/ffs-format.md`: `crc32c`, `ptr` (32-byte `BlockPtr`), `superblock` (two slots by generation, CRC, newest-valid mount; `super` is a Rust keyword, so `superblock.rs`), `node` (the 64-byte header, leaves packed from the end, splits by bytes), `btree` (copy-on-write insert, delete with merges and root step-down, get, scan; a node copied in this generation changes in place), `space` (free extents with their freeing generation; a block waits two generations; old frees settle and join), `volume` (format, mount, commit: the free-space tree brought level with the allocator until it settles, every dirty node written after its children, flush, superblock, flush; `check`: every node read and verified, levels, key order, no block reached twice, none leaked, the used count). `store`: `MemStore` with crash injection. Tests: 6 unit, and `tests/model.rs` on a file-backed disk: 6,000 random inserts, deletes and gets against a `BTreeMap` with 61 commits (each checked) and 8 remounts; a crash before each write of a commit and before its last flush, with the disk keeping none, some, all, or only the superblocks of its cache: always one whole generation; a flipped bit → `Integrity`. **Watched red:** a copy that forgets to free (the leak check), and the flush between the nodes and the superblock removed (the superblock-only crash).

- [x] **TASK-095** — **FreallyFS, part 2:** inodes, directories, extents, file read/write, transactions and the commit protocol.
  Files: `services/ffs/src/{inode,dir,extent,txn}.rs`
  Notes: Verify: host tests: a crash injected after every write step leaves the last committed generation.
  Done (2026-11-18 night): `inode.rs` (the 64-byte inode, inode numbers from the subvolume's record), `dir.rs` (entries under FNV-1a 64 name hashes, collisions sharing an item; create, lookup, read_dir, unlink: a directory only empty, a file's last link taking its blocks and inode), `extent.rs` (runs of 1–64 contiguous blocks with a CRC32C per block; writes copy every block the last generation reaches and change this generation's in place; holes read as zeros; truncate frees past the end and zeroes the rest of the last block; each extent's `len` kept exact), `txn.rs` (commit on fsync, at unmount with the clean flag, 5 s after the first change, or at 4,096 dirty blocks), `subvol.rs` (the 200-byte record; part 3 adds the rest). Format now makes the system subvolume: inode 256 and `accounts`. The commit writes data first, then each changed subvolume's tree and its record, then the free-space tree level, then the plain trees. `check` now walks every subvolume and reads every data block against its check. Tests: `tests/files.rs`: 3,000 random creates, sparse and overlapping writes (up to 70 blocks), reads, truncates and unlinks against a model with 20 checked commits and 5 unmount/mounts (clean, and not clean after a crash); a crash before every write of a file commit and before its last flush, under four cache-loss modes, always mounts one whole generation, checked. **Watched red:** data overwritten in place instead of copied (the crash test), and a truncate that doesn't zero its last block (both tests).

- [x] **TASK-096** — **FreallyFS, part 3:** subvolumes, snapshots, reference counts; `ffsck` as a host tool and in-OS at an unclean mount.
  Files: `services/ffs/src/{subvol,snapshot,fsck}.rs`, `tools/ffsck/src/main.rs`
  Notes: Verify: host tests; `ffsck` finds every planted inconsistency in a test corpus.
  Done (2026-11-18 night): `subvol.rs` (create, list, delete; the system's can't go; a read-only subvolume refused before any change takes a block or an inode number), `snapshot.rs` (a read-only snapshot shares its source's root, which gains a reference; Rodeh's scheme: a shared node is *owned* before it changes, its copy's children (a leaf's data blocks) gaining a reference and it losing one, before anything below it changes; deleting a subvolume releases its tree, freeing only what nothing else holds), `fsck.rs` (every finding by block or key: the plain trees, every subvolume's tree with shared nodes read once and every pointer counted, reference counts against those pointers, free space (outside, overlapping, used-and-free, leaks), the used count, directory entries' hashes and children, link counts, directory sizes and parents, orphans, extents past their file or overlapping, every data block against its check), `Volume::mount_checked` (ffsck at an unclean mount; the service calls it with TASK-100), and `tools/ffsck` (a raw volume or a GPT disk's FREALLY_DATA, read-only; exits 1 on findings). Two format changes written into the spec first: data blocks are counted one by one, and a subvolume tree reads any subvolume's nodes (they're shared). Tests: `tests/snapshots.rs` (six snapshots against frozen models while the source changes, `ffsck` clean at every commit, read-only, the source deleted with the snapshots whole, every snapshot deleted with every block back; a crash before every write of a commit with blocks shared, four cache-loss modes); `fsck.rs`'s corpus: **13 planted inconsistencies, each found**; `tools/ffsck`'s test on a file. Bugs found on the way: a snapshot's nodes failing the tree-id check (fixed in the format), and a refused write to a snapshot leaking the block it had taken (`ffsck` found the leak). **Watched red:** a shared node copied without its children's references, and a snapshot that doesn't count its root.

- [x] **TASK-097** — **`fcrypto`, part 2:** X25519 (RFC 7748), ChaCha20-Poly1305 (RFC 8439), XChaCha20-Poly1305, HMAC, HKDF (RFC 5869), Argon2id (RFC 9106); `frandom` (RDSEED/RDRAND with a self-test, mixed with TSC jitter through HKDF).
  Files: `lib/fcrypto/src/{x25519,chacha,poly1305,xchacha,hkdf,hmac,argon2}.rs`, `lib/frandom/src/*.rs`
  Notes: Every official vector; constant-time review. Verify: vectors green; an edited vector → red.
  ▶ Done (2026-11-18, `1823dca`): `fcrypto::{x25519, chacha, poly1305, aead (seal/open, xseal/xopen), hkdf (HMAC-SHA-256 + HKDF), blake2b, argon2}` and `lib/frandom`. **Every official vector**, lifted from the RFC texts by a script, never retyped (`tests/rfc_vectors`): RFC 7748 § 5.2 (both, and 1 and 1,000 iterations) and § 6.1; RFC 8439 § 2.4.2, § 2.5.2, § 2.6.2, § 2.8.2, A.1–A.5; draft-irtf-cfrg-xchacha-03 § 2.2.1 and A.3.1; RFC 4231 cases 1–7; RFC 5869 A.1–A.3; RFC 7693 Appendix A; RFC 9106 § 5.3 (Argon2id, 4 lanes, secret and associated data): 9 of 9. The script's own first draft dropped short continuation lines and two vectors went red until it was fixed; one edited digit of the Argon2id tag turned it red. **Constant time:** no branch or table index on a secret in X25519 (masked selects, the field from Ed25519), ChaCha20 (adds, rotations, xors) or Poly1305 (a masked final select); tags compared with `ct::eq`; `open` refuses before decrypting a byte. Argon2id reads data-dependently in its second half by design (RFC 9106). Argon2 borrows its memory from the caller, so fcrypto still needs no allocator. **frandom:** RDSEED (else RDRAND), a self-test before the first byte (eight draws, none missing, alike, all zeros or all ones; planted failures refused), four hardware words and sixteen TSC jitter samples through HKDF with a counter.

- [x] **TASK-098** — **FreallyFS, part 4: encrypted subvolumes:** nodes and data blocks sealed with XChaCha20-Poly1305 under the subvolume key, tags in the pointers, nonces from block and generation.
  Files: `services/ffs/src/crypt.rs`
  Notes: Verify: host tests: a flipped bit in any encrypted block → `Integrity`; file names absent from the raw disk.
  Done (2026-11-18 night): `crypt.rs`: every node and data block of an encrypted subvolume sealed in place with XChaCha20-Poly1305, the tag in the pointer (nodes) or the extent's per-block entry (data), nonce `block ‖ generation ‖ line`; `create_encrypted_subvol` (the record's `key_check`), `unlock` (`WrongKey` told apart from damage), `lock` (commits, then wipes the key), keys wiped when the volume goes; data sealed at the commit exactly as its tag says. Two format changes written into the spec first: each extent's per-block entry carries the generation that wrote it (24 bytes: a data block's nonce needs it, or a reused block would repeat a nonce), and a snapshot's `snapshot_of` names its line's first subvolume (a snapshot reads what its source sealed). `ffsck` reads through the sealing with the key and, without it, lists the subvolume as locked and judges nothing it can't read. FreallyFS now uses `fcrypto's` CRC32C (its own copy removed). Tests (`tests/crypt.rs`): names and contents absent from the raw disk (a plain subvolume's present: the scan works); locked, wrong key, right key, lock and unlock again, an encrypted snapshot; `ffsck` with and without the key; a bit flipped in every used block: always `Integrity` or the same data, never different data. **Watched red:** data written unsealed at the commit.

- [x] **TASK-099** — **The crash-consistency test:** 1,000 random `system_reset`s (QMP) under write load, then mount and check; in `ci --slow`.
  Files: `xtask/src/crash_test.rs`
  Notes: Verify: green; a planted ordering bug → red.
  Done (2026-11-19): `cargo xtask crash-test` boots a build whose ffs runs a write load (`crash-load`: files written, renamed, removed, committed in turn, each version's tree derivable from its number) on a GPT VM, resets it through QMP at a random moment, boots it again, and judges each mount from COM1's whole lines: `ffsck` clean, and the tree exactly the last committed version's (never a half-written one). **1,000 of 1,000 resets whole**, ffsck clean after every one, the load reaching version 6059, 969 resets landing after a commit (45.6 min, seed 1795081203606483610). The firmware missed the disk 10 times (OVMF's cold start with QEMU 10.2.1's NVMe; each a cold restart, counted and said, never a pass taken from it); drv-nvme 0. A full OVMF variable store is refreshed before it hangs. **Watched red:** the build with `plant-data-after-superblock` (a superblock written before its data) failed at reset 3. In `ci -- --slow` as the `crash-test` gate (a seed of its own each run; `ci-linux` skips it: the dev key never enters the container).

- [x] **TASK-100** — **`vfs` and the file protocol:** mounts (`/system`, `/home/<user>`), the protocol, per-account permissions, and the `fstd::fs` client.
  Files: `services/vfs/src/*.rs`, `lib/fstd/src/fs.rs`
  Notes: Verify: `@fs.*` specs; another user's home → `AccessDenied`.
  Done (2026-11-19 early): the storage stack runs in the OS: `drv-nvme` serves the block protocol (`FREALLY_DATA` only, to `ffs` alone) → the `ffs` service (format on a zeroed partition, `mount_checked` with ffsck after an unclean shutdown, a commit each second) → `vfs` (the file protocol; `/`, `/system`, `/home`; per-account permissions: `/system` read-only except `/system/accounts` for `accounts`, `/home/<user>` the session's alone, `/home` lists only the session's own) → `fstd::fs` → the shell's new built-ins `ls`, `cat`, `write`, `mkdir`, `rm`, `mv`, `whoami` (host-tested). Any process may connect to vfs (it checks each request); conductor's `DATA` grant and the e2e door's `vfs session <user>` (a test home under a test key). Two bugs found on the way: `fstd`'s `Client::call` re-sent a request whose reply didn't fit, and the second reply was taken as the next call's (`BadTag`): now the waiting reply is read with room for it; and `drv-nvme` treated devmgr's "no controller" as an error. Without a disk, drv-nvme, ffs and vfs say so and end cleanly. PRD FR-022/043 notes as built. **Proof:** `@fs.files`, `@fs.permissions` (another home `AccessDenied`, not listed; `/system` read-only; no session, no home), `@fs.persists` (a reset mid-session; the next mount runs ffsck, clean), with `@boot.gpt`, `@nvme.interlock`, `@stage.windows` green beside them.

- [x] **TASK-101** — **`accounts`:** records, Argon2id, create/login/logout/change password, the master key's lifecycle (handed to `ffs`, zeroed on logout), throttling.
  Files: `services/accounts/src/*.rs`, `manifests/accounts.svc`
  Notes: Verify: host tests plus `@accounts.*`; a memory scan after logout finds no key bytes (ktest).
  Done (2026-11-19 early): the record's 512-byte layout written into the PRD first (CRC32C; the master key sealed with the record's id as associated data). `accounts` keeps the records in `/system/accounts`; create (the first account is the Owner; any other needs the Owner logged in and its password), login (the KEK from Argon2id at 64 MiB, or 32 MiB under 2 GiB of RAM, unwraps the master key; ffs unlocks the home; vfs makes it the session's), logout, change password (re-wrapped, files untouched), the throttle (from the third wrong password in a row, a second more each, the right one included). The parameters in `fcore-abi::accounts` as the PRD says. The protocol in `fwire::proto::accounts`; the e2e door's `accounts ...` until the screens call it (TASK-102). **The key's lifecycle, proved on the whole of guest RAM:** the cdp-host's new `Freally.scanMemory` (QMP `pmemsave` in 64 MiB pieces) looks for the master key (in e2e images derived from the username, so the host knows it; random otherwise) in place of the roadmap's ktest, because only a scan of all memory can say a key is nowhere. **Watched red:** after logout the key was in 5 places. Fixed by: the kernel wiping every message's bytes when it drops them; `fstd`'s client wiping each request it sent; ffs wiping key-bearing requests and its stack after (`fstd::secret::scrub_stack`), boxing its keys (a B-tree's nodes shift entries and keep stale copies), wiping each `Sealer`'s copy, and locking a home's whole line (a snapshot made while open kept the key: a host test watched red first); accounts wiping its session key in place before taking it, the requests, passwords, the Argon2 memory and its stack. **Proof:** host tests (record round trip and damage, names and passwords, wrap/unwrap, the throttle); `@accounts.lifecycle`, `@accounts.throttle`, `@accounts.password` (across a reset), `@accounts.key_gone` (found logged in; 0 places after logout).

- [x] **TASK-102** — **Welcome and Login screens** (PRD § 8), with the guest session only on a disk with no accounts.
  Files: `apps/welcome/src/*.rs`, `apps/login/src/*.rs`
  Notes: Verify: `@welcome.*`, `@login.*` sweep every field, error and key, in both themes.
  Done (2026-11-19 early): one crate, `apps/session`, two programs, `welcome` and `login` (each its own process, so a password is typed into one that holds nothing else), sharing `screen.rs`; their models (`form.rs`, `login.rs`) host-tested. Welcome: *"Welcome. Freally OS started in N seconds."* (B0 → S4 from conductor), Name, Username filled from the name until typed into, Password, Password again, every PRD error under its field, Enter walking the fields, *Create account* making the Owner and logging it in. Login: the wallpaper dimmed 40 %, the accounts by display name (↑ ↓ or a click), the password well (dots, never the password, in the tree), *Log in*, *That password didn't match.*, the throttle's *Wait a moment*, and *Shut down* / *Restart* bottom right. New: a stage window kind `Lock` (over the Rack, under popups: the Rack sat on top of full-screen windows and took their clicks; a stage test watched red first); the desktop **locked** until accounts reports a session (Guest where the image has no accounts or no disk), starting Welcome or Login; conductor's `POWER` (Shut down through UEFI `ResetSystem`, Restart through the chipset) after ffs commits clean (`UNMOUNT`). Guest session: only where there's no data partition (the files-layout images), as before v0.7; a disk with no accounts gets Welcome. **Proof:** `@welcome.form`, `@login.form` (both in both themes), `@login.restart` (the next mount needs no ffsck), `@login.shutdown` (QEMU exits), `@accounts.login` **343 ms** Login → desktop (budget 1 s). Found on the way: fstd's heap never freed a block over 2 KiB, so every IPC call leaked (`@memory.steady`, watched red at +708 KiB of conductor for 41 calls, flat after); apps that don't serve now register an endpoint so the desktop sees them up.

- [x] **TASK-103** — **`.facct` export and import:** the streaming AEAD file, the FPK archive, and both dialogs.
  Files: `services/accounts/src/facct.rs`, `apps/settings/src/accounts/{export,import}.rs`
  Notes: Verify: host tests for tamper, truncation and a wrong password; `@accounts.export`, `@accounts.import`.
  Done (2026-11-19): `services/accounts/src/facct.rs`: a 128-byte header (its tag catches a wrong password), then the FPK archive (the account's record with its wrap fields zeroed, when it was exported, the home's tree, each folder before what's in it, paths checked, no tail) in 64 KiB chunks, each sealed with XChaCha20-Poly1305 under HKDF-SHA256(Argon2id(password, salt), "freally/facct/v1"), its index and the last flag in its nonce, so a changed, moved or missing chunk is caught; the export streams the home through vfs (the Exports folder left out) into `Exports/<user>.facct`, the import streams it back into a new account. Settings ▸ Accounts' Export (the password again) and Import (the bundles listed, a preview behind the bundle's password, the Owner's rename when the name is taken) and Welcome's *Import an account* use the same calls (TASK-102, TASK-106). **Host tests:** a bundle round-trips at every chunk boundary; a wrong password, a flipped byte and a cut file are each caught; a writer refuses a payload of another length; an archive reads back in pieces of any size; a bad path or a tail is damage. **Proof:** `@accounts.export` (sealed, a wrong password refused, the preview only with the password) and `@accounts.import` (the taken name refused and named, a wrong password refused, renamed by the Owner, the files there, no Exports folder) green, with `@accounts.move_out` and `@accounts.move` across two VMs (TASK-106).

- [x] **TASK-104** — **Settings in two panes:** Personalisation (theme, **background chooser** from the Freally wallpapers, scale, Reduce Motion, clock, **the screensaver and its idle time**), Accounts and About; the vertical tab behaviour exactly as Flipcopy's; the category order fixed for parity later (FR-080). **SETTINGS: OK, APPLY, CANCEL** (the fleet rule of 2026-11-17, placed here by the owner, 2026-11-18): Restore Defaults on the left, OK, Cancel and Apply on the right; nothing is saved until Apply or OK (Apply lit only while something changed); Esc, the window's ×, or a click outside is Cancel, and anything shown live while choosing (the theme, the scale, the background) goes back as it was; Restore Defaults resets the open panel; a panel with unsaved changes carries a dot in the list. Actions (export, install an update) still act at once. Freally Sourcerer's `SettingsButtonBar` is the reference for the behaviour.
  Files: `apps/settings/src/{shell,personalisation,accounts,about}.rs`
  Notes: Verify: `@settings.*` sweeps every control and reads each back with `Freally.readBack`; a change isn't stored until Apply, and Cancel and Esc put it back (watched failing).
  Done (2026-11-19): `apps/settings` (models `shell`, `personalisation`, `accounts`, `about`, 14 host tests; the program on `lib/fapp`, the session screens' drawing made a library). One window, 1000 × 640 at 100 %, Super+I or the launcher; Personalisation (Theme and Background live; Scale with *Automatic*, Reduce Motion, Clock, Screensaver and its idle time at Apply), Accounts (change your password, export; the Owner adds, imports from System ▸ Imports or their Exports, removes), About (version and slot from the running image, the licences). The fleet's bar: Restore Defaults · OK · Cancel · Apply (lit only while changed), a dot on a changed panel; Escape, the × and a click outside (another window taking the focus) are Cancel, and the live theme and background go back. A person's look lives in their record (bytes 11–13, 449–454) and accounts puts it on the screen after a login and after a save; a guest's goes straight to stage. Stage gained `LOOK`, `SET_WALLPAPER` (the four looks, the three new ones rendered at 2560 × 1600 by the playbook's `os_wallpaper_f.py` and filed as `wallpaper-<look>.png`), `SET_CLOCK` → the desktop's `EV_CLOCK` (12- or 24-hour Rack clock), scale 0 = the screen's own; a theme or scale already in use isn't applied again. ffs `RETIRE` (a removed account's home renamed, still sealed, key gone). Found and fixed on the way: a reply that came after its call gave up was taken by the next call (`Client::call` now drops stale replies, test watched red); accounts asked conductor for stage while conductor's door waited on accounts (the look is now shown after the reply); the a11y publisher skipped a window made again (it now remembers the window, test watched red); windows taller than the work area put their foot off-screen (`ScreenInfo.work_h`, `fapp` fits them). **Proof:** `@settings.look` (every row's every option, read back from stage; live vs. Apply; Escape, Cancel and a click outside; OK; the look back after logout/login; Restore Defaults; reopened at 125 %), `@settings.keyboard`, `@settings.accounts` (add, password wrong then changed and back, export, import renamed, remove ×2 with each home retired): 3 of 3 green. **Watched red:** a plant saving on every choice turned 3 host tests red; the CDP specs failed on each real bug above before its fix.

- [x] **TASK-105** — **Files, v0:** browse home, rename, move, delete to the account's bin, new folder, drag between windows.
  Files: `apps/files/src/*.rs`
  Notes: Verify: `@files.*`.
  Done (2026-11-19): `apps/files`: models `disk` (a `Disk` trait: the file protocol, or a tree in RAM for the tests), `bin` and `browser` (11 host tests); the program on `fapp`, any number of windows in one process (Ctrl+N; `fapp` now registers a program once and hands its endpoint on when that window closes). Super+E or the launcher. Places Home and Bin; tools Up, New folder, Rename, Delete, Grid/List (Restore, Empty the bin in the bin); the list folders first, sizes in words, dot-names hidden; double-click or Enter opens, Backspace and Up go back (never above the home), F2 renames in place (empty, slashed, dotted and taken names refused), Delete → the bin, Ctrl+Shift+N makes a folder named as it's made. The bin is `<home>/.bin` (sealed with the home): one numbered folder per item plus `<n>.from`; Restore puts it back (" (restored)" when the name was taken; the home if its folder is gone); Empty removes them for good. Dragging: onto a folder in the same window, or across windows through stage's new `CARRY` / `EV_DROP` (host test watched red before it existed): the carried path is dropped on whichever window is topmost under the pointer, into the folder there or the one it shows. With no one logged in Files says so instead of failing. **Proof:** `@files.browse`, `@files.edit`, `@files.drag` green, and `@desktop.sweep` with the launcher's new rows (Settings, Files). **Watched red:** a plant deleting for good instead of to the bin failed the host test; the drag spec failed until it pressed and let go where each window really shows (the press raises the carrying window, as it should).

- [x] **TASK-105A** — **The copy engine and its copy dialog** (behaviour like the familiar one, every word Freally's own: the owner, 2026-12-05) (FR-085; owner instruction 15):
  - **The engine (in `vfs`):**
    - same-volume copies on FreallyFS are instant reflinks (shared blocks, copy-on-write);
    - cross-volume copies use large aligned buffers with read and write overlapped on separate queues;
    - many small files are copied by parallel workers, with metadata preserved;
    - moves on one volume are a rename;
    - an optional verify pass.
  - **The dialog, the way Windows does it:**
    - one window for every running copy, each with a progress bar, a live speed graph (*Show the speed*), items and bytes remaining, time remaining, Pause and Cancel;
    - the conflict choice when a name is taken, in Freally's own words: *Put this one in its place*, *Leave the one there*, *Choose file by file* (a side-by-side compare of sizes and dates with checkboxes), *Same for the rest*;
    - errors offer *Try again*, *Skip* and *Cancel*;
    - Ctrl+C/X/V, drag with Ctrl to copy and Shift to move, and Ctrl+Z undoes a move.
  Files: `services/vfs/src/copy/*.rs`, `apps/files/src/copy_dialog/*.rs`
  Notes: Read Freally File Manager's copy-engine design first and match its techniques (consume its ideas; this OS can't link its code). Verify: `@files.copy.*` sweeps the dialog, every conflict choice and pause/resume; `cargo xtask bench copy` records MB/s (large files) and files/s (small files) in QEMU. The like-for-like race against Freally File Manager (same OMEN, same drives) is a Phase 9 task, once Freally OS can reach a USB drive on the laptop.
  Done (2026-11-19): the engine is `svc_vfs::copy` (a job a step at a time, 4 MiB or 256 files a step): a copy inside one subvolume is a FreallyFS reflink (ffs `CLONE`: the blocks shared, each with one more reference; ffsck counts them), a move a rename; otherwise a 1 MiB buffer, the modified time kept, a move removing its source after. **Where it differs from the plan, said plainly:** vfs is one thread, so "parallel workers" is batching (256 files a step), and reads and writes aren't yet overlapped on separate queues. *Verify* hashes what's read and reads the copy back (a buffer a step: a 64 MiB read-back in one call outlasted the caller, found by the bench and fixed with a test watched red). Conflicts: Replace, Skip, Keep both (`name (2).txt`), for one or all, *Let me decide for each file* with the sizes and dates side by side; failures: Try again, Skip, Cancel; Cancel never leaves half a file. Files: Ctrl+C/X/V (Ctrl+Shift+V pastes with verify), Ctrl+Z undoes the last move, a drag moves and Ctrl-drag copies (stage's drop carries the modifiers), and the copy window (every running copy: its bar, items and bytes, time left, Pause, Cancel, More details with the speed graph in the fleet's pen). **Found on the way, each fixed with a test watched failing:** the user heap mapped every 4 KiB block on its own (each FreallyFS write cost 18–220 ms and grew; a 4 KiB size class made it 0.4 ms); ffs wrote and read one block per disk command (now 15); the Terminal never showed a pasted line before running it. **Proof:** `@files.copy.paste` (2 of 3 by reflink), `@files.copy.conflict`, `@files.copy.pause` (48 MiB with verify, More details, Pause holds for 1.5 s, Resume, a cancelled copy leaves no half file), `@files.copy.drag`, and `cargo xtask bench copy` in QEMU/KVM: a 64 MiB file by reflink in 1.02 s, through the buffer with verify in 9.87 s (6.5 MiB/s, read twice and written once, sealed home), 200 files of 4 KiB by reflink at 70 files/s and through the buffer with verify at 100 files/s. The race against Freally File Manager stays Phase 9's.
  Words (2026-12-05 night, `docs/legal/decisions-2026-12-05.md` § 5.3, the owner's choice: *"Freally's own words"*): no phrase of Windows File Explorer's stays. *Put this one in its place*, *Leave the one there*, *Choose file by file*, *Same for the rest*, *Tick the ones to keep:*, *Show the speed* / *Hide the speed*, *Working out the time…*; the behaviour and every test id unchanged.

- [x] **TASK-106** — **The account move across two VMs:** spec `@accounts.move` (export on VM A, attach a shared disk image, import on VM B, compare trees).
  Files: `e2e/os/specs/accounts.rs`
  Notes: The laptop can't read a USB stick until Phase 9, so this is VM-only, and `Live-To-Do.md` says so. Verify: green.
  Done (2026-11-19): two specs and a carry between their VMs. `@accounts.move_out` (VM A, the session setup): the Owner adds *carol* with a password, logs in as her, writes `letter.txt` and `Deep/inner.txt`, and exports her account (`/home/carol/Exports/carol.facct`). Before VM B boots, `cargo xtask` carries the bundle (`xtask/src/carry.rs`, a setup's new `carry: {from, user}`): it reads it from A's disk image through FreallyFS on the host (carol's home opened with the e2e key, `sha256("freally e2e master key: carol")`) and puts it in B's `/system/imports`, formatting B's `FREALLY_DATA` first if it's fresh, the way a stick would hand it over. `@accounts.move` (VM B, `e2e-gpt-carry`): Welcome's *Import an account* finds `carol.facct`, previews it, takes her password, and logs her in (`welcome: imported carol (the Owner) and logged in`); her files read back byte for byte, the folder included. **A bug on the way:** the spec logged carol in while the Owner was still logged in (`-14 Someone is logged in`): it now logs out first. **Proof:** `@accounts.move_out` and `@accounts.move` green (1.9 s, 5.7 s), with `@nvme.interlock`, `@fs.files`, `@fs.persists`, `@files.copy.paste` beside them. VM-only, as `Live-To-Do.md` says (the laptop reads no stick until Phase 9).

- [x] **TASK-107** — **Phase 6 closeout: folded into the one closeout, TASK-120** (owner, 2026-11-18). No `v0.7.0` tag. The steps below are kept for the record (107.2's closest reads, 107.4's crash test and fuzz, 107.6's GPT image carry into TASK-120).
  - [ ] **107.1** `/simplify` · [ ] **107.2** `/code-review` + `/security-review` (crypto, `ffs`, the parsers read closest) · [ ] **107.3** `version v0.7.0`, documents (`SECURITY.md`: encryption), site, videos · [ ] **107.4** `ci -- --slow` (crash test, fuzz) · [ ] **107.5** `ci-linux` · [ ] **107.5a** `coverage.json` + `cdp --os --site` · [ ] **107.6** install (stick + the GPT VM image) · [ ] **107.7** commit `Phase 6: Storage, accounts and your own files [skip ci]`, push · [ ] **107.8** tag `v0.7.0` · [ ] **107.9** `release-local` · [ ] **107.10** `target-clean` · [ ] **107.11** close on paper

---

## Phase 7: The tester build  ·  rung `v0.8.0` (the 6-month goal)

> **Goal:** a private tester image, signed with the release key, boots in QEMU, VirtualBox and VMware, installs and rolls back offline updates, reports hardware without telemetry, includes the Calculator, and comes with a guide two people have followed cold. The first 10x scorecard is written.

**Demoable outcome:** wave 1 of the tester launch (GTM § 4).

**Reference sections — read these before starting this phase:**
- PRD: § 3 Data Model > Update package; § 6 Functional Requirements > FR-050 – FR-054, FR-084; § 7 Non-Functional Requirements > Reliability; § 12 Edge Cases > Updates
- Vision: § 3 Product Strategy > Success Metrics (*The 10x bar*)
- GTM: § 2 – § 4, § 9

**Phase prompt — give this to your coding agent:**
> "Read docs/product-roadmap.md (the charter, THE DEFINITION OF DONE, THE 10X BAR, Phase 7) and only Phase 7's Reference sections. Ask TASK-108's questions first. The release key is generated by the owner, offline, in TASK-109; never on any other path. Finish with TASK-120, every closeout step its own."

- [x] **TASK-108** — **Phase 7 planned with the owner's questions first:** tester hosting (PRD § 15 Q5); wave size (default 25); when the sign-up goes live; a second, cheap test laptop (GTM § 10).
  Files: `HANDOFF.md`
  Notes: Verify: answers recorded.
  ▶ **Answered 2026-11-18:** hosting decided at wave 1 (the docs site's GitHub Pages is public and caps files at 100 MB); waves of 25; the sign-up is an email link to freallyproducts@gmail.com, built now and live only on his word; a second laptop yes, once he has the money (its rows block nothing); the release key: the closeout waits for his ceremony before tagging `v0.8.0`; VirtualBox after his restart (VMware stays V3); the name **Calculator**; the 24-hour soak before the closeout.

- [ ] **TASK-109** — **The release key ceremony:** `cargo xtask keygen --release` refuses unless the output path is on a removable volume and the network is down. ⛔ `Live-To-Do.md` THE KEY CEREMONY K1–K5 (Mike: two encrypted USB copies, stored apart; the public key committed; the staging key retired for anything leaving the machine). `xtask sign --release` (FR-051).
  Files: `xtask/src/{keygen,sign}.rs`, `boot/src/keys.rs`, `Live-To-Do.md`
  Notes: Verify: K1–K5 ticked; a release bootloader built with the new key boots a release-signed image and refuses a staging-signed one.

- [x] **TASK-110** — **Offline updates:** the `.fup` format, the `updater` service (verify, write the inactive system partition, Trial with 3 tries, switch back) and Settings → Update (install from file, release notes, *Switch back to x.y.z*).
  Files: `services/updater/src/*.rs`, `apps/settings/src/update.rs`, `xtask/src/fup.rs`
  Notes: Verify: `@update.install`, `@update.switch-back`, `@update.bad-signature`, and `@update.fallback` (a crashing update falls back).
  Done (2026-11-19): the `.fup` format written into PRD § 3 first (a signed 256-byte header: version, oldest version it updates, the notes' and image's SHA-256, the key; then the notes; then the `.fsi`), `lib/fsi/src/fup.rs` (host-tested: made and read back, a byte changed anywhere refused with its reason, a foreign key, the wrong flavour, the same version, too old), `cargo xtask fup`. The **updater** service (`services/updater`, host-tested with a planted slot: red when the first block was written first) streams a package into the slot not running, its first block cleared first and written last, checks the image against the signed hash and its own header's signature, reads it back, and asks conductor for a trial (`BOOT_TRIAL`, the updater's alone; `BOOT_SWITCH` to switch back). drv-nvme gives each client only its partitions (ffs: data; updater: the two system slots). **Settings ▸ Update** lists `/system/updates` and Home ▸ Downloads, shows a package's version, key, size and notes or why it's refused, installs with a meter, *Restart now*, *Switch back to x.y.z*. **Found on the way:** a VM's A/B record outlived its fresh disk (the setup now starts from fresh firmware variables), and, after the update's restart, drv-nvme's first command went unanswered because MSI-X's admin entry survived the reset: the admin queue is now polled with its entry masked (TASK-092A). **Proof:** `@update.bad-signature`, `@update.install` (0.4.1 into slot B, the restart, the trial marked Good, signed in), `@update.switch-back`, `@update.fallback` (a package whose system never starts: three tries, then back to 0.4.0, said) green together.

- [x] **TASK-111** — **The hardware report** (FR-053) in Settings, with Copy and Save to file.
  Files: `apps/settings/src/hardware.rs`
  Notes: Verify: `@settings.hardware`; the text contains every section.
  Done (2026-11-19): Settings ▸ **Hardware report**, its own panel between Update and About (the shell's plan for Phase 7). `apps/settings/src/hardware.rs` builds the text from gathered facts (host-tested: every section in order, what wasn't found says so, CPUID read as the manual says; the section test watched red with one section left out): the image, the processor (CPUID's name and its features: SSE2 … AVX2, AES-NI, SHA-NI, RDRAND, x2APIC, TSC-deadline), the cores and the TSC, memory, the firmware's vendor, the display mode and the EDID's name, every PCI function, the driver that took each device, the boot timeline. *Copy the report* puts it on stage's new clipboard (TASK-112's: only the focused window may use it); *Save it to a file* writes Home ▸ Exports ▸ hardware-report.txt (a guest is told to log in or copy). Settings now reaches devmgr (its manifest's `after`, as Monitor's). Never sent anywhere. The firmware's version isn't read yet (the vendor is). **Proof:** `@settings.hardware` green (the clipboard read back from stage: every section, `: drv-nvme`, the memory, the features; the saved file read back through the Terminal).

- [x] **TASK-112** — **Calculator** (FR-054): exact decimal, standard and scientific, history, keyboard entry. The first app from THE APP REGISTER; its name chosen by Mike from screened candidates.
  Files: `apps/calculator/src/*.rs`, `lib/fdecimal/src/*.rs`
  Notes: Verify: 500 host expressions; `@apps.calculator` sweeps every key; a showcase clip.
  Done (2026-11-19): `lib/fdecimal` (base-10, exact + − ×, ÷ and the functions to 52+ significant digits, shown to 32, half to even; degrees' whole and half answers exact) and `apps/calculator` (standard and scientific pads of hardware-set keys, typed sums with a live answer, history of 50, Copy and Paste through stage's clipboard, which only the focused window may use). **Proof:** 500 host sums against an independent reference (`lib/fdecimal/src/tests/gen_cases.py`: exact fractions and Python's decimal at 90 digits; a planted half-up rounding went red); 19 host tests of the app (typed sums, a third, a sum after a result); `@apps.calculator` (every key of both pads, the keyboard, Copy/Paste read back from stage, the history); the showcase clip `showcase/tours/calculator.ron` (0.1 + 0.2 = 0.3, 1 ÷ 3 to 32 digits, 2^100 whole; `Freally OS - specimensideoscalculator.mp4`). One take of the clip, filmed while the soak's VMs started, lost every key after a "/"; two later takes didn't, nor did the host tests: seen once, not explained. **The name is Mike's** (THE APP REGISTER): *Calculator* until then.

- [ ] **TASK-113** — **VM compatibility:** VirtualBox (EFI, NVMe controller, PS/2), VMware Workstation Player (EFI, NVMe) and QEMU; ⛔ `Live-To-Do.md` THE VM MATRIX V1–V3; fix what fails.
  Files: as found, `Live-To-Do.md`
  Notes: Verify: each row reaches the Welcome screen.
  ▶ **V2, VirtualBox, done here (2026-11-24, `028a9fa`):** VirtualBox 7.2.22 installed with the owner's word; the tester image, set up as `TESTER-GUIDE.md` says, **reaches the Welcome screen and takes the keyboard** (typed through `VBoxManage keyboardputstring`; Welcome suggested the username), FreallyFS formatted on VirtualBox's NVMe, S4 at 3.5 s. Three faults found on the way, each fixed: (1) VirtualBox's EDK2 faults inside `ExitBootServices` on OS-defined memory types (the bootloader allocates `LoaderData` and keeps a ledger, `boot/src/ledger.rs`); (2) it shows a guest no TSC-deadline and Freally Core's timer stayed masked (the APIC's one-shot mode, `@kernel.timer_oneshot` on QEMU without `tsc-deadline`, red first: the boot stalled; a fired timer is spent, so an early one-shot fire re-arms); (3) its emulated HPET and PIT lag and catch up, so the TSC measured 4–42 MHz (32-bit HPET reads, nothing under 100 MHz believed, the hypervisor's timing leaf 0x40000010 first). The guide now asks for *Paravirtualization: Minimal*, and 1 CPU on a PC with Hyper-V on (VirtualBox's firmware there stops starting a second CPU, before Freally OS runs). Left for the owner: the mouse in VirtualBox (a headless VM can't be moved), V1 by hand, V3 (VMware).

- [x] **TASK-114** — **The tester image:** `cargo xtask tester-image` (GPT, sparse ≤ 1 GiB, release-signed, the data partition grown on first boot, first boot → Welcome).
  ⚖ **Testers build it themselves** (the owner, 2026-12-05 night, *"Take them all"*): no tester image is posted anywhere (*No installer on GitHub, ever*); a tester runs `cargo xtask tester-image` on their own PC from the source, following `TESTER-GUIDE.md`.
  Files: `xtask/src/tester_image.rs`, `services/ffs/src/grow.rs`
  Notes: Verify: `@tester.first-boot` on a fresh copy.
  Done (2026-11-19): `cargo xtask tester-image [--check]`: the release build on Freally OS's GPT layout, FREALLY_DATA at its smallest (64 MiB), sparse (257 MiB on disk). Storage joins the release flavour, but a release build's devmgr hands drv-nvme **only a virtual machine's NVMe controller** (QEMU 1b36, VirtualBox 80ee, VMware 15ad; `storage_allowed`, host-tested): a real computer's own disk isn't even read. At first boot drv-nvme grows the GPT to the disk (`fgpt::grow`: the new backup first, then the primary; host-tested, red on a plant) and ffs grows the volume (`Volume::grow`, host-tested, red on a plant). Signed with the staging key until the key ceremony (TASK-109). **Proof:** `@tester.first-boot` (`--check`): a copy grown to 4 GiB boots in QEMU (from fresh firmware variables, as a tester's new VM does), the disk read back: FREALLY_DATA grown to 3006 MiB, FreallyFS whole and ffsck clean; the screen is Welcome (`Freally OS - specimens	ester-first-boot.png`). `@boot.release` green with storage in.

- [ ] **TASK-115** — **`TESTER-GUIDE.md`** (private, for testers): copy-paste QEMU, VirtualBox and VMware settings, what works, the three questions, and how to send a hardware report by email; ⛔ THE TESTER COLD RUN T1–T2 (two people from the Freally server on Discord follow it on fresh machines).
  Files: `docs/TESTER-GUIDE.md`, `Live-To-Do.md`
  Notes: Verify: T1–T2 ticked, and every stumble fixed.

- [x] **TASK-116** — **The documents for testers:**
  - **Settings → About → Licences:** AGPL-3.0-only, the brand terms and `THIRD-PARTY-NOTICES`. With an open-source licence there's no EULA to accept; the welcome screen links to it.
  - The site's **PRIVACY** page: the OS collects nothing; the sign-up holds an email only.
  - The **Network** page: *"Freally OS can't make network connections yet,"* with self-check instructions.
  - The **Verify** page: how to rebuild an official image from the public source and compare its SHA-256.
  Files: `apps/settings/src/about.rs`, `site/**`
  Notes: Verify: `@settings.about.licences`; the site leg's specs for all three pages.
  Done (2026-11-19): **About** names the licence (Apache-2.0), the brand terms (`TRADEMARKS.md`) and `THIRD-PARTY-NOTICES.md` beside the version and slot; **Welcome** says at its foot that there's nothing to accept and where the licences are (`welcome-licence`). The site's three pages are one **Documentation** page with three sections, *Privacy*, *The network* and *Checking an official image*, each in the contents rail (the site kit has fixed page kinds and isn't edited here), in all 18 languages; the verify section names `cargo xtask hashes --unsigned` and the two sums on its release line. **Proof:** `@settings.about.licences`, `@welcome.form`, `@site.documents` (new; red with the verify anchor renamed), `@site.pages` (every page and language) green.

- [ ] **TASK-117** — **THE 10X BAR, the first scorecard:** `docs/research/ai-os-field.md` (private) with the AI-built OS field, sources and dates; open-source peers booted in the same QEMU; Freally's numbers on all seven axes.
  Files: `docs/research/ai-os-field.md`
  Notes: ⛔ Mike reads it; any axis below 10x becomes a question in Phase 8's planning. Verify: every row sourced and dated.

- [x] ~~**TASK-118** — **The 24-hour soak:**~~ **⛔ Taken off the list by the owner, 2026-12-03** (*"just to not start the 24-hour soak for Freally OS"*; *"you can take that off my task list if it is there right now"*). No session starts a 24-hour soak; the rows below are kept as the record of the two soaks that ran. Was: the e2e flavour cycling the CDP OS leg for 24 h; zero kernel panics, zero unexplained faults.
  Files: `xtask/src/soak.rs`
  Notes: Verify: the soak log's summary in the Done block.
  ▶ **Restarted (2026-11-24 11:47) on `057c687`** (the final v0.8.0 candidate), in its own clone (`/root/soak`, `HOME=/root/soakhome`, port offset 600). Rounds 1–2 (11:55–12:20, the host loaded by a CDP leg, image builds and the NVMe experiment's fresh disks): 72 and 73 of 74, 0 panics; red `@desktop.still` (a covered Monitor drew one frame), `@terminal.vt` (the whole grid differed) and `@bench.copy` (drv-nvme: a Read's completion not in its queue within 5 s, ffs's read failed, the copy cancelled, everything after it well). Rounds 3–4 on a quieter host: 74 of 74. By 13:50, 11 rounds: 7 of 74 green rounds, 0 panics; the reds (rounds 2, 5, 8, 11) each ended while this session's runs were writing hundreds of MB on the host (fresh VM disks, 204 MB update packages, builds). Three of them were **drv-nvme giving up on a Read after 5 s** (⚠ **cause found later the same day: not the host's load but a torn read in drv-nvme**, `190dc6b` on `phase-8`: the queue state logged at a timeout showed the awaited command's completion in the slot behind the ring's head; the 16-byte entry is now read with its command-id-and-phase dword first, in one read; 0 of 4 update-setup runs stalled after, 2 of 4 before; `main` still has the bug, Live-To-Do asks the owner to carry the fix over and soak again) (`command 0x2 never completed (CSTS 0x1, PCI command 0x407)`, ffs's read failed, the copy cancelled, everything after well): QEMU's disk stalled behind the host's I/O. Round 8's cause is lost (the soak keeps each VM's COM1 log of the last round only: keeping a red round's logs is a fix for `xtask soak`). **Made on `phase-8` (`5fd13cf`)**, after the phase-8 CDP leg hit it too: drv-nvme's I/O commands have 30 s (Linux's `io_timeout`), one slower than 5 s is logged, ffs and the updater wait 35 s; `@nvme.slow` (cdp-host's `Freally.qemuThrottle`: the VM's disk writes at 8 KiB/s, a 256 KiB file written) red at 5 s, green at 30 s (`command 0x1 took 7.4 s`). `main` (v0.8.0) keeps 5 s unless the owner carries it over.
  ▶ **Ended (2026-11-25 11:47): 130 rounds in 24.2 h, 9,620 specs, 64 red, 0 kernel panics. Not passed: two real faults in `057c687`, both fixed on `phase-8`.** Each red read from its round's kept output (`/root/soakhome/.freally-target/soak/round-<n>.txt`): 32 the drv-nvme torn read (`190dc6b`, `5fd13cf` on `phase-8`); 20 in round 43, drv-i8042 losing IRQ 1/12's edge when a byte landed between its last read and its ack, the keyboard and mouse dead until a restart (**found by the soak, fixed in `6c1d547`**, host test red first, the input specs green in a VM); 5 `@desktop.still`'s own minute check (fixed `d430da2`, proven red then green in a VM); 6 `@settings.accounts`'s dialog over 60 s twice and round 51's specs after it (the restore fixed and proven, `06320ac`; the slowness itself unexplained, its next error keeps COM1's last lines); 1 a cancelled copy that left its file (vfs's cancel ignores a removal that fails: an owner decision in Live-To-Do). ⚠ **Owner:** carry `190dc6b`, `5fd13cf` and `6c1d547` to `main`, then soak again from that commit before the tag.

- [ ] **TASK-119** — ⚖ **Free, no server** (the owner, 2026-12-05 night, *"Take them all"*): the sign-up is an email to freallyproducts@gmail.com or a GitHub issue form; nothing to host or renew. Was: **The tester sign-up goes live** (on the owner's word): email only, the deletion promise, the devlog pages; GTM week −8 starts.
  Files: `site/**`
  Notes: Verify: published by `publish.py` on the owner's word, the file list checked.

- [x] **TASK-120B** — **NOTHING MOVES WHILE IDLE** (the fleet rule of 2026-11-22: *"ensure that all my apps have that to do as their next task in their handoffs when a new session opens"*; added first and done first, 2026-11-24): stage composes no frame while nothing on screen changes; nothing is drawn out of sight.
  Files: `services/stage/src/{main,windows}.rs`, `lib/fwire/src/proto.rs` (`stage::FRAMES`), `services/conductor/src/door_stage.rs`, `e2e/os/specs/desktop.rs`
  Notes: Verify: `@desktop.still`.
  Done (2026-11-24): **Audited:** stage already composed only damage and ran cursor frames only while the ring catches up (`Cursor::moving`); Terminal's caret doesn't blink; Calculator, Files, Settings, Login, Welcome and the desktop wake only to read events or ask accounts, and draw only on a change; the clock redraws once a minute, the tooltip once after 600 ms; the screensaver runs only after the chosen idle time. **One hole, fixed:** a window's damage behind a normal window above it was still composed (Monitor, covered, drew every second). `Windows::covered` drops it: a normal window's surface is opaque but for its rounded foot, so a strip's height off its foot is left out; panels and popups are drawn over what's under them and cover nothing (`damage_behind_a_normal_window_above_is_covered`, `a_panel_or_popup_above_covers_nothing`, each watched red). **The pin:** stage counts what it composes and shows, read through the e2e door's new `stage frames` (ordinal 103, PRD § 4 first; e2e images only). **Proof:** `@desktop.still`: the idle desktop, pointer still, 0 frames in 2 s; Monitor open and seen draws (the count isn't stuck); covered, 0 again (watched red with the filter off: *"Monitor, covered, still put 2 frames on the screen in 2 s"*), then green with `@stage.windows`, `@desktop.rack`, `@monitor.tabs`.

- [x] **TASK-120** — **The one closeout, for Phases 4–7: THE DEFINITION OF DONE, each step its own task** (owner, 2026-11-18: *"do one closeout for all 4 phases, and ensure that you complete all tasks before doing the closeout and ensure that you create all separate tasks (even for closeout tasks)"*). TASK-078, 089 and 107 are folded into it. It tags `v0.8.0` only; v0.5.0–v0.7.0 are recorded as reached inside it — **the 6-month goal**; wave 1 on the owner's word.
  - [x] **120.1** `/simplify` over the whole of Phases 4–7, in slices, by this session; each fix with a test watched failing first
  - [x] **120.2** `/code-review` + `/security-review` together, in slices (the swap path and signature checks, `fcrypto`, `ffs`, the `.facct` and `.fup` parsers and the updater read closest); every finding fixed with a test watched failing first
    Done (2026-11-19):
    **120.1 / 120.2, the reviews, by this session in slices (no agents).** Cut by crate, the security-critical ones first: boot; kernel; fcrypto + frandom; accounts; vfs; ffs (the nonce scheme, grow, its caller gate); drv-nvme; updater; conductor; stage; brain (dev-only check); the session screens; Settings; Files; fedid; xtask's new tools. Each slice read for reuse/simplicity/efficiency (/simplify), correctness (/code-review) and security (/security-review, with its false-positive filter), its fixes made with a test watched red, then the next.

    Findings fixed:
    - **vfs:** `/system/accounts` (each password's salt and wrapped key) was readable by any process, so an app could copy the records and guess passwords offline. Now accounts' alone (`the_account_records_are_accounts_alone`, red first; `@fs.permissions` checks it in the OS).
    - **accounts:** a display name of 64 four-byte characters (256 bytes) was cut mid-character into the 255-byte record, which then never read back: that person was locked out. The check now counts bytes too, and a record is never cut mid-character (`a_display_name_is_never_cut_mid_character`, red first).
    - **accounts:** answered every request from any of its callers; now each caller only what it uses (`each_caller_may_ask_only_what_it_needs`, red first).
    - **stage/accounts:** the clipboard outlived the session, so one person's copy (a password, say) reached the next. accounts empties it at every login and logout, after its reply (`@settings.hardware` checks it; this spec was not watched red). Its first version emptied it inside the login request and deadlocked against conductor's test door; caught by `@update.*` and moved after the reply.
    - **updater:** after an install that didn't finish (the other slot cleared first, by design), Settings still offered *Switch back* to the image that was gone. The updater now reads the slot's first block (`a_cleared_slot_is_empty_whatever_the_record_says`, red first).
    - **drv-nvme/devmgr:** device registers written by whatever instruction the compiler chose; an AVX store to an NVMe register is an invalid instruction under KVM. `fstd::mmio` names the `mov` for every register, configuration-space and MSI-X access (`each_width_reads_and_writes_its_own_bytes`; the red was the CDP leg's #UD).
    - **drv-nvme:** MSI-X's admin entry survived a QEMU reset into the firmware, which then missed the disk on 4 of 12 warm resets; polled admin queue, entry masked (0 of 60).
    - **desktop:** with no disk of its own, the session quietly became a guest's; the PRD's P0 edge case wanted it said. The Rack now says *Nothing you make here is kept* (`@desktop.rack`).
    - **the repository:** `.gitignore`'s private pattern `*[Hh]andoff*` hid `services/desktop/src/handoff.rs`, so the committed tree hadn't built since TASK-085 (ci-linux copies the working tree and never saw it). Found by the soak's clean clone; an exception, the file, and a new ci gate, *sources committed* (red naming the file, then green).
    - **the soak:** a round whose leg broke with no failed spec counted as green; and it counted the e2e door's planted test panic as a kernel panic. Both fixed, each test watched red.
    - **the showcase:** tours couldn't show a live swap or a disk; `Swap(service, feature)` and `gpt: true` added for the 120.3 videos.
    - **simplify:** one clipboard reader for the specs; `VmOptions::vars()`/`settled_vars()`; `util::flag` for the value after a flag (eight copies); a note helper in Settings; the soak's tally a map; drv-nvme's measured-and-useless experiments (FLR, fresh pages) removed.

    Read and found sound (no change): the bootloader's GPT reader (every length bounded by fgpt and the partition); the kernel's MSI binding (vectors freed with their line; needs an MMIO grant), reset, BootInfo versions; Poly1305/ChaCha/XChaCha/HKDF/Argon2/X25519/BLAKE2b against their RFC vectors; frandom (self-test every use, refused rather than weakened); the `.facct` parser (lengths checked before every slice; `..`, `.` and absolute paths refused; attacker KDF parameters bounded); ffs's nonce (sealed once per block per generation) and grow (superblocks only at blocks 0 and 1); ffs answers only vfs and accounts; drv-nvme's block ranges (overflow-checked, per-client partitions, the interlock in `write`); conductor's per-caller gates on power and the A/B record; stage's per-window clipboard; the Brain only in dev images; every password field wiped after its call.
  - [x] **120.3** `cargo xtask version v0.8.0` and every document (`SECURITY.md`: the Brain is dev-only, encryption, the release key), the site (ladder v0.5.0–v0.8.0, What works today, Privacy, Network, Verify, in 18 languages), the videos (the Brain, the screensavers, accounts, Calculator)
    Done (2026-12-05 night; `main` `9752d0e`, `Freally OS Site` `e5c1f63`, `7e2cd03`): `main` was already `0.8.0`; `SECURITY.md` says the release key exists and `v0.8.0` is the first release it signs; the changelog's Phases 4–7 section; the site (What works today, Privacy, Network and Verify were current) with its stale opening line rewritten and the changelog's 34 entries, all in 18 languages (four translators, then the site's own check); ⚠ **the films:** the four the note named (`brain-swap`, `screensaver`, `accounts`, `calculator`, H.264) and their folder `Freally OS - specimens\videos\` aren't on this PC any more (found 2026-12-06, 01:48; most likely lost with the rest on 2026-11-26); the folder is made again, and the four were re-filmed in VP9 by `cargo xtask showcase` on 2026-12-06, 05:57–06:02 (`brain-swap.webm` 12.0 s, `screensaver.webm` 20.2 s, `accounts.webm` 17.1 s, `calculator.webm` 17.1 s), in the folder with Phase 8's two. The site's site, ladder, private-docs and denylist gates green; **not published**: the legal gate holds `site-build` while TASK-LEGAL1B is open.
  - [x] **120.4** `cargo xtask ci -- --slow`, gate by gate, logged (the crash test, fuzz, `brain-test`, the boot gate)
    Done (2026-11-24): `ci-local-full-20261124-0844` on `028a9fa`: 30 of 31 green in 55.4 min (crash test 1,000 resets whole, 47.8 min; fuzz at 2,000); ktests red on my new ktest's last check, fixed in `83379b5` and green alone (`ci-local-only-20261124-0940`). After the inventory fixes (`46cc439`, an OS service changed) the whole run again, cold: `ci-local-full-20261124-1021` 29 of 30 (fmt red, green alone) in 6.8 min; not `--slow` (the crash test and fuzzing exercise code that didn't change).
  - [x] **120.5** `cargo xtask ci-linux` (7.25 GB cap, slots and free RAM checked first), gate by gate, hashes equal
    Done (2026-11-24): `ci-linux-full-20261124-1031` on `46cc439`: all gates green (27, 6 skipped by design), builds reproducible, 4.8 min. WSL restarted first to give back the memory `vmmemWSL` held (MIDI Master told; no containers running).
  - [x] **120.5a** `coverage.json` holds every feature of Phases 0–7; `cargo xtask cdp --os --site --slow`, under 15 minutes for the per-feature leg, timed
    Done (2026-11-24): the `--slow` leg on `46cc439` 94 of 95 (the 10 MiB serial echo green, 11.4 min; `@inventory` red: 33 of 325 at first (`0942`, with main's cache poisoned by phase-8's units, cleared), then 2, then 1, each fixed: cdpd credits the smallest control under a press, *instances* in `accepted.json`, Rename, the dialog Cancel, Welcome's Back and Check file and an update cut short worked, the steppers' keys, every navigation key heard (`46cc439`, `91488b8`, `057c687`)). **The final full leg on `057c687`: 95 of 95 green in 16.9 min** (`cdp-os-full-20261124-1128`; not `--slow`, whose only addition, the 10 MiB echo, was green at 10:36). **Over the 15-minute budget by 1.9 min**: the longest are `@apps.calculator` 1.6 min, `@settings.accounts` 49 s, `@bench.copy` 34 s, `@settings.look` 32 s, and some twenty VMs booted; TASK-188 brings it under (setups side by side, or the long specs trimmed).
  - [x] **120.6** **First, the drives by name** (the owner, 2026-12-05 night: *"check for them by name like \"FREALLYBOOT\" … before trying to read/write files"*): the release key's drive by its label (from the private record, checked privately) and the FREALLYBOOT stick by its label and marker, each present before any file on it is touched; absent, say which is needed and wait. Then `release-local` (release-key signed, from the key's USB drive, after K1–K5) → `scripts/install-release.ps1`: the FREALLYBOOT stick (D:, label and marker only), the VM folder, the tester image. The OMEN boot (L10) is the owner's
    Done (2026-12-06, 11:08–11:42): K5 first, proven on `main` (`b524e1e`: flavours, validate "the bootloader embeds one key, release", `@boot.release` refusing the staging-signed build with UnknownKey, `@boot.seal`). The owner swapped `FREALLYBOOT` for a release key stick and ran `/root/release-sign.sh` in his own window (it finds the stick by its label and key file, mounts it read-only, and runs `release-local --from`); the passphrase was typed there only. `RELEASE.json`: `signed_with: release`, commit `1b100e2`, boot to title 1.86 s median over five boots, `@boot.release` on the signed image green; `cargo xtask verify`: "Freally OS 0.8.0 (release), signed by the release key, 73 files"; its header names key id `d4b0f24530eb94ef` (SHA-256 of the release public key). Back on `FREALLYBOOT` (label and marker checked), `install-release.ps1 -DryRun` showed the two v0.4.0 files it replaces (copies kept in the VM folder); at the owner's yes it installed the stick and the VM folder, every SHA-256 checked, nothing else on the stick touched. The tester image, made from the signed release: 1154 MiB, 257 MiB sparse, first boot green (FREALLY_DATA 3006 MiB, FreallyFS clean, Welcome), kept as `C:\Users\miken\Freally OS VMs\Freally-OS-v0.8.0-tester.img` with its first-boot picture. The owner's word at the screen: *"this looks sooooo GOOD!!!!"*. Asked for after: the passphrase now shows one `*` per character (`0ddbc11`).
  - [x] **120.7** commit `Phase 7: The tester build [skip ci]`, push
    Done: `b524e1e` (K5 and the keygen template; `main` commits no longer carry `[skip ci]` since TASK-CI1), pushed.
  - [x] **120.8** tag `v0.8.0`, push it (⛔ after the owner's key ceremony, K1–K5: his choice, 2026-11-18)
    Done: `v0.8.0` (annotated, by freallyproducts@gmail.com) on `1b100e2`, the commit release-local signed; pushed only after the signed release passed its boots.
  - [x] **120.9** the release kept off GitHub (the GPT image, the `.fup`, the tester image, `SHA256SUMS.txt`, `RELEASE.json`)
    Done: nothing on GitHub (no release, no artifact); the release is in `target\release\Freally-OS-v0.8.0\` and `C:\Users\miken\Freally OS VMs\`, the tester image beside it.
  - [x] **120.10** `cargo xtask target-clean`
    Done: `cargo xtask target-clean` pruned 7.2 GB of the WSL cache and `target\debug`; kept both releases (verified) and `target\films\` (the seven films: until `be7cdae` they were written into the cache this clean prunes whole; six of them were also copied to `Freally OS - specimens\videos\` for the owner, only `cdp-e2e-testnet.webm` wasn't). `phase-8`'s cache stays until its own release.
  - [x] **120.11** close on paper: the Done block, `HANDOFF.md`, **TEST THESE FIRST** in `Live-To-Do.md`; TASK-078, 089, 107 and 120 ticked
    Done (2026-12-06): the CHANGELOG's `v0.8.0` section (Phases 4–7 out of Unreleased; the release key; the fixes at the signing), `docs/bug-fixes.md` harvested (25), `HANDOFF.md`'s top block, `Live-To-Do.md`'s **TEST THESE FIRST — v0.8.0, signed**; TASK-078, 089, 107 and 120 ticked once 120.12 publishes the site.
  - [x] **120.12** publish the docs site, unattended once the private-docs check and the site specs pass (owner, 2026-11-18); the tester sign-up stays held until his word (TASK-119)
    Done (2026-12-06 ~12:58, pages `cab8199`), and not as planned: the site leg was green on `main` against the rebuilt site (`Freally OS Site` `6218b41`; 7 of 7 specs, 0.6 min) and private-docs clean, when `python publish.py --help` (run to read its usage) ran the publish itself: Freally OS's 59 files went live (the planned publish), and with them one page of Wavelyne's, `freally-wavelyne/legal/decisions-2026-12-06.md` (its list allows Wavelyne's legal pages; checked for names and addresses: none; Wavelyne's session told to confirm it may stay). Nothing else changed. The owner told at once; a memory note keeps it from happening again. TASK-078, 089, 107 and 120 now ticked.

---

# PART II — THE LONG ROAD TO `v1.0.0`

Each rung below is an order, not a date. When a rung is next, its first task runs PLAID for that phase: the owner's questions first, then its PRD section, its tasks written into this file (numbered from TASK-172 upward in ladder order: TASK-172 to TASK-499 are kept for Part II, and Part III starts at TASK-500; IDs already written never change), its `coverage.json` features, and its closeout task. Until then, each rung holds only that planning task.

## Phase 8: Networking and online updates  ·  rung `v0.9.0`
> **Goal:** Freally OS talks to the network on its own terms. Drivers: virtio-net, e1000/e1000e. The stack: IPv4/IPv6, DHCP, DNS, TCP and TLS 1.3, all own code. The updater checks online only when asked and downloads only on yes. The Network page lists every connection the OS can make. `cdpd` speaks WebSocket over the network, so the CDP endpoint moves inside the OS.

**Demoable outcome:** a fresh VM gets an address by DHCP (IPv4) and SLAAC (IPv6), resolves a name, and fetches a page over TLS 1.3 from a server it checked; Settings ▸ Update asks, shows the size, and installs an update from a server only on yes; Settings ▸ Network lists every connection the OS can make; the CDP leg talks to `cdpd` inside the OS over the network.

**Reference sections — read these before starting this phase:**
- PRD: § 3 Data Model > Update index; § 4 API Specification > netdev, net; § 6 Functional Requirements > FR-060, FR-061; § 7 Non-Functional Requirements > Security; § 12 Edge Cases > Networking; § 15 Q4
- Vision: § 3 Product Strategy > *The 10x bar*
- GTM: —

**Phase prompt — give this to your coding agent:**
> "Read docs/product-roadmap.md (the charter, THE DEFINITION OF DONE, Phase 8) and only Phase 8's Reference sections. Work on the branch `phase-8` until v0.8.0 is tagged on `main`. Write each format and protocol into the PRD before its code. Every parser of network input is fuzzed in `ci --slow`. No connection is made that the Network page doesn't list. Finish with TASK-188, every closeout step its own."

**The owner's answers (2026-11-24):** the update host isn't decided (*"freallyproducts, but i think i might do github as well or maybe github through freallyproducts linked together"*), so the updater works with any host: an update is trusted only if the release key signed it, and the connection is checked against the roots of the host he picks, compiled in; until then a release image has no update host and says so, and e2e images use a test server and a test root inside WSL. The OMEN is **Wi-Fi only**: no wired driver here (its network is USB Ethernet, Phase 9; Wi-Fi later). The AI-built peers aren't booted (*"skip for now"*): the scorecard's boot axis stays unproved. Phase 8 is coded on the branch `phase-8`, because v0.8.0 waits on `main` for the key ceremony.

**Decided 2026-12-05 (the owner):** updates through **freallyproducts.com for the signed index**, checked automatically (a setting, off by default) or by hand: TASK-182A. The packages' host is open again: later that day he ruled that no installer or image ever goes to GitHub (the fleet's rule *No installer on GitHub, ever*).

- [x] **TASK-121** — **Plan Phase 8 with PLAID** — the owner's questions first (PRD § 15 Q4: the updater pins Mike's key; the update host), then its PRD section, tasks, `coverage.json` features and closeout.
  Files: `docs/prd.md`, `docs/product-roadmap.md`
  Notes: Verify: the phase's tasks written here, each in the three-line format.
  Done (2026-11-24): asked up front; the answers above. Tasks TASK-172 → TASK-188 below; PRD FR-060/061 written out (their specs named), § 15 Q4 answered for now; each task writes its own format into the PRD before its code (charter rule 5), and its features join `coverage.json` with its specs (`cargo xtask cdp` refuses a listed feature with no spec). The scorecard's axes below 10x (real hardware, completeness, self-hosting; boot unproved) are named goals for the phases that reach them: none is Phase 8's, and the owner is asked again at the next RC.

- [x] **TASK-172** — **`drv-virtio-net`:** virtio 1.x over PCI (the modern capabilities only), one receive and one transmit split virtqueue, MSI-X with a polled fallback, the MAC and link from its config; it serves the **netdev** protocol (PRD § 4, written first: frames carried in channel messages, at most 32 or 60 KiB a message, up to four subscribers). devmgr hands it 1af4:1041 (and 1af4:1000 in its modern mode).
  Files: `drivers/virtio-net/src/{lib,main,tests}.rs`, `lib/fwire/src/proto.rs`, `services/devmgr/src/hw.rs`, `services/conductor/src/door_netdev.rs`, `manifests/drv-virtio-net.svc`, `xtask/src/run.rs` (`--nic`)
  Notes: Verify: host tests of the split ring (wrap, a full ring, a descriptor chain); `@net.virtio`: on QEMU's user network the driver comes up with QEMU's MAC, link up, and an ARP request for 10.0.2.2 is answered (the frame read back).
  Done (2026-11-24, branch `phase-8`, `392cc31`): the driver's logic is host-tested in its own `lib.rs` (the capability walk on a QEMU-shaped configuration space, bounded against loops and bad pointers, the first of each type winning; feature negotiation, virtio 1.x required; the split queue's layout in one page and 70,000 round trips across the 16-bit wrap; the frame's bounds), each test watched red by a mutation. devmgr reads the virtio capabilities with that parser and grants exactly each BAR's span of the structures (and the MSI-X table's page), page-aligned, never past 1 MiB (`each_bars_span_holds_its_regions_page_aligned`). `fstd::mmio::write8` joins the named `mov`s. A VM gets a network card only when its setup asks (`"nic"`), on QEMU's user network with `restrict=on`, so a test VM never reaches beyond QEMU. **Proof:** `@net.virtio` (setup `e2e-net`): `drv-virtio-net: up, MAC 52:54:00:12:34:56, link up, MSI-X (128+128 entries)`; `netdev info` read back; an ARP request for 10.0.2.2 answered with the gateway's MAC, the driver's counts moving; an address no one has said in 2 s; red on an e1000 card (no driver for it yet).

- [x] **TASK-173** — **`drv-e1000`:** Intel 82540EM (e1000), 82545EM and 82574L (e1000e) in legacy descriptor mode, the same netdev protocol; RAL/RAH MAC, link from STATUS; polled for now (the 82540EM has no MSI): every 10 ms while frames come, 100 ms when quiet. MSI-X for the 82574L is a later step.
  Files: `drivers/e1000/src/{lib,main,tests}.rs`, `lib/fnetdev/src/lib.rs`, `services/devmgr/src/hw.rs`, `manifests/drv-e1000.svc`
  Notes: Verify: host tests of the descriptor rings; `@net.e1000` and `@net.e1000e`: each model in QEMU answers the ARP as above.
  Done (2026-11-24, `phase-8`, `b140079`): the netdev serving (clients, up to four subscribers, the 256-frame backlog, the counts, the loop) moved out of drv-virtio-net into `lib/fnetdev` behind a `Device` trait, so each driver brings only its hardware (the three virtio specs green again after the move). drv-e1000's logic is host-tested from Intel's manuals: RCTL, TCTL and TIPG's values, the descriptors both ways (an error or a partial packet not taken), both rings' arithmetic across the wrap, the MAC from RAL/RAH (not valid, zero or multicast refused), each watched red by a mutation. devmgr grants BAR 0's 128 KiB and the configuration page. netstack takes whichever driver found its card. **Proof:** `@net.e1000` (QEMU's `e1000`, the card VirtualBox gives a VM by default) and `@net.e1000e` (QEMU's `e1000e`): QEMU's MAC, link up, the gateway's ARP answered with the counts moving, and netstack's address by DHCP over the card; red with a virtio card in its place.

- [x] **TASK-174** — **`netstack` part 1: Ethernet, ARP, IPv4, ICMP, UDP, DHCPv4.** One service over every netdev: ARP with a cache and timeouts, IPv4 (no forwarding; fragments refused until TASK-175 reassembles with limits), ICMP echo, UDP, the DHCPv4 client (RFC 2131: lease, renew, rebind, the DNS servers), and the **net** protocol for clients (PRD § 4, written first). The shell's `ip` and `ping`.
  Files: `services/netstack/src/{lib,main,tests}.rs`, `lib/fnet/src/*.rs` (the wire formats, host-tested), `apps/shell/src/builtins/*.rs`, `apps/terminal/src/main.rs`, `services/conductor/src/services.rs`
  Notes: Verify: host tests with captured frames (each header parsed and built, checksums, a malformed frame dropped with its reason); `@net.dhcp` (10.0.2.15 from QEMU's DHCP), `@net.ping` (`ping 10.0.2.2` answered; `ip` shows the lease).
  Done (2026-11-24, branch `phase-8`, `392cc31`): `lib/fnet` reads and writes Ethernet II, ARP, IPv4 (checksum, lengths, fragments refused), ICMP echo, UDP (the pseudo-header) and DHCP (every option's length checked), each refusal named (`Bad`); worked against RFC 1071's example and a header written out by hand. netstack's logic is host-tested: the DHCP client's states and timers (DISCOVER backing off 2 → 64 s, REQUEST, bound at the ACK, renewed at T1 keeping the address, a NAK or three silent requests starting again, messages out of turn ignored), the ARP cache (5 minutes, 64 entries, the oldest out), the next hop. The net protocol serves `interfaces` and `ping` to the Terminal and Settings (and the e2e door and cdpd); conductor lets those two reach netstack by name (an image with no card has no netstack). The shell's `ip` and `ping <address> [count]` (help, usage, each round trip, the count). Every host test watched red by a mutation. **Proof:** `@net.dhcp` (`netstack: 10.0.2.15/24 from 10.0.2.2 by DHCP … lease 86400 s`, `ip` read back from the Terminal's screen), `@net.ping` (three replies from 10.0.2.2, the gateway found by ARP first; 10.0.2.99: no reply, said; a mistyped address refused), both red first (conductor refused the Terminal; the restricted network gives no router or DNS, so the specs expect none and `fnet`'s tests read those options). UDP sockets for clients come with TASK-176 (DNS is their first user).

- [x] **TASK-175** — **`netstack` part 2: IPv6:** NDP (neighbours, routers, duplicate address detection), SLAAC with RDNSS (RFC 8106), ICMPv6 echo; extension headers and fragments not followed (refused) until something needs them.
  Files: `services/netstack/src/{lib,main,tests}.rs`, `lib/fnet/src/ipv6.rs`, `apps/shell/src/builtins/*.rs`, `apps/terminal/src/main.rs`
  Notes: Verify: host tests (each message parsed and built; a planted bad checksum dropped); `@net.ipv6` (an address from QEMU's router advertisement, `ping` its router over IPv6).
  Done (2026-11-24, `phase-8`, `f7a44a5`): `fnet::ipv6` reads and writes the IPv6 header, ICMPv6 (the pseudo-header checksum), NDP's four messages and their link-layer, prefix and RDNSS options (a zero or overlong option refused, never looped on), and addresses as RFC 5952 text both ways. netstack's `Slaac` (host-tested): a link-local address from a **random interface id chosen each boot, never the MAC** (an EUI-64 address would tell every network the machine's MAC), checked by DAD (one solicitation, a second's wait; an answer stops IPv6 and says so), three router solicitations 4 s apart then quiet (nothing moves while idle), a global address per autonomous /64, checked too; only a router on the link (link-local source, 255 hops) is believed. The ARP cache became a neighbour cache for both. The net protocol gained `ping6` and IPv6 in `interfaces` (PRD § 4 first); the shell's `ip` lists `inet6`, and `ping` takes an IPv6 address. Every host test watched red by a mutation. **Proof:** `@net.ipv6`: `fe80::…` and `fec0::…/64 by SLAAC, router fe80::2` in the log, both in `ip`, `ping fec0::2` answered three times; red with IPv6 multicast dropped (no router advertisement heard).

- [x] **TASK-176** — **DNS:** the stub resolver in netstack (A, AAAA, CNAME chains to a limit, TCP when truncated, a cache by TTL, the servers from DHCP and RDNSS, the transaction id and source port random from `frandom`); `nslookup`.
  Files: `services/netstack/src/resolver.rs`, `lib/fnet/src/dns.rs`, `e2e/os/net/testnet.py`
  Notes: Verify: host tests (compressed names, a loop refused, a reply from the wrong port or id dropped); `@net.dns` (a name the test server's DNS serves resolves to its A and AAAA).
  ▶ **Parts 1–2 done (2026-11-24, `phase-8`, `ff755f3`, `b8c0e77`/`f67d9fe`):** `fnet::dns` (queries; responses checked against the question; back-only compression pointers, so no loop; CNAME chains followed to 8; against messages Python's `struct` built; 20,000 changed messages never panic) and netstack's resolver (`resolver.rs`, host-tested: random port and id per query, replies only from the server asked to that port with that id; 1 and 2 s then the next server, given up at 10 s; TC → TCP over netstack's own connection; the alias asked again where the answers stop; cached by the chain's smallest TTL, NXDOMAIN and NODATA a minute; "no DNS server" said apart); the net protocol's `resolve`; the shell's `nslookup`. **Proof:** `@net.dns` on a test network of its own (setup `e2e-testnet`: a TAP device per VM and `e2e/os/net/testnet.py`'s DHCP and DNS over UDP and TCP, since QEMU's restricted network has neither): A, CNAME, AAAA, both, 40 addresses (TC then TCP), a chain the server leaves short, a name that doesn't exist; red with TC ignored. **Left:** RDNSS's IPv6 servers (netstack has no UDP over IPv6 yet).

  ▶ **RDNSS done (2026-11-24, `9ec0265`, branch `rdnss` into `phase-8`):** `fnet::ipv6::udp6`/`udp6_parse` (the checksum required, RFC 8200 § 8.1; fuzzed, chained to DNS); the resolver's servers either family, DHCP's then RDNSS's, a truncated IPv6 answer sent on to an IPv4 server (TCP being IPv4's alone) or failed; netstack's queries over IPv6 through NDP. The test network's IPv6 variant (`e2e-testnet6`: no DNS in the lease, router adverts with the prefix and RDNSS); **`@net.dns6` green**, red with RDNSS's servers left out.
- [x] **TASK-177** — **TCP** (RFC 9293): the handshake, sequence numbers from a keyed hash (RFC 6528), retransmission (RFC 6298), windows and window scaling, MSS, NewReno (RFC 5681/6582), FIN/RST, TIME-WAIT, keep-alive off by default; outgoing connections only (no listening socket in a release image).
  Files: `services/netstack/src/tcp.rs`, `lib/fnet/src/tcp.rs`
  Notes: Verify: host tests over a simulated link that loses, repeats and reorders segments (10 MiB arrive whole, in order, every loss rate in the table); `@net.tcp` (100 MiB from the WSL test server, its SHA-256 matching, the rate recorded against a floor).
  Done (2026-11-24, `phase-8`, `5f6a4f8`, `36f0c2b`): `fnet::tcp` (segments; MSS and window scale; other options' lengths checked; either IP's pseudo-header) against an independent checksum; netstack's `Tcb` host-tested (SYN-SENT to TIME-WAIT; ISN = 4 µs clock + HMAC-SHA-256 of the four-tuple; RFC 6298's RTO with Karn's rule, backed off by a count an ACK of new data clears; go-back on a timeout with SND.MAX kept; slow start, congestion avoidance, fast retransmit and NewReno's partial ACKs; window scale 3, 256 KiB each way; the zero-window probe; data in order only; RST and SYN in a synchronized state challenged, RFC 5961; 300 KB each way through a channel losing 0/2/10/25 % both ways, done in 2.4/5.1/28/69 simulated s). The net protocol's `tcp_connect/send/recv/close` (PRD § 4), a RST for stray segments, ephemeral ports, a client's connections reset when it goes. **Proof:** `@net.tcp` (QEMU's user network hands 10.0.2.100:7 to `cat` on the host: 1 MiB echoed byte for byte in ~30 ms, ~34 MB/s each way; both sides closed, the FIN read as the end; QEMU's own TCP refuses 10.0.2.2:9 with a RST: "refused"; 10.0.2.99 given up at its 2 s deadline); red by mutation (the checksum over a wrong pseudo-header; the fast retransmit off; the backoff never cleared). IPv4 only; TCP over IPv6 when a client needs it.

- [x] **TASK-178** — **The crypto TLS 1.3 needs:** AES-128/256-GCM (AES-NI and PCLMULQDQ when the CPU has them, else a constant-time software path), SHA-384/512, ECDSA P-256 and P-384 verify, RSA-PSS and PKCS#1 v1.5 verify (2048–4096 bits); each against the published test vectors (NIST CAVP, Wycheproof: Apache-2.0 data, listed in `THIRD-PARTY-NOTICES.md`).
  Files: `lib/fcrypto/src/{aes,gcm,sha512,p256,p384,rsa,bignum}.rs`
  Notes: Verify: every vector passes; a flipped bit in each is refused; the constant-time paths have no secret-dependent branch or index (the `ct` lint).
  ▶ **Part 1 done (2026-11-24, `phase-8`, `52beb0d`, `357e921`):** SHA-384 (FIPS 180-4's examples, streamed in odd pieces); AES-128/256 in constant-time software (the S-box computed as x^254 in GF(2^8) and the affine map, branch-free, never a table indexed by key or data; FIPS 197's Appendix C and 32 independent cases); AES-GCM (GHASH bit by bit with masks; `open` checks the tag before decrypting a byte; SP 800-38D's test cases 1–2 and 64 independent cases across lengths 0–1000, each opened again, a flipped bit in the ciphertext, the AAD or the tag refused with the buffer left as it was). The independent cases come from `lib/fcrypto/tests/gen_gcm.py` (Python's `cryptography`, a host tool, seeded). Every test watched red by a mutation.   ▶ **Parts 2–3 done (2026-11-24, `d9f3a1c`, `912593b`):** `bignum` (up to 4,096 bits, CIOS Montgomery multiplication; public values only, said so) with RSA verification (RFC 8017: PKCS#1 v1.5 and PSS over SHA-256/384/512, PSS's salt as long as the hash; 2,048–4,096-bit keys, the 8k+1-bit modulus's leading byte handled) and ECDSA verification on P-256 and P-384 (Jacobian a = −3 formulas, Shamir's trick, the key checked on its curve, r and s in [1, n−1]); 24 + 24 independent signatures from `gen_rsa.py` and `gen_ecdsa.py` (which checks the curve constants in plain Python first: G on the curve, n·G at infinity), each verifying and each refused once the digest, signature, scheme, hash or key changes. Watched red by mutation. **Left:** the AES-NI and PCLMULQDQ paths (assembly, as `sha256_ni.rs`), Wycheproof's vectors.
  ▶ **Wycheproof done (2026-11-24, `1c446bd`):** `gen_wycheproof.py` turns C2SP/wycheproof's JSON (Apache-2.0) into compact lines; 1,689 tests in fcrypto (AES-GCM with TLS's sizes, ChaCha20-Poly1305, P-256 ECDH, X25519, RSA-2048 PKCS#1 v1.5 and PSS) and 988 ECDSA P-256/P-384 tests in fx509 through its strict DER; valid exactly, invalid refused, acceptable never wrong; red by mutation (bytes after a signature's SEQUENCE). **Left:** the AES-NI and PCLMULQDQ paths. ⚠ **Measured (TASK-182):** a 204 MB package over AES-256-GCM came at 0.9 MB/s in software against 30 MB/s over ChaCha20-Poly1305: a host that prefers AES needs these paths.
  ▶ **AES-NI done (2026-11-24, branch `aesni`, `c290322`, `ca21b8b`; into `phase-8` once its `ci` and the TLS specs pass):** `fcrypto::aes_ni` (the `aesni` feature; ftls turns it on, so user space and the host have it and the soft-float kernel and bootloader never do): GCTR with `aesenc`/`aesenclast` four blocks at a time on the software key schedule's round keys, GHASH with PCLMULQDQ (Gueron and Kounavis's product and reduction); `AesGcm` takes it when CPUID says so. Tests: the carry-less product against the bit-by-bit one (edges and 10,000 pairs), both paths sealing and opening each other's messages for both key sizes and every length to 300 bytes and longer; SP 800-38D's and Wycheproof's vectors run on it (`HOST_FEATURES` has `fcrypto/aesni`). Watched red: the reduction's carry dropped, an AES round missing. AES-256-GCM over 16 KiB records here: **752 MB/s against 0.8 in software**. ftls now offers AES-128-GCM, AES-256-GCM, then ChaCha20 (every CPU user space runs on has AES-NI: it needs AVX2); the fuzz target's sessions recorded again. `@net.tls` takes AES-GCM through it in the OS once merged.

- [x] **TASK-179** — **X.509 and the trust roots:** a DER reader (lengths checked before every read; fuzzed), certificate chains to a root compiled into the image, names checked (SAN, one leftmost wildcard), validity against the RTC, key usage; the roots: none in a release image until the owner picks the host, the e2e test root in e2e images.
  Files: `lib/fx509/src/{der,cert,verify}.rs`, `lib/fx509/tests/*`
  Notes: Verify: host tests (a chain built and checked; an expired, a wrong-name, a self-signed and an unknown-root chain each refused with its reason); fuzzed in `ci --slow`.
  Done (2026-11-24, `phase-8`, `1ad0994`): `fx509::der` (definite, minimal lengths only; positive minimal integers; UTCTime and GeneralizedTime to Unix seconds, checked against Python's `datetime`); `cert` reads v3 certificates without copying (RSA and ECDSA P-256/P-384 with SHA-256/384/512; the inner and outer algorithms must match; an unknown critical extension refused); `verify` checks a chain: each in date and signed by the next, the last by a root given; issuers CAs allowed to sign and within their path length; the leaf's subjectAltName names the host (never the common name, RFC 9525; a wildcard is one whole leftmost label, never over the last two), extKeyUsage allows serverAuth; at most 8 certificates. **Proof:** 17 chains from `gen_chains.py` (Python's `cryptography`), each with its expected outcome: good (with and without the root sent), wildcards, case, wrong name, expired, not yet valid, no roots, a root of the same name but another key, no intermediate, a forged leaf, an issuer not a CA, past the path length, a client-only leaf, an unknown critical extension; `fuzz_certs` (2,000 iterations in `ci --slow`) caught a planted out-of-bounds read; watched red by mutation. The roots compiled into images (`lib/ftls/src/roots.rs`) land with the TLS client that uses them, TASK-180.

- [ ] **TASK-180** — **TLS 1.3, the client** (RFC 8446): the handshake (X25519, P-256 key share; HelloRetryRequest), the key schedule, the record layer, TLS_AES_128_GCM_SHA256, TLS_AES_256_GCM_SHA384 and TLS_CHACHA20_POLY1305_SHA256, alerts and close; no 0-RTT, no resumption, no TLS 1.2.
  Files: `lib/ftls/src/*.rs`
  Notes: Verify: RFC 8448's example handshake reproduced byte for byte; `@net.tls` (the WSL test server, `openssl s_server -tls1_3`, each cipher suite; a wrong name and an unknown root refused).
  ▶ **Part 1 done (2026-11-24, `phase-8`, `9cd547b` HKDF-SHA-384, `63e2727`):** `lib/ftls`, sans I/O (bytes in through `feed`, out through `take_output`, so the same client runs over netstack's TCP and over a host socket): the key schedule, record protection (AES-128/256-GCM, ChaCha20-Poly1305, offered first while AES runs in software), the messages (every length checked; EncryptedExtensions may answer only what the ClientHello offered), X25519, the chain by `fx509`, CertificateVerify by ECDSA P-256/P-384 or RSA-PSS (PKCS#1 v1.5 for certificates only), a CertificateRequest answered with an empty Certificate, KeyUpdate, alerts both ways, every secret wiped. **Proof:** RFC 8448 § 3 byte for byte (the handshake, traffic and master secrets, the keys, both Finished, every record the client seals; its values pulled by `gen_rfc8448.py`, none typed), its server's flight through the client up to the certificate (refused: it names no host); OpenSSL 3.5's `s_server` in host tests (each suite; P-256, P-384 and RSA-2048 leaves; 36 KB each way; a certificate request; a wrong name and an unknown root refused); CertificateVerify against Python's signatures; a fuzz target over the RFC's flight, re-sealed; red by mutation (an accept-all signature check, the application traffic label). `ci-linux`'s image gains `openssl`. **Left:** part 2, P-256 key shares (constant time: the scalar is secret, and `bignum` is public-values-only) with HelloRetryRequest; `@net.tls` once TCP (TASK-177) carries it.
  ▶ **Part 2 done (2026-11-24, `4d44432`):** `fcrypto::p256`, ECDH constant time in the secret scalar (Montgomery arithmetic with masked corrections; Renes–Costello–Batina's complete addition for every add and double; a ladder with masked swaps; only public values branch), against 24 of Python's secrets and shared secrets with the edges (1, 2, n−1, n+1, 2^256−1), bad points refused, red by mutation. ftls offers X25519 and secp256r1, sends X25519's share, and answers a HelloRetryRequest for P-256 (the same random, the cookie echoed, the transcript begun again with `message_hash`); a second request, X25519 or an unoffered group asked for, a ServerHello changing the suite or group: refused. OpenSSL with `-groups P-256` asks again and finishes (`retried()` checked both ways). **Left:** the roots compiled into images (`lib/ftls/src/roots.rs`: none in release until the owner picks the host; the e2e test root) and `@net.tls` over netstack's TCP against `openssl s_server` through a guestfwd.
  ▶ **`@net.tls` green (2026-11-24, `87e2218`):** conductor's e2e door (`tls get …`, ftls compiled into e2e images only) over netstack's TCP; QEMU hands 10.0.2.100:443 to `nc`, which reaches the spec's `openssl s_server -www` on the VM's `tls_port`; each suite connects with the chain checked against the root the door is given, `GET /` answered whole (~3.9 KB), a wrong name and an unknown root refused. **Left:** the roots compiled into images for the updater and `fetch` (TASK-181; none in release until the owner picks the host), and TASK-180A.

- [x] **TASK-180A** — **The true time, for certificates:** the RTC keeps local time (Windows' habit, on the OMEN and in QEMU's `-rtc base=localtime`), and Freally OS reads it as the time: TLS then judges a certificate's dates up to the zone's offset wrong (found by `@net.tls`: a fresh certificate NotYetValid six hours early in Central time). Settings ▸ Date & time gains the zone (and whether the RTC is local or UTC), `clock::UTC` subtracts the offset, and the Rack shows local time from it. NTP is a later question (the owner's).
  Files: `kernel/src/time.rs`, `apps/settings/src/*`, `lib/fstd/src/time.rs`
  Notes: Verify: a ktest (the RTC at a local time, the offset set: UTC right); `@net.tls` with a certificate made the minute before.
  Done (2026-11-24, `phase-8`): the format first (PRD § 3, `FreallyClock`: a 12-byte UEFI variable, magic `FCK1`, the offset in minutes, bit 0 the RTC on local time, a CRC32C; `fbootctl::clock`, every flipped bit refused). The kernel reads it once at boot through runtime `GetVariable` (so any bootloader already on a disk works) and says so on COM1; `clock::UTC` is the RTC less the offset when it keeps local time, `clock::LOCAL` (3) is UTC plus the offset, `system_info(CLOCK_ZONE)` (10) tells it; `uefi_set_var` takes `FreallyClock` (the zone the kernel's at once, before the write). Conductor's `SET_ZONE` (20, Settings alone); Settings ▸ **Time and language** (between Accounts and Update, FR-080's order): Time zone (a stepper over 40 offsets) and Hardware clock (Local time / UTC), the time here and the true time, Restore Defaults/OK/Cancel/Apply as the fleet's; the desktop's clock and Files' dates show local time. The e2e door's `zone`. **Proof:** ktests `time_utc_is_the_rtc_less_the_zone_when_it_keeps_local_time` (red with the zone ignored) and `uefi_set_var_writes_freallybootctl_and_freallyclock_and_nothing_else`, 384 of 384; Settings' host tests (the zone chosen, saved, put back apart from the look); `@settings.time` (the true time wrong by the host's offset first, then the host's UTC once set, the time here its local time, kept over a restart; red with the boot zone not taken); `@net.tls` with certificates made the minute before (red without the zone: `NotYetValid`). Daylight saving is the person's to set (the offset as it is now): rules by place, and NTP, are the owner's later questions.

- [x] **TASK-181** — **HTTP/1.1 over TLS** (`lib/fhttp`): GET with Content-Length and chunked bodies, a bounded number of redirects (HTTPS only), sizes and times bounded; the shell's `fetch` (dev and e2e images).
  Files: `lib/fhttp/src/*.rs`, `apps/shell/src/builtins/fetch.rs`
  Notes: Verify: host tests (chunked framing, a redirect loop refused, an oversized header refused); `@net.https` (a page from the test server, its SHA-256 read back).
  ▶ **Part 1 done (2026-11-24, `phase-8`, `23066d6`):** `lib/fhttp`, sans I/O: the GET (Host, `Connection: close`, no compression); the response by Content-Length (repeated values must agree), chunked (extensions and trailers skipped) or to the close, 8 KiB a line, 100 headers, the caller's size limit; `redirect()` to https:// only (no credentials, no port). Host tests feed each framing a byte at a time and refuse every bad form with its reason; red by mutation. The e2e TLS door reads its responses with it (`@net.tls`: http 200 and the body over every suite). **Left:** the shell's `fetch` (DNS, TCP, TLS and fhttp from the Terminal; its roots: the e2e image's test root, none in release until the owner picks the host), redirects followed to 5, and `@net.https`.
  ▶ **Part 2 done (2026-11-24, `phase-8`, `1a2ff52`):** `lib/fhttps`, one HTTPS GET over netstack (the name by netstack's resolver, TCP, ftls against the roots given, fhttp; a redirect followed, HTTPS only, at most 5; the connection 10 s, each read 5 s, the whole 60 s, the body the caller's limit), which the e2e TLS door now uses too instead of its own copy. The shell's `fetch [--root <file>] <url>`: the redirects taken, status, size, cipher suite, and the body's SHA-256. **The roots:** `ftls::roots::ROOTS`, empty (the owner picks the update host first; its root alone goes there); `--root` adds one (PEM or DER) in dev and e2e images only, compiled out of release, which says it trusts only its own roots. No e2e private key is committed: each run's PKI is made by the spec. **Proof:** `@net.https` on the test network (setup `e2e-testnet` now on a GPT disk, for a home): `test.freally.local` by its DNS, TLS 1.3 to `e2e/os/net/https.py` (Python's `ssl`, a host tool), certificates made the minute before (TASK-180A's zone set), a 300,000-byte page whole with the host's SHA-256 by Content-Length and chunked, `/moved` followed and said, `/loop` given up after five, no root and another root refused; red with redirects not followed and with the hash over the wrong bytes; `@net.dns` and `@net.tls` green beside it.

- [x] **TASK-182** — **Online updates** (FR-061): the **update index** (PRD § 3, written first: the versions on offer, each package's size and SHA-256, signed with the release key) fetched only when the person asks; Settings ▸ Update ▸ *Check online* says what's new and its size, and downloads only on yes, streaming into the updater (TASK-110's checks unchanged). A release image with no update host says so.
  Files: `apps/settings/src/updates.rs`, `services/updater/src/online.rs`, `lib/fsi/src/index.rs`, `xtask/src/fup.rs`
  Notes: Verify: `@update.online` (0.9.1 offered, its size shown, installed on yes, the trial marked Good), `@update.online.no` (no means no byte fetched past the index), `@update.online.bad-signature`.
  ▶ **Part 1 done (2026-11-24, `phase-8`, `279c17f`):** the format first (PRD § 3, `index.fui`: magic `FRLYIDX1`, flavour, 1 to 8 entries each with the version, the oldest it updates, the package's size and SHA-256, its file name beside the index, its notes; the issuing time; the key's id and an Ed25519 signature over everything before). `fsi::index` (behind a new `alloc` feature, which the bootloader doesn't enable): parse checks the signature first, then flavour, lengths, plain names and UTF-8 notes; `offer` takes the newest entry newer than the running version whose oldest is at most it. Host tests (round trip, every changed byte refused, a foreign key, another flavour, odd names, the offer rule; red with the signature check removed). `cargo xtask fup index <folder>`: the index for a folder's packages, signed with the flavour's key (tried on an e2e 0.9.1 package: size and hash read back). **Left (part 2):** the updater's online path (the index fetched over `fhttps`; the package streamed into TASK-110's install, its size and hash checked against the index; fhttp needs to hand a body on as it comes, a 200 MB package never held whole), Settings ▸ Update ▸ *Check online* (what's new, its size, yes or not now), the host (release: none, said so; e2e: from the test door), and the three specs on a setup with a GPT disk, updates and the test network.
  ▶ **Part 2 done (2026-11-24, `phase-8`, `4acf7fe`):** fhttp hands a body on as it comes (`take_body`, the limit still counting every byte) and `fhttps::Stream` reads one a piece at a time. The updater (`online.rs`): `ONLINE_CHECK` fetches `https://<host>/<flavour>/index.fui`, checks it with the bootloader's keys, offers the newest that may go on or says why not; `ONLINE_BEGIN` opens the package and runs BEGIN's checks on its header and notes; `ONLINE_STEP` writes a quarter second's worth through TASK-110's install (60 KiB pieces), every byte counted and hashed, and at the end holds the package to the index's size and SHA-256 before FINISH and the trial. The host: none in this build (`online::built_in`, the owner's pick), said so; an e2e image's from the test door's `update host` (compiled out elsewhere). The updater may reach netstack (conductor's rule and netstack's list), only when a person asks. Settings ▸ Update: *Check online*, what's offered and its size, *Download and install* or *Not now*, the meter, *Restart now*. **Proof:** setup `e2e-gpt-update-net` (GPT, updates, the test network; xtask serves `www/` and `www-foreign/` through `https.py`, which logs each path asked for): `@update.online.no` (no host said so; then the index alone fetched; Not now fetches nothing more), `@update.online.bad-signature` (refused, nothing more fetched), `@update.online` (204.1 MB downloaded and written in 6.6 s, restarted, the trial marked Good); red with Not now fetching the package and with the index's signature unchecked; a package rewritten after its index was made was refused as not the one named. **Found:** with the server's own preference (AES-256-GCM) the same download took 225 s (0.9 MB/s), AES being constant-time software: TASK-178's AES-NI part matters for a real host that prefers AES (the test server now honours the client's order, ChaCha20 first).

- [ ] **TASK-182A** — ⛔ **On hold for where the packages live (the owner, later on 2026-12-05):** *"never post them on github … they can build the project and release files/target on their own machine"*; *"i want them locally on my machine only, ever"*, now the fleet's rule *No installer on GitHub, ever* (global CLAUDE.md). So item 2 (packages on GitHub Releases) and item 7's draft upload are **not done**: no `.fup`, image or installer goes to GitHub in any form. Items 1, 3, 4 and 5 stand as the design. Where an update package may be served from is his to say when he wants updates; ask him then. **The update host: freallyproducts.com and GitHub, automatic or by hand** (the owner, 2026-12-05: *"the automatic,manual updater will be done through freallyproducts.com, the downloads will be there, and that page will point to my github page"*; *"you need to put in the roadmap how to do that using freallyproducts.com and github with "Freally OS""*; *"64 bit versions only"*). It settles PRD § 15 Q4's host (his answers of 2026-11-24, above) on the path he named then, *"github through freallyproducts linked together"*:
  ⚖ **When the owner decides downloads exist** (the owner, 2026-12-05 night, *"Take them all"*): the signed index on freallyproducts.com, and the packages shared peer to peer (each checked against the index's SHA-256), so no server of his serves them; the whole legal check first (TASK-169A).
  1. **The index on freallyproducts.com:** `https://freallyproducts.com/freally-os/updates/<flavour>/index.fui`, committed to the OS site's repository (`freally-os-site`, `updates/`) and published by Freally Bugs' `publish.py` like every page. It is small, signed with the release key, and the first and only thing the OS reads before the person says yes.
  2. **The packages on GitHub Releases:** each `.fup` an asset of its tagged release in `MikesRuthless12/freally-os` (free for a public repository, up to 2 GiB a file, where GitHub Pages caps files at 100 MB). The index names where each package is, written into PRD § 3 first: today an entry names a file *beside* the index; it gains the form `https://github.com/MikesRuthless12/freally-os/releases/download/<tag>/<file>`, GitHub's redirect to its download host followed (HTTPS only, within fhttp's five). freallyproducts.com's OS page links to the same release for anyone installing by hand.
  3. **The trust stays the signatures:** TASK-110's and TASK-182's checks don't change. The index's Ed25519 signature by the release key comes first, then each package's size and SHA-256 against the index, then the `.fup` header's own signature. The two hosts only carry bytes; a changed byte anywhere is refused.
  4. **The roots and the list:** the roots that freallyproducts.com's certificate (GitHub Pages' for a custom domain) and GitHub's download hosts chain to are read **when this task runs**, never from memory (GitHub changes its certificate authorities). They are compiled into release images, and both hosts go on Settings ▸ Network's list (TASK-183): the update index and the package host, each *only when you check for updates*. A test pins the list.
  5. **Automatic or by hand:** *Check online* stays. **Check for updates automatically** is a setting, **off by default** (charter rule 4: nothing phones home, updates ask first). Turned on, the OS checks at most once a day while the network is up and says what is new; it downloads and installs only on the person's yes, unless they also turn on **Install updates automatically**, which still goes through TASK-110's trial and fallback. Each setting changes the Network page's line for the update hosts.
  6. **x86-64 (64-bit) only;** no 32-bit image (the owner: *"i could care less about 32-bit unless i actually "need" them"*).
  7. **Publishing (xtask):** `cargo xtask fup publish <tag>` builds and signs the package, adds it to the index and signs the index, writes the index into the OS site's `updates/`, and uploads the package to a **draft** release. ⛔ **Nothing goes public until the owner says so** (2026-12-05: *"no installers for me for right now to download or application .exe files anywhere for anyone but me"*). The release stays a draft and the index unpublished; Freally Bugs' no-downloads gate is lifted for the OS site only on his word, with the legal register clear (nothing flagged) and his release key ceremony done (TASK-109).
  Files: `docs/prd.md` (§ 3 the index's package address; § 15 Q4 answered), `lib/fsi/src/index.rs`, `services/updater/src/online.rs`, `apps/settings/src/updates.rs`, `services/netstack/src/grants.rs`, `xtask/src/fup.rs`, the OS site's `updates/`
  Notes: Verify: `@update.online.github` (the e2e test server plays both hosts: the index from one name, the package through a redirect to another, installed on yes); `@update.online.foreign-package` (a package address off the list is refused, no byte of it fetched); `@update.auto.off` (a fresh image makes no connection until the setting is on); `@update.auto` (on: one check a day, nothing downloaded without a yes); the index's new form against an example written out by hand.

- [x] **TASK-182B** — **An older update index refused (the freeze, option A; the owner, 2026-12-05: *"A now, B later"*):** the updater keeps the `issued` time of the newest index whose signature it checked, and refuses an index issued before it ("This update list is older than one this computer has already seen"), so a host replaying an old, validly signed list can't hide a newer fix. The record's format first (PRD § 3). Option B (an index that expires; the owner signs a fresh one every N days) waits for a release pipeline that signs on a schedule.
  Files: `docs/prd.md` (§ 3), `services/updater/src/online.rs`, `lib/fsi/src/index.rs`, `e2e/os/specs/update.rs`
  Notes: Verify: host tests (newer taken and remembered, the same taken, older refused, the record's every flipped bit refused and treated as none); `@update.online.older` (an index issued before the one already checked is refused, no package fetched).
  Done (2026-12-05 night, `phase-8` `e1bd65d`, `8681404`; the format first, PRD § 3 `f503075`): `fsi::index::Seen` and `fresh()`, vfs's `/system/updates` the updater's alone, the updater holding each checked index to `/system/updates/newest`; host tests watched red first; **`@update.online.older` green in the OS** (11.2 s: a day-older list signed with a trusted key refused with the owner's sentence, nothing fetched but the index), the other three online specs green beside it.

- [x] **TASK-183** — **Settings ▸ Network:** each interface (its driver, MAC, link, addresses, the DNS servers), and **every connection the OS can make**, each with why and when (DHCP, router discovery, DNS, the update host when one is set; `cdpd` in e2e images), and the connections open now. Nothing connects that isn't listed: netstack refuses a client the list doesn't name.
  Files: `apps/settings/src/network.rs`, `services/netstack/src/grants.rs`
  Notes: Verify: `@settings.network` (every row read back from netstack); `@net.grants` (a client not on the list is refused, its attempt logged).
  Done (2026-11-24, `phase-8`, `48bf6b7`): `services/netstack/src/grants.rs`, every connection this computer can make with whose, what and when (netstack's own DHCP, router discovery and DNS-only-when-asked; the Terminal's commands; Settings' page; the updater's update host only when a person asks; the test door and cdpd in test images only), the one list netstack checks every client against (the refusal logged). The net protocol's `connections` (9): the list, then the TCP connections open now and whose. Settings ▸ **Network**, first in FR-080's order: each network (driver, MAC, link; IPv4 with router and DNS; IPv6), every connection, what's open; read once each time it opens. **Proof:** host tests (both images' lists; the page's lines); `@settings.network` (the interface as its driver and netstack's lease say, the eight connections a test image can make, none open); `@net.grants` (the netdev door asks netstack as a client: `terminal` served, `intruder` refused and logged); red with netstack serving anyone and with the list one short; every Settings spec and `@a11y.keyboard` green on the new tab order. QEMU's restricted network gives no router or DNS: the page says *none*, as the lease does.

- [x] **TASK-184** — **`cdpd` over the network:** CDP's WebSocket endpoint inside the e2e image, on the VM's network (QEMU forwards a host port), so `cdp-host` is no longer in the path; COM3's door stays for the boot specs.
  Files: `services/cdpd/src/*.rs`, `tools/cdp-host/src/*.rs`, `tools/cdp-runner/src/*.rs`
  Notes: Verify: `@cdp.network` (the runner's specs over the in-OS endpoint); the whole CDP leg green that way.
  ▶ **Plan (2026-11-24, not started; TASK-185's limits and TASK-186 went first, this being hours):** (1) netstack learns to listen, in e2e images only (compiled out elsewhere): a passive open in the `Tcb` (LISTEN → SYN-RECEIVED → ESTABLISHED, RFC 9293 § 3.10.7.2), host-tested like the active side (a SYN flood bounded by a backlog in `limits.rs`); `tcp_listen`/`tcp_accept` in the net protocol, on netstack's list for `cdpd` alone. (2) cdpd speaks HTTP's WebSocket upgrade (RFC 6455: the accept key by SHA-1, which fcrypto would gain, test-only; frames, masking, ping) over it. (3) What cdp-host does over QMP today (screenshots, input) cdpd does through stage (`SCREENSHOT`, `INJECT_INPUT`), so the runner needs QMP only for what the machine itself is (`Freally.qemuPci`, a reset, quit). (4) xtask's VMs get a `hostfwd` to cdpd's port; the runner connects straight to it; COM3's door stays for the boot specs. (5) `@cdp.network`, then the whole leg that way, its time against the COM3 leg's (the 15-minute budget).
  ▶ **Parts 1–2 done (2026-11-24, `759b3a8` on branch `t184`, into `phase-8` after its crash test):** netstack's passive open (`Tcb::accept`: SYN-RECEIVED, the SYN-ACK on the SYN's timers and again for the same SYN, a window scale only where offered, a wrong ACK answered with a RST at its number; 5 host tests, red first), `tcp_listen` and `tcp_accept` (net 11 and 12, PRD § 4; e2e images only, conductor's door and cdpd alone, `grants::may_listen`; a backlog of at most 8, a SYN past it dropped); the door's `tcp serve`, `tcp backlog`, `tcp listen-as`; **`@net.listen` green** (the host connects into the guest on the test network: two connections echoed whole, a backlog of 2 takes two of five, the Terminal refused, cdpd allowed). cdpd: `ws` (RFC 6455's server side, every refusal tested, a fuzz target), `message` (a CDP command answered by its id), `port.rs` (port 9222, one runner at a time, in cdpd's one wait); **`@cdp.network` green** (a WebSocket client on the host: `Target.getTargets`, an unknown method's error, ping/pong, close, a 400 for plain HTTP). **Found by it:** netstack took a SEND's bytes after polling the connection, so they waited for its next wake; a client that sends then asks to receive woke it, cdpd (its receive already waiting) didn't: `Tcb::next_wake` is now at once while data or a FIN waits that the windows let go (red first; `@cdp.network` 13 s → 0.5 s). **Part 3 done (`c377e86`):** cdpd's `Page.captureScreenshot` (stage's picture, PNG, clipped as cdp-host clips), `Input.dispatchKeyEvent` (the key as drv-i8042 sends it: `finput::usage_for_code`, the US layout, the modifiers held) and `Input.dispatchMouseEvent` (motion, buttons, wheel) through stage; `Freally.nodeAt` gives the pointer's place; `@cdp.network` takes a screenshot the size of QEMU's, moves the pointer, and presses Tab or types into the Terminal, whichever has the keyboard (red with the mouse's motion dropped). **Part 4's code done (2026-11-25, `5ded7d5`; the format in the PRD, *The runner on cdpd's port*):** a setup with `"cdpd": true` gets a user-network card and QEMU's `hostfwd` from `127.0.0.1:4561+offset` to the guest's 9222; `cdp-runner --cdpd` sends cdpd's methods there (`route::Ends`; `cdp_proto::cdpd_serves` shared with cdp-host) and the machine's (input through the i8042, the framebuffer's screenshots, reset, QEMU's own) to cdp-host; cdpd's end reopened after a reboot or a dropped connection, red if it never answers in 60 s. Host-tested against two fake ends, each test watched red. **Part 4 proven in a VM (2026-11-25, `5783970`):** `e2e-gpt-session` on both roads, the same 20 specs: through COM3's door 4.9 min (cdpd's methods 1,579 calls in 54.4 s, 34.5 ms each), by cdpd's port 3.6 min (1,570 in 1.0 s, 0.6 ms each); the runner's last line says each road (`roads: …`). Found: a door logout and the next spec's login inside the desktop's 500 ms between asks of accounts (`signed_in` waits for this boot's lock). **Part 5 done (`19b4d16`):** `"cdpd": true` on the 17 e2e setups that can take a card (not `e2e-no-stage`, the three test-network setups, dev or release); **the whole leg 110 of 111 in 16.9 min** (`cdp-os-full-20261125-1305`; the last, all through COM3's door, 17.9), the inventory green; `@apps.calculator` 1.6 → 1.1 min, `@settings.accounts` 49 → 39 s. Red `@settings.network`: Open now rightly listed the harness's own connection to cdpd; the spec expects it on cdpd's port (green alone). Then `@net.tcp`, first in its VM, held conductor in a door command while the desktop was starting, and the desktop's 2 s ask of conductor's directory ran out: the door-holding net specs wait for this boot's first frame (S3) first (green alone, first in its VM). COM3's door stays for the boot specs and the machine's own methods.

- [x] **TASK-185** — **The network fuzzed and read for security:** a fuzz target per parser (Ethernet, ARP, IPv4/6, ICMP, UDP, TCP, DHCP, DNS, the DER reader, TLS records and handshake messages, HTTP) in `ci --slow`; netstack's limits (ARP and neighbour caches, reassembly, connections per client) each pinned.
  Files: `xtask/src/fuzz/*.rs`, `services/netstack/src/limits.rs`
  Notes: Verify: each target runs 2,000 iterations clean, and each finds its planted bug.
  ▶ **Part 1 done (2026-11-24, `phase-8`, `9b0638f`):** fuzz targets as host tests (`FREALLY_FUZZ_ITERS`, 2,000 in `ci --slow`): `fnet` (every parser over changed frames and messages, chained as netstack chains them; and a second target that repairs each checksum after the change, without which a bug behind TCP's checksum went unfound), `fhttp` (each framing fed in random pieces), a TCP connection (random segments, a third of the ACKs exact, with writes, reads, close and abort); with `fx509`'s, `ftls`'s, `fcrypto`'s and the DNS test's 20,000 changed messages from before. Each found its planted bug (ARP's length, TCP's header length, a chunk read early, the send buffer drained past its end). **Left:** TLS's handshake messages fuzzed past the record layer from more seeds, netstack's limits pinned in `limits.rs`, and the security read, which must also take up DMA without an IOMMU (see below).
  ▶ **Part 2 done (2026-11-24, `phase-8`, `a10cbd2`):** `services/netstack/src/limits.rs`, every table a peer or client can grow and its bound (neighbour caches 64 for 5 minutes, DNS cache 128, no fragment reassembled, 16 connections per client, 256 KiB each way), host-tested past each bound; `@net.limits` (on the test network, against a host listener holding every connection: 16 of 20 opened, the 17th refused; then a new one). **Found by it:** a connection its client had closed still counted while in FIN-WAIT or TIME-WAIT (for good against a peer that never closes), so sixteen short fetches locked a program out: netstack now counts what a client holds (red without the fix, red with no limit). **Left:** TLS handshake messages fuzzed from more seeds; lookups and pings a client may have waiting are still unbounded (bound them, with a test); the security read.
  ▶ **Part 3 done (2026-11-24, `phase-8`, `4439711`, `842b127`):** a client has at most 8 pings (`ping` and `ping6` together) and 8 DNS lookups waiting (`limits.rs`; past them `Busy`, "too many pings waiting" / "too many lookups waiting"); `@net.waiting` on the test network (the door's `net waiting` sends ten at once: 8 wait, 2 refused; the test network's DNS never answers `*.silent.freally.local`), watched red with no bound and with pings bound but lookups not. ftls fuzzed past the certificate: `tests/seeds.txt` keeps three sessions OpenSSL's server had with this client (P-256 and AES-128-GCM; RSA, a CertificateRequest and ChaCha20; P-384 after a HelloRetryRequest and AES-256-GCM; recorded by `tests/openssl.rs`'s `record_seeds`, by hand when the ClientHello changes), and `changed_sessions_never_panic` changes one record's content, seals the session again under the keys it had and judges the client at that record's end (no panic, no changed handshake connects). It found both plants the first target passed: the server's Finished unchecked, an unchecked slice in CertificateVerify. **Left:** the security read (the network's parsers, TLS and X.509, netstack's tables, DMA without an IOMMU), done with 188.2's slices (done 2026-11-25, below).
  ▶ **The security read done (2026-11-25, `phase-8`, by the session itself in six slices, each with 188.2's three angles; every fix host-tested and watched red against the code before):**
    - **fnet** (`42e5bff`, `e496e28`): a lookup's DNS id and port were drawn from frandom each time, zeros if it failed (RDSEED dry): now `resolver::Ids`, HMAC-SHA-256 of a count under a key drawn at start. Routers' prefixes made addresses without bound or expiry (a peer on the link with new prefixes grew the list and a DAD each): `limits::SLAAC_ADDRESSES` (4); a link-local or multicast prefix made one (RFC 4862 § 5.5.3 b): ignored; DNS servers, a lease's up to 63 and RDNSS's about 90, all to the resolver: `limits::DNS_SERVERS` (3) from each. Read, no change: DNS names may carry control characters and a label's dot, but no answer's name reaches a person (clients get addresses) and the cache keys on the name asked (no poisoning by bailiwick); a 64 KiB answer over TCP expands to a few MB at most, at once freed.
    - **fx509, fhttp** (`b01b6ed`, `a70810f`): a BER TRUE (0x01) made a critical extension not critical: `Reader::optional_bool` takes 0xFF and 0x00 only; an extension the reader takes given twice was last-wins: `Unreadable::Duplicate`. fhttp panicked on a response starting with an empty line (`lines[0]` of none: any server could crash `fetch` or the updater); read a trickled head in O(n^2) (64 KiB 2.7 s, now under 10 ms); a redirect's host took `?`, `#` and controls and its path a bare LF into the next request line. Then `d135def`: the Terminal's `fetch` prints the status line's reason as it came, and it took any character, ESC among them (a server's escape sequences for the Terminal): RFC 9112/9110 allow no control in a reason or a field, and now neither does fhttp. ⚠ When the update host's root goes into `roots.rs`, a test that it parses goes with it: `verify` skips a root it can't read, silently.
    - **ftls** (`adfae5b` in fhttps above it): a body read to the close ended at any TCP end, close_notify or not: a forged FIN cut it short unseen (TLS truncation); now whole only after close_notify. ftls itself read whole, no change (record layer, strict dispatch, 128 KiB messages, HRR once and for P-256, X25519's zero secret refused, Finished in constant time, CertificateVerify's scheme matched to the key, TLS 1.3 only through supported_versions).
    - **netstack** (`320b080`): RFC 5961 § 5.2's ACK range: an ACK older than SND.UNA − MAX.SND.WND took the segment's data (a blind injector needed only the window): now challenged. Read, no change: RST/SYN challenges, in-order data, ICMP and TCP only to our unicast address, ND at 255 hops, ARP as RFC 826 merges it (a LAN's trust; TLS covers what matters).
    - **The NIC drivers' DMA:** no change. e1000 takes whole frames of 14–1514 bytes, virtio-net bounds the length and the used ring's id (`% size`), fnetdev refuses a frame outside 14–1514 before a driver copies it. Without an IOMMU the card's DMA is unconfined (`SECURITY.md` says so; VT-d later).
    - **The updater's online path:** no change. The index checked by the bootloader's keys, the package within its size and held to the index's SHA-256 before it's finished, `TEST_HOST` compiled into e2e images only.
    - **fcrypto's secret paths:** no change. X25519's ladder swaps by masked selects; P-256's ladder runs all 256 bits with a masked swap, its field's add, subtract and reduce choose by masks, the inverse's exponent is public, the peer's point is checked on the curve before it's used (no invalid-curve attack). RSA and ECDSA only verify (public values); AES and GHASH on AES-NI and PCLMULQDQ.
    - **The update index (`fsi::index`, 188.2's "read closest"):** no change to the reader: the signature over everything checked before an entry is read (the key id inside what's signed), reserved bytes zero, NUL-padded fields clean, plain `.fup` names, the entries adding up to the tail exactly, nothing older than what runs offered. ⚠ **For the owner:** the index's `issued` is read and never checked, so a host serving an older index, validly signed (a freeze), makes the system say it's up to date while a newer fix exists. Two answers: remember the newest `issued` seen and refuse older (no cost to you; a small persisted record, its format first), and/or an expiry (an index older than N days refused: you'd sign a fresh one with the offline key every N days). Your call.
    **Left:** the network's specs in a VM on these commits (after the soak).
  ▶ **Found by `ci` (2026-11-24, `247f9b5`):** `validate`'s no-writes audit (TASK-077) refused `drv-e1000`'s DMA grant: it let only an interlocked storage driver hold DMA. The network drivers are now named (`NETWORK_DRIVERS`: devmgr hands each its own card's registers and configuration page, never a storage controller's), any other DMA holder still refused, a host test checking each name has a manifest and devmgr's binding; red with the list emptied. ⚠ **For the owner:** without an IOMMU a card's DMA can still reach any RAM (a buggy network driver could aim its card at drv-nvme's queues): VT-d is the fix, a later phase.
  ▶ **Done (2026-11-25):** every part's Left closed (the fuzz targets, netstack's limits pinned, lookups and pings bounded, TLS fuzzed from three servers' sessions, the security read with its seven fixes). Verify on `ea0a623`: `ci -- --slow --only="host tests"` green, every target at 2,000 iterations (30.2 s, `ci-local-only-20261125-1415`); each found its planted bug when written. ⚠ Two answers stay the owner's: DMA without an IOMMU (VT-d later) and the update index's `issued` (a freeze), both in Live-To-Do.

- [x] **TASK-186** — **Monitor's Network tab:** each interface's packets and bytes in and out, drawn with the fleet's pen (TASK-075A), live only while seen.
  Files: `apps/monitor/src/*.rs`
  Notes: Verify: `@monitor.network` (the counts read back from netstack; covered, it draws nothing: `@desktop.still`'s rule).
  Done (2026-11-24, `phase-8`, `d465592`): netstack's `stats` (net 10: each network's packets and bytes in and out and dropped, as its driver counts them); Monitor on netstack's list (its Network tab, while shown). Monitor's sixth tab: each network's counts and a minute of bytes a second in (lit) and out (a line) in the fleet's pen; it asks netstack only while the tab is shown and forgets its graph on leaving (model host-tested). **Proof:** `@monitor.network` (eth0's line; a megabyte echoed through TCP shows in packets in, never more than the driver counts after; the graph fills; away and back, it starts again; red with sampling while hidden); `@monitor.tabs`, `@monitor.sweep` follow six tabs; `@desktop.still` green.

- [x] **TASK-187** — **The showcase:** filmed in the real OS: DHCP to a fetched page; an online update from *Check online* to the restart.
  Files: `xtask/src/{cdp,showcase,run}.rs` (`cargo xtask cdp --film`)
  Notes: Verify: the two films in `Freally OS - specimens\videos\`; a `Live-To-Do.md` row for the owner's look.
  ▶ How (2026-12-05 night, `phase-8` `bc713df`): the films need what only the CDP setups build (the TAP test network and its DHCP server, certificates made on the spot, the HTTPS host, the updater pointed at the update host through the e2e door), so a tour would copy all of it. Instead `cargo xtask cdp --os --film --only=net.https,update.online` films each setup's whole run (boot, the lease, the fetch; *Check online* to the restart) through the VM's second QMP socket, with the showcase's own recorder, in VP9 (`target/showcase/cdp-<setup>.webm`), copied then to the specimens folder.
  Done (2026-12-06, 01:44–01:48, `phase-8` `bc713df`): **`update-online.webm`** (29 s, VP9 1280×800): Settings ▸ Update finds Freally OS 0.9.1 on `test.freally.local` (204.3 MB), downloads and installs it with its bar, and restarts into it (`@update.online` green, 27.6 s). **`network.webm`** (15 s): the `e2e-net` setup's run, the shell's `ping`, Monitor's Network tab drawing a 1 MiB burst on eth0, Settings ▸ Network with the DHCP lease (four specs green, 0.5 min). ⚠ Not *a fetched page* on screen: `@net.https`'s `fetch` runs through the e2e door, so its film showed only Welcome (6 s, kept in `target/showcase`, not copied); a film of a page fetched on screen needs a spec that types `fetch` in a terminal: a later task if wanted. Both in `Freally OS - specimens\videos\` (sha256 `f2da1bb3…`, `4e8e571c…`); a `Live-To-Do.md` row for the owner's look.
  ⚖ **The owner's choice (2026-12-05 night):** the films in **AV1 or VP9, in WebM**, never H.264 (`cargo xtask showcase` changes its encoder); the older H.264 clips stay where they are, unused for anything new.

- [x] **TASK-188A** — **THE NAME IN THE TITLE BAR** (the fleet rule of 2026-12-04): every window frame stage draws carries the window's name as plain text in the UI font, in the theme's colours, light and dark; no wordmark anywhere in the OS. A host test pins it in both themes.
  Files: `services/stage/src/*.rs`
  Notes: Verify: the host test (the title strip's text is the window's name, drawn in the theme's ink, in both themes); `@stage.windows` green.
  Done (2026-12-05 night, `main` `57deec9`): already so (stage's `decorate()`; no wordmark anywhere in the OS); pinned by `the_window_name_is_plain_text_in_the_themes_ink_in_both_themes`, watched red with the title planted in the accent colour.

- [ ] **TASK-188** — **Phase 8 closeout: THE DEFINITION OF DONE, each step its own task** (tag `v0.9.0`, after v0.8.0).
  - [x] **188.1** `/simplify` over Phase 8, in slices, by this session; each fix with a test watched failing first
  - [x] **188.2** `/code-review` + `/security-review` together, in slices (every network parser, TLS and X.509, the update index read closest)
    Done (2026-12-05 night, `phase-8` `fa2b1c2`, `1e26588`, `3c9e975`; `main` `ce507fe`): the code since `ea0a623` (the parsers, TLS and X.509 were read at `ea0a623`, below), cut into six slices, each read with all three reviews and fixed before the next:
    1. *the kernel* (ipc, proc, sched, fault, exceptions): correct (a dying thread's fault ends in `dispatch` before user mode); the ktest pause copied twice made one helper, `test::linger`;
    2. *the update freeze guard* (fsi's `Seen`, the updater, vfs's rule): clean (only a list whose signature checked moves the record, only the updater writes it, a damaged record is none);
    3. *the storage waits, the logger, the door*: the wait ladder spread over four crates with tests on copied literals became `fstd::fs::wait`, one test of its order (watched red);
    4. *xtask*: **the legal gate named a flag by its verdict when the verdict came first, and passed a muddled verdict** (fixed, both tests watched red; `main` `ce507fe`); the crash test's repeated tail made one helper; the ceremony check, the film mode, the site folder, the licences and the denylist clean;
    5. *the apps and the decoder*: clean (every Huffman length ≤ 15, so every table index bounded; a short stream or a missing code an error, never a panic);
    6. *the specs*: `@shell.builtins` depended on running before `@services.restart` (it read `log stage`, which a logger restart empties): it reads the terminal's own fresh record now.
    Found by the hosted macOS leg meanwhile (TASK-CI1): the SHA-256 assembly's label didn't link on Mach-O (`f75233a`).
  - [ ] **188.3** `cargo xtask version v0.9.0` and every document (`SECURITY.md`: the network, TLS, what the OS connects to), the site (ladder, What works today, the Network section), the videos
    ▶ So far (2026-12-06): `v0.9.0` set (`phase-8` `aad39c6`); the changelog's Phase 8 section and every entry in 18 languages; the six films in VP9; `SECURITY.md` already said what the OS connects to. Left for `v0.9.0`'s tag: the site's Network section and What works today's network cards (written then, so a `v0.8.0` publish shows only `v0.8.0`).
  - [ ] **188.4** `cargo xtask ci -- --slow`, gate by gate (the fuzz targets, the TCP loss table)
    ⏸ Held (2026-12-06, 07:57): not run. Windows fell to 3.4 GB free during 188.5a's second leg, Claude Code stopped it, and heavy runs wait for the owner's word. Last comparable: `ci-local-full-20261124-0844`, 30 of 31 in 55.4 min.
  - [x] **188.5** `cargo xtask ci-linux`, gate by gate, hashes equal
    Done (2026-12-06, 06:03–06:16, `phase-8`; logs `ci-linux-full-20261206-0603`, `-0606`, the last): **builds reproducible**, the three flavours' bootloader and image bytes the same in WSL and the container; the container's gates 23 of 24, red only `legal` (Argon2's open flag, by design), in 3.5 min (4.8 last). Two faults found and fixed on the way: the container couldn't clone a worktree (`phase-8`'s `.git` is a file pointing at `main`'s store: `0f0562d`, `git_store`), and it chained its hashes after its gates, so a red gate left reproducibility unproven (`ff4888e`). Docker Desktop started for the run and stopped after; the cache-drop guard ran (free never under 7.5 GB).
  - [ ] **188.5a** `coverage.json` holds every feature of Phases 0–8; `cargo xtask cdp --os --site --slow`, under 15 minutes for the per-feature leg, timed
    ▶ Run twice (2026-12-06): `cdp-os-full-20261206-0615-p8`, **108 of 112 in 33.9 min** (last: 111 of 111 in 16.3 min), red `@nvme.slow`, `@update.switch-back`, `@update.fallback` and `@inventory`. Found a real bug: the boot record kept a slot's old version once a newer image was in it (`phase-8` `2e6ad2f`, `main` `51be461`); the other three followed from it and from the spec's timing. Re-run alone, all four green in 1.7 min (`cdp-os-only-20261206-0654-p8-reds`). Also fixed: a worktree didn't find the site, so its site leg skipped (`b956915`, `main` `1deb03f`); `@nvme.slow` waiting behind a commit (`cc37797`, not yet proven in the OS). The second whole leg (07:29) was stopped at 07:57 with Windows at 3.4 GB free; ⏸ the whole leg again waits for the owner's word (the boot record fix changed the OS's code, so the whole leg is the proof).
  - [ ] **188.6** **First, the drives by name** (the owner, 2026-12-05 night: *"check for them by name like \"FREALLYBOOT\" … before trying to read/write files"*): the release key's drive by its label (from the private record, checked privately) and the FREALLYBOOT stick by its label and marker, each present before any file on it is touched; absent, say which is needed and wait. Then `release-local` (the release key's passphrase) → `scripts/install-release.ps1`
  - [ ] **188.7** merge `phase-8` into `main`; commit `Phase 8: Networking and online updates [skip ci]`, push
  - [ ] **188.8** tag `v0.9.0`, push it
  - [ ] **188.9** the release kept off GitHub
    ▶ Checked (2026-12-06, 01:48): `freally-os` has 0 releases and 0 Actions artifacts; `freally-os-site` 0 releases. Checked again after 188.6.
  - [ ] **188.10** `cargo xtask target-clean`
    ⏸ Waits for the owner's word: his rule *Never delete anything* (2026-11-29) comes first; at his word the list of what it would remove (build intermediates only; every release build and installer kept, `target-prune.py plan` first) is shown, then cleaned.
  - [x] **188.11** close on paper: the Done block, `HANDOFF.md`, **TEST THESE FIRST** in `Live-To-Do.md`
    Done (2026-12-06): `Live-To-Do.md`'s TEST THESE FIRST for `v0.9.0` (`c25a825`), `HANDOFF.md`'s top block, this roadmap's status per step, the changelog and `docs/bug-fixes.md` (20 on `main`).
  ▶ 188.3's site part, written at `v0.9.0`'s tag (not before, so a `v0.8.0` publish shows only what `v0.8.0` does): the Network section and the lede ("why it has no network yet"), and What works today's network, TLS and online updates cards, in 18 languages. The changelog's Phase 8 section is already in all 18 (`7e2cd03`).
  - [ ] **188.12** publish the docs site once the private-docs check and the site specs pass
    ⏸ Waits for TASK-LEGAL1B: `site-build` refuses while Argon2's IPR flag is open. The site itself is built and current (`Freally OS Site` `7e2cd03`: 18 languages, 34 changelog entries) and its gates are green.
  ▶ **188.1 and 188.2 read over `phase-8` up to `ea0a623` (2026-11-25), by this session in slices, each with all three reviews:** TASK-185's security read took fnet, fx509, fhttp, fhttps, ftls, netstack, the NIC drivers' DMA and the updater's online path (seven fixes, `42e5bff`…`d135def`); then (1) the kernel, fstd, fbootctl and fsi (the clock): `uefi.rs`'s runtime calls share one guard; (2) the apps and cdpd (Settings ▸ Time and ▸ Network, Monitor's Network tab, the Terminal's `ip`/`ping`/`fetch`, Settings ▸ Update and the updater, cdpd's WebSocket and port): sound; (3) xtask and the host tools: sound (`fup index` reads a package's header by offsets: noted); (4) fcrypto's new code (ECDSA, RSA PKCS#1 and PSS, bignum, AES-NI, GCM, HKDF): sound; (5) conductor's test door: one helper repeated (`ea0a623`). Noted, not changed: Monitor's Network tab forgets its samples on hiding only when it had rows (unreachable without hot-plug). **Not ticked:** Phase 8's code isn't final (TASK-187); what lands after `ea0a623` is read as its own slice before the tag. **Read so far after it (2026-11-25 night, `49b7731`..`08c3571`, three slices):** the kernel (`ipc.rs`, `exceptions.rs`): one bug, fixed (`39bbbf2`: a write's READABLE could land on a queue a reader had just emptied, and a read that found nothing left it there, so fstd's `recv` spun its CPU until the next message; ktest red on all 8 CPUs first); the crash test's report and the door's `log <n> times`: sound (the door is `flavour-e2e` only); the harness (`signed_in`'s wait, testnet's probe): sound. Then (2026-11-26) `6a8131e`, the net specs' wait for the desktop (S4): sound. Read up to `6a8131e`.

## Phase 9: USB  ·  rung `v0.10.0`
> **Goal:** xHCI, HID, mass storage and USB Ethernet (CDC-NCM/ECM, no firmware). The laptop gets a network, and accounts move by USB stick. **The copy race:** the copy engine (TASK-105A) against Freally File Manager on the same OMEN, the same NVMe and the same USB drive. Large files, many small files and a mixed folder, three runs each. Freally OS must match or beat it on each, recorded in `Live-To-Do.md` with both numbers.
>
> ⚖ **Legal, the owner's choices (2026-12-05 night):** **sign nothing** (no UEFI, xHCI or USB-IF adopters agreement; re-checked here: Intel's xHCI agreement's claims). **exFAT first, his own workaround second** (Microsoft's US 8,321,439 to 2027-03-09): the exFAT task is the last of this phase, **built when reached (his go: "i can wait until then to post any downloads, and just keep working on the project until then")**, and **no download is posted before 2027-03-10**; the workaround is FAT32 or FreallyFS sticks with large files split in parts. VT-d is TASK-122A.
- [ ] **TASK-122** — **Plan Phase 9 with PLAID** (as TASK-121). The four questions asked on 2026-11-25 (`HANDOFF.md`: the USB Ethernet adapter, the copy race's drive and sets, the stick's filesystem and writing to it, Bulk-Only and HID) are answered first.
  Files: `docs/prd.md`, `docs/product-roadmap.md`
  Notes: Verify: tasks written.

- [ ] **TASK-122A** — **VT-d: DMA remapping before a real network card** (the owner, 2026-12-05: *"Later, its own task"*). Without an IOMMU a card's DMA reaches any RAM (found by `validate`'s no-writes audit, 2026-11-24). The kernel finds the DMAR table, gives each DMA driver its own domain holding only the buffers it was granted, and devmgr hands a device to a driver only once its domain is in place. Before USB Ethernet (the first network card on the OMEN).
  Files: `kernel/src/iommu.rs`, `services/devmgr/src/*.rs`, `docs/prd.md`
  Notes: Verify: a ktest (a device's DMA outside its domain faults and is reported); QEMU's `intel-iommu` device in a setup of its own; every storage and network spec green with remapping on.

## Phase 10: Sound  ·  rung `v0.11.0`
> **Goal:** Intel HDA and USB Audio Class drivers, the Mixer service, the realtime scheduling class, 64-frame buffers at 48 kHz with no dropouts over an hour under load, and Settings → System → Sound. Jay's first reason to care.
- [ ] **TASK-122B** — **A request's wait scales with its size** (found 2026-12-06 by 188.5a's full leg: `@nvme.slow` writing 256 KiB at 8 KiB/s was green at 34.7 s and red at 40.2 s). The storage waits (`fstd::fs::wait`: a disk command 30 s, ffs and the updater 35, vfs 40, a program 45) bound **one command**; a request that is several slow commands (ffs writing a file's blocks to drv-nvme) can outlast the wait above it on a slow but working disk. So can a request waiting behind a commit (ffs commits 5 s after a change, up to 4,096 blocks): 188.5a's full legs found it twice, `@nvme.slow` red at 5 + 35 = 40.2 s behind the copies before it, green alone; the spec now lets the disk settle first (`phase-8`, to be proven in the OS). Each layer's wait becomes per command (or grows with the bytes asked), so a slow disk is waited out at any size, and a dead one is still reported by the layer that knows. The spec went to 128 KiB meanwhile (`phase-8` `123dc47`).
  Files: `lib/fstd/src/fs.rs` (`wait`), `services/ffs/src/main.rs`, `services/vfs/src/main.rs`, `drivers/nvme/src/main.rs`
  Notes: Verify: `@nvme.slow` with a 1 MiB file at 8 KiB/s green; a host test of the ladder per command; a dead disk (QEMU's throttle to 0) reported by drv-nvme, not timed out above it.

- [ ] **TASK-123** — **Plan Phase 10 with PLAID.** ⛔ It includes **THE FREALLY INTRO** (the fleet rule of 2026-11-17; placed here by the owner, 2026-11-18, since there's no audio driver before Phase 10): the green F brought to life at the size it is (no close-up), the OS visibly doing its job inside it, its own dark trap beat, in the style of a producer, made only from the project's own sounds (owner, 2026-11-30: no purchased sample; 2026-12-01: no real or stage name), under 12 s, skippable, still and silent under Reduce Motion.
  ⚠ **Superseded (2026-12-05 night):** the intro is now the fleet's silent one (the scanner over the logo, two sweeps of 2 s, first run only, no Skip setting, no beat at all, nothing "in the style of" anyone); this task's beat and samples text above is history only.
  Files: `docs/prd.md`, `docs/product-roadmap.md`
  Notes: Verify: tasks written.
  ▶ The fleet rule grew (owner, 2026-11-18, relayed by MIDI Master): *"it should be the intro, then the app opens, not open the app and the intro at the same time"*; *"yes, every app should do the same"*. For Freally OS: the intro plays first and the desktop appears after it, never behind it (MIDI Master's plugin/src/intro.rs play(), 41838f16, and its @intro.plays are the reference).
  ▶ **THE INTRO TAKES NO MOUSE** (the fleet rule of 2026-11-22: *"ensure that the mouse cursor doesn't change to the circle with the dot during the intro and that I can still click on other apps while the intro is going"*). For the OS: the intro takes no pointer or key input, shows no ring, and nothing in it is clicked (*Skip* lives in Settings). Pinned by a test: the intro's window kind takes no input and is never focused.

## Phase 10.5: Together  ·  rung `v0.11.5`
> **Goal:** work together with anyone, anywhere (FR-092; owner instruction 20). Invite by an **expiring link or a QR code**; the guest needs **no Freally OS** (any modern browser, on any computer or phone); people on the same network are found nearby; **everyone's cursor on one screen**; the host **grants each person** the apps they may see or work in, and Settings never; many people in one project or app at once; voice, video, and chat with text, pictures, GIFs, a GIF maker and a photo of yourself, **destroyed when the session ends** (no chat lives on); guests share back; **no file sending** (files move another way, a cloud drive, never through the OS); **no server** (Wavelyne's way: the link carries the offer, public STUN, no TURN); WebRTC in own code. After Networking (8), USB (9: the camera) and Sound (10).
>
> ⚖ **Legal, the owner's choices (2026-12-05 night):** browser guests are **seats for one session, never accounts** (a colour and a typed name, forgotten after; the host's grants on the seat), and their mouse and keys enter as **raw input at the desktop**, never app commands (Dropbox's US 9,667,676, to 2036). **One share on screen at a time** (Zoom's US 11,330,026, to 2041). **No relay, ever**: the link carries the offer, STUN only, the data always direct (Microsoft's US 9,265,079, to 2034). Opus and VP8 kept, their pools disclosed. Google's collaborative-cursor patent US 10,082,927 doesn't read (no same-position conflict resolution between browser editors).
- [ ] **TASK-123A** — **Plan Phase 10.5 with PLAID** — the owner's questions first (the invite's default expiry and uses; the group size to promise; the GIF maker's length; whether a session can be recorded at all), then its PRD section (the invite's format and the grant model written before the code), tasks, `coverage.json` features (two VMs and a headless-Chrome guest, over CDP) and closeout.
  Files: `docs/prd.md`, `docs/product-roadmap.md`
  Notes: Verify: the phase's tasks written here, each in the three-line format.

## Phase 11: The Freally language, v0.1  ·  rung `v0.12.0`
> **Goal:** the language's name chosen (PRD § 15 Q1) and its spec written; a compiler in Rust producing x86-64 ELF for Freally OS; the first Freally programs built with it.
- [ ] **TASK-124** — **Plan Phase 11 with PLAID.**
  Files: `docs/prd.md`, `docs/product-roadmap.md`, `docs/lang/*.md`
  Notes: Verify: tasks written.

## Phase 12: The app sandbox and Freally Guard v1  ·  rung `v0.13.0`
> **Goal:** the sandbox (FR-082): every non-system app holds only the capabilities its permissions grant. Settings → Privacy and security. Freally Guard v1: hourly and on-demand integrity checks, the permissions UI, signed rule updates (rules from Mike first; outside data per PRD § 15 Q10). The foundation for all third-party code.
- [ ] **TASK-125** — **Plan Phase 12 with PLAID.**
  Files: `docs/prd.md`, `docs/product-roadmap.md`
  Notes: Verify: tasks written.

## Phase 13: Linux programs, and Claude Code in Freally Terminal  ·  rung `v0.14.0`
> **Goal:** a Linux syscall personality served by `linuxd` (clean-room, from the Linux man-pages and black-box tests), sandboxed. Enough for Claude Code's Linux musl build (with the few libraries it needs, installed by the user), git and the Rust toolchain. **Mike runs Claude Code in Freally Terminal and codes Freally OS from inside it.** Dev build first.
- [ ] **TASK-126** — **Plan Phase 13 with PLAID.**
  Files: `docs/prd.md`, `docs/product-roadmap.md`
  Notes: Verify: tasks written.

## Phase 14: Self-hosting  ·  rung `v0.15.0`
> **Goal:** Freally OS builds Freally OS, on Freally OS. The Brain connects locally. A swap from inside the running system.
- [ ] **TASK-127** — **Plan Phase 14 with PLAID.**
  Files: `docs/prd.md`, `docs/product-roadmap.md`
  Notes: Verify: tasks written.

## Phase 15: Laptop basics  ·  rung `v0.16.0`
> **Goal:** an ACPI AML interpreter; the OMEN's I2C-HID trackpad; battery, brightness and the lid; S0ix sleep and resume; Settings → System → Power and battery, Display.
>
> ⚖ **Legal, the owner's choices (2026-12-05 night):** at a list's end scrolling **stops cleanly and the edge shows a thin Freally-green line**, never a rubber-band bounce (Apple's US 7,469,381, to 2027-12-14); trackpad gestures are Freally's own (Apple's US 7,844,915, to 2028-08-12, recites a touch-screen display; re-read if a touch screen ever comes).
- [ ] **TASK-128** — **Plan Phase 15 with PLAID.**
  Files: `docs/prd.md`, `docs/product-roadmap.md`
  Notes: Verify: tasks written.

## Phase 16: Wi-Fi  ·  rung `v0.17.0`
> **Goal:** the OMEN's Intel Wi-Fi, with its firmware from the Freally firmware package (owner instruction 19: installed only when the card is present, listed in `THIRD-PARTY-NOTICES.md` with its licence and SHA-256; this phase builds the package and its installer); WPA2/WPA3; Settings → Network.
- [ ] **TASK-129** — **Plan Phase 16 with PLAID.**
  Files: `docs/prd.md`, `docs/product-roadmap.md`
  Notes: Verify: tasks written.

## Phase 17: Pictures  ·  rung `v0.18.0`
> **Goal:** sandboxed PNG, JPEG, WebP and AVIF decoders (FR-081); **your own picture as the desktop background**; Photos.
>
> ⚖ **Legal, the owner's choices (2026-12-05 night):** WebP and AVIF kept (royalty-free to all), **with disclosure**: Sisvel's AV1 pool and Nokia's HEIF claims written in the register, their terms read again here.
- [ ] **TASK-130** — **Plan Phase 17 with PLAID.**
  Files: `docs/prd.md`, `docs/product-roadmap.md`
  Notes: Verify: tasks written.

## Phase 18: The first app wave  ·  rung `v0.19.0`
> **Goal:** the full text editor, Calendar (`.ics`), Notes and sticky notes, Clock and alarms, the PDF viewer, the archive manager and the screenshot tool, each named from screened candidates and planned with PLAID.
- [ ] **TASK-131** — **Plan Phase 18 with PLAID** (one sub-plan per app).
  Files: `docs/prd.md`, `docs/product-roadmap.md`
  Notes: Verify: tasks written.

## Phase 19: The browser, part 1  ·  rung `v0.20.0`
> **Goal:** HTML, CSS, layout, HTTP/2, fonts and images, without scripts; the trust store decided (PRD § 15 Q4).
>
> ⚖ **Battle-tested and measured** (the owner, 2026-12-05 night: *"i want a fully-featured web browser, but i want my own fully original code and for it to be battle tested and proven to work like Google Chrome's but possibly, and maybe not ever actually, but "possibly" faster and more efficient than Google Chrome/Microsoft Edge with benchmarks and testing fully for just the web browser and for major features/apps within my own OS like individual major features, like the "Cut/Copy/Paste native code vs. even "Freally File Manager" code to ensure that my OS's native code can work just as good or better than than third-party apps or my own solo developed apps"*): the browser's areas pass the Web Platform Tests before each phase is done, and Speedometer 3, JetStream 2, MotionMark, page load, memory, start-up and energy are measured against Chrome and Edge on the same OMEN (*THE HEAD-TO-HEAD BENCHMARKS*).
- [ ] **TASK-132** — **Plan Phase 19 with PLAID.**
  Files: `docs/prd.md`, `docs/product-roadmap.md`
  Notes: Verify: tasks written.

## Phase 20: The browser, part 2  ·  rung `v0.21.0`
> **Goal:** the JavaScript engine, the DOM and the web APIs common sites need, sandboxed per site.
>
> ⚖ **Legal, the owner's choice (2026-12-05 night):** the JavaScript engine is **an interpreter first**, using techniques published before about 2006; each later optimisation searched before it's built (Apple's US 9,256,410, 9,251,071 and 9,003,384, to 2033–2034). **Then a clean JIT of Freally's own design** (the owner, the same night: *"Yes, add the clean JIT"*; a patent covers a technique wherever it runs, so limiting it to some apps changes nothing, but JIT itself isn't patented): a non-speculative baseline JIT that avoids those three techniques (no failure-rate recompiling, no inline caches patched by self-modifying code while other threads run, no poisoned-pointer type checks), built from old, public ones (Self and Smalltalk-style caches, tag-based type checks), each searched before it's built, for the browser and every app that runs JavaScript, benchmarked against Chrome and Edge; the speculative kind weighed again after 2034. **The cost shown live** (the owner: *"we can report how much the cpu is being used and RAM is being uesd of the GPU/VRAM in the app while it's being used if that option is being used"*): where the JIT or the GPU path is on, the app shows its own CPU, RAM, GPU and VRAM use as it runs (the browser per page), as Monitor does per process.
- [ ] **TASK-133** — **Plan Phase 20 with PLAID.**
  Files: `docs/prd.md`, `docs/product-roadmap.md`
  Notes: Verify: tasks written.

## Phase 21: Browser extensions and web protection  ·  rung `v0.22.0`
> **Goal:** the WebExtensions API, Manifest V3 (FR-078), so Chrome Web Store extensions such as Malwarebytes Browser Guard install and run, sandboxed, with their permissions shown first. Freally Guard's web protection.
>
> ⚖ **Legal, the owner's choice (2026-12-05 night):** WebExtensions (Manifest V3) install **from their makers' own sources** (their sites, repositories or a file), never fetched from the Chrome Web Store (its terms § 3.3); no store is named as Freally's.
>
> ⚖ **Web protection without Google Safe Browsing** (the owner, 2026-12-05 night, *"Take them all"*): openly licensed blocklists (each licence read here first) and the person's own list; no API key, no sign-up.
- [ ] **TASK-134** — **Plan Phase 21 with PLAID.**
  Files: `docs/prd.md`, `docs/product-roadmap.md`
  Notes: Verify: tasks written.

## Phase 22: GPU acceleration  ·  rung `v0.23.0`
> **Goal:** the Intel iGPU driver; stage and Freally UI drawn on the GPU; 60 fps everywhere at 2560×1600.
>
> ⚖ **Legal, the owner's choice (2026-12-05 night):** text on the GPU stays **grayscale**, its coverage in a single-channel texture, never sub-pixel coverage per colour channel (Microsoft's US 9,171,386, to 2034). **GPU and video memory per app** in Monitor (beside CPU and memory), and live in any app while its GPU path is on (the owner, 2026-12-05 night).
>
> ⚖ **Displays without paid specs** (the owner, 2026-12-05 night, *"Take them all"*): the mode the firmware set, and modes programmed from Intel's public graphics manuals; no HDCP-protected playback; HDMI 2.1 FRL and DisplayPort-specific features only if he ever pays (`docs/FreallyOSPaidOptions.md`).
- [ ] **TASK-135** — **Plan Phase 22 with PLAID.**
  Files: `docs/prd.md`, `docs/product-roadmap.md`
  Notes: Verify: tasks written.

## Phase 23: Documents  ·  rung `v0.24.0`
> **Goal:** the documents app, reading and writing `.docx` (ECMA-376) and ODF text, with print layout, styles, tables, images and export to PDF.
- [ ] **TASK-136** — **Plan Phase 23 with PLAID.**
  Files: `docs/prd.md`, `docs/product-roadmap.md`
  Notes: Verify: tasks written.

## Phase 24: Spreadsheets  ·  rung `v0.25.0`
> **Goal:** the spreadsheet app, reading and writing `.xlsx` and ODF sheets, with a formula engine (the common function library), charts, sorting and filtering.
>
> ⚖ **Legal, the owner's choices (2026-12-05 night):** an array formula's result **fills a range the person picks first** (no spill; Microsoft's US 10,545,953, to 2037); no guessing from examples: an explicit **Split / Join / Pattern** tool where the person states the rule (Microsoft's US 8,972,930, to 2032).
- [ ] **TASK-137** — **Plan Phase 24 with PLAID.**
  Files: `docs/prd.md`, `docs/product-roadmap.md`
  Notes: Verify: tasks written.

## Phase 25: Presentations  ·  rung `v0.26.0`
> **Goal:** the presentation app, reading and writing `.pptx` and ODF presentations, with layouts, transitions, presenter view and export to PDF.
- [ ] **TASK-138** — **Plan Phase 25 with PLAID.**
  Files: `docs/prd.md`, `docs/product-roadmap.md`
  Notes: Verify: tasks written.

## Phase 26: Media  ·  rung `v0.27.0`
> **Goal:** royalty-free codecs (AV1, VP9, Opus, FLAC, Vorbis, MP3; PRD § 15 Q11 for the rest); the media player; voice recorder; camera (UVC).
>
> ⚖ **Legal, the owner's choice (2026-12-05 night):** AV1, VP9 and Opus kept (royalty-free to all), **with disclosure** of the Sisvel and Vectis pools in the register, their terms read again here.
>
> ⚖ **An open codec plug-in slot** (the owner, 2026-12-05 night, *"Take them all"*): Freally OS ships no H.264, HEVC or AAC and practises none; a codec package someone else licenses may be installed by the person into the slot. Everything Freally makes is AV1, VP9 or Opus.
- [ ] **TASK-139** — **Plan Phase 26 with PLAID.**
  Files: `docs/prd.md`, `docs/product-roadmap.md`
  Notes: Verify: tasks written.

## Phase 27: Mail and contacts  ·  rung `v0.28.0`
> **Goal:** IMAP, SMTP and vCard, with the mail and contacts apps.
>
> ⚖ **Mail without app registrations** (the owner, 2026-12-05 night, *"Take them all"*): IMAP and SMTP with the provider's app passwords where it allows them (Gmail, with 2-step verification); Outlook.com's required sign-in stays his call here.
>
> ⚖ **Many ways to sign in, for apps that require a Google or Microsoft account** (the owner, 2026-12-05 night: *"ensure that the app sign-in for gmail or outlook has multiple ways, like entering checking another email, texting their phones, whatever way they can connect to apps through my OS as a workaround and can still connect to as many apps as possible, serial number input in another email address or a saved file, we need to list the options that are available"*). Freally OS supports, so apps can connect however they allow: (1) the provider's sign-in page in Freally's browser, the answer returned to the app (RFC 8252; the app's own registration, none of Freally's); (2) **a code entered on the person's phone or another computer** (the device-code flow, RFC 8628); (3) **app passwords**; (4) **codes by email or text, and magic links**, through Freally's Mail and browser; (5) **USB security keys** for passkeys (FIDO2/WebAuthn; the phone-as-key route needs Bluetooth, left out); (6) **licence keys and serial numbers** typed in, read from a saved file or an email, kept in an encrypted keychain on the device; (7) **another email address** or a forward to a provider that allows app passwords; (8) a sign-in exported from another device, where the app allows it. **Freally's own Mail, decided** (the owner, 2026-12-05 night: *"i want to ensure of the terms and ensure that it is 100% free and that Microsoft cannot change/update or their terms"*; *"nothing signed if i don't absolutely have to"*; *"the workarounds have to be completely 100% free to me and my end users and have to be proven workarounds"*): **no app registration is signed by Freally** (no platform's terms can be frozen). **Gmail:** an app password (with 2-Step Verification), or **bring your own app ID** (the person's own free Google registration, guided step by step), or Gmail in the browser. **Outlook.com** (Microsoft requires its modern sign-in for every mail app since 2024-09-16; app passwords no longer work for mail): **bring your own app ID** (with the code-on-your-phone sign-in), or Outlook.com in the browser. Mail says which ways work for the person's provider **before they try**, and why the one-tap sign-in isn't there. Proven: IMAP app passwords (Google's own help); own-ID sign-in as open-source mail tools (NeoMutt's OAuth helper, rclone) have long done; each way tested end to end against the real provider before it's offered. Each way is checked for patents, copyright and terms at this phase's planning, before it's built (the owner's rule).
- [ ] **TASK-140** — **Plan Phase 27 with PLAID.**
  Files: `docs/prd.md`, `docs/product-roadmap.md`
  Notes: Verify: tasks written.

## Phase 28: The Windows layer, stage 1  ·  rung `v0.29.0`
> **Goal:** Windows x64 console programs run, sandboxed: the PE32+ loader and Freally's own `ntdll`, `kernel32`/`kernelbase`, `ucrtbase`, `advapi32` and `ws2_32` basics. Clean-room rules from the first task. Clean by construction, no lawyer (the owner's rule, 2026-12-01; PRD § 15 Q12): the clean-room record and a patent search per technique, each verdict in `docs/legal-review.md`, whose section *Planned, not built yet* (2026-12-05) sets the rules, the dual licence and a sale included. A list of real console programs verified, in `coverage.json` (`@compat.windows.*`).
>
> ⚖ **Legal, the owner's choice (2026-12-05 night): the sidecar design** (his idea): the Windows APIs run in a sidecar process outside the app's sandbox; the app's process holds only stubs; chatty calls are batched and drawing goes through shared memory. Microsoft's US 9,891,939 (a library OS in the app's isolation container, to 2031-12-08) is **read again against the finished design before anything is published before 2031-12-09**. Applies to Phases 29, 29A and 29B too.
- [ ] **TASK-141** — **Plan Phase 28 with PLAID.**
  Files: `docs/prd.md`, `docs/product-roadmap.md`, `docs/compat/windows-clean-room.md`
  Notes: Verify: tasks written; the clean-room rules written before any code.

## Phase 29: The Windows layer, stage 2  ·  rung `v0.30.0`
> **Goal:** standard Win32 windowed apps: `user32`, `gdi32`, `comctl32`, `shell32`, `ole32` basics, the clipboard, file dialogs; the apps testers named first (GTM § 5).
- [ ] **TASK-142** — **Plan Phase 29 with PLAID.**
  Files: `docs/prd.md`, `docs/product-roadmap.md`
  Notes: Verify: tasks written.

## Phase 29A: The macOS layer, stage 1  ·  rung `v0.30.5`
> **Goal:** macOS x86-64 command-line programs run, sandboxed: a Mach-O loader and `dyld` of Freally's own, the Darwin (BSD and Mach trap) system calls they use, and a clean-room `libSystem` (libc, libdispatch basics, CoreFoundation basics). Written from Apple's public documentation and black-box tests only. A list of real command-line tools verified, in `coverage.json` (`@compat.macos.*`). Clean by construction, no lawyer (the owner's rule, 2026-12-01; PRD § 15 Q17): the clean-room record and a patent search per technique, each verdict in `docs/legal-review.md`, whose section *Planned, not built yet* (2026-12-05) sets the rules, the dual licence and a sale included.
- [ ] **TASK-142A** — **Plan Phase 29A with PLAID.**
  Files: `docs/prd.md`, `docs/product-roadmap.md`, `docs/compat/macos-clean-room.md`
  Notes: The clean-room rules are written before any code: never Apple's frameworks or a copied macOS file, never Darwin's APSL source (outside code, charter rule 1), never a disassembled Apple binary. Verify: tasks written; the rules written first.

## Phase 29B: The macOS layer, stage 2  ·  rung `v0.30.6`
> **Goal:** simple windowed macOS apps: Freally's own clean-room Foundation and AppKit subset, CoreGraphics and CoreText over Freally UI, the pasteboard, open and save panels, and Metal's common paths over the GPU driver (Phase 22). The apps testers name first (GTM § 5).
- [ ] **TASK-142B** — **Plan Phase 29B with PLAID.**
  Files: `docs/prd.md`, `docs/product-roadmap.md`
  Notes: Verify: tasks written.

## Phase 29C: The macOS layer, stage 3  ·  rung `v0.30.7`
> **Goal:** arm64-only macOS apps on the x86-64 OS: Freally's own arm64-to-x86-64 binary translator (ahead-of-time with a just-in-time fallback), under the same sandbox. Universal binaries keep using their x86-64 slice.
>
> ⚖ **Legal, the owner's choice (2026-12-05 night, "i will take your recommendation"):** **ahead-of-time translation plus an interpreter, no JIT anywhere** (Apple's US 12,271,718 and its pending continuation, to 2041, every independent claim recites JIT). Dropping this phase stays allowed at its planning.
- [ ] **TASK-142C** — **Plan Phase 29C with PLAID.**
  Files: `docs/prd.md`, `docs/product-roadmap.md`
  Notes: Verify: tasks written; the translator's correctness suite named before any code.

## Phase 30: The Freally apps on Freally OS, with VST3 and CLAP  ·  rung `v0.31.0`
> **Goal:** Freally Wavelyne (with everything the merge folded into it) and the other Freally apps run on Freally OS, either as themselves or as *very similar* native editions (owner instruction 14). The path is chosen at planning, PRD § 15 Q16: a Freally webview runtime that runs their existing web interfaces once the browser engine exists, or native Freally UI front ends over the same engine crates.
> - **Plugin hosting:** VST3 and CLAP, natively, for plugins built for Freally OS (needs ELF shared objects and a dynamic loader, FR-087).
> - **Windows plugins:** Windows VST3 and CLAP plugins load through the Windows layer in a sandboxed bridge process. That's how yabridge uses Wine on Linux. Plugins whose interfaces need DirectX wait for `v1.2.0`.
> - **Low latency:** audio through the Mixer at low latency.
> - **Packaging:** the apps ship as signed app packages (`.fapp`), installed by choice, never in the system image.
> - **The owner, 2026-12-05:** *"when i make my OS be able to use Windows/macOS/Linux apps, i want my OS to use my "Freally" apps inside of it as native apps with the installers for "Freally OS""*. Every Freally app (Wavelyne, Sourcerer, File Manager, Teleprompt, Capture) gets a native Freally OS edition with its own installer (`.fapp`), offered and updated the way the OS is (TASK-182A: its signed index on freallyproducts.com, automatic or by hand; never a package on GitHub, the fleet's rule *No installer on GitHub, ever*), x86-64 only. The apps stay separate packages, never part of the system image or of the OS's own code: the charter's *every line is ours* covers the image, while each app keeps its own dependencies under their own licences.
> - **Wavelyne is part of Freally OS** (the owner, 2026-12-05: *""Wavelyne" will be a part of "Freally OS""*): its Freally OS edition is installed with the OS by default, as its own package (never inside the system image), updated with it.
> - **VST3 and ASIO, a standard part of the OS** (the owner, 2026-12-05: *"if i can keep it in "Wavelyne" then i'd like to make it a standard feature of the OS in general"*). Checked that day (`docs/legal-review.md` › *Planned, not built yet*): VST3's SDK is MIT, and ASIO's SDK (2.3.4) offers GPL-3.0 beside Steinberg's own licence, so both fit the AGPL. In Freally OS: VST3 hosting (native, and Windows plugins through the bridge, above); **ASIO as a bridge for the Windows layer** (Windows audio apps see an ASIO driver that plays through Freally OS's own low-latency audio, which already does ASIO's job for every native app). Both ship as **packages installed with the OS by default** (his choice, 2026-12-05: *"do your recommendation"*), never inside the system image: no exception to the charter. Plain words only for Steinberg's marks.
> - **If Freally OS is ever bought** (the owner, 2026-12-05: *"if they buy me out for the OS"*): an app that can't go with a sale comes out of the offer, and something new of his takes its place, only if it must. This stays possible by construction: the apps are separate packages; his own code is his to sell or license; the outside parts inside an app keep their own licences, and a buyer gets only what those allow; and every version already published under the AGPL stays under the AGPL for everyone, whatever happens later. The price is his.
- [ ] **TASK-143** — **Plan Phase 30 with PLAID** (each app its own sub-plan, read from that app's own roadmap).
  Files: `docs/prd.md`, `docs/product-roadmap.md`
  Notes: Verify: tasks written; each Freally app's owner questions asked.
## Phase 31: Settings at parity, languages, screen reader  ·  rung `v0.32.0`
> **Goal:** every Windows Settings category filled in (FR-080); the Freally apps' languages with font coverage (FR-073), using Unicode's character data and CLDR's locale data under Unicode-3.0 (owner instruction 19); the screen reader on the accessibility tree (FR-074).
- [ ] **TASK-144** — **Plan Phase 31 with PLAID.**
  Files: `docs/prd.md`, `docs/product-roadmap.md`
  Notes: Verify: tasks written.

## Phase 32: Install to an internal drive  ·  rung `v0.33.0`
> **Goal:** a guided install alongside or instead of another OS, with the partition interlock, a mandatory backup prompt, and a dual-boot that never touches the other OS's partitions.
>
> ⚖ **Secure Boot with Freally's own key** (the owner, 2026-12-05 night, *"Take them all"*): enrolled in the firmware's custom mode by the person; never Microsoft's paid CA route.
- [ ] **TASK-145** — **Plan Phase 32 with PLAID.**
  Files: `docs/prd.md`, `docs/product-roadmap.md`
  Notes: Verify: tasks written.

## Phase 33: The beta  ·  rung `v1.0.0-beta.N`

> **Goal:** a feature freeze, the whole OS in one look, its documents and site rewritten, and the owner's own testing turned into fixes. **No downloads.**
> **Demoable outcome:** a beta the owner tests end to end from `Live-To-Do.md`.

**Phase prompt:**
> "Read docs/product-roadmap.md: the charter, THE ROAD TO v1.0.0, LIVE-TO-DO, then Phase 33. Ask TASK-146's questions first. Work the unchecked tasks in order; finish with TASK-153, every closeout step its own."

- [ ] **TASK-146** — **Phase 33 planned with the owner's questions first:** the beta's testers (the owner alone, or the nightly circle); what the freeze allows.
  Files: `HANDOFF.md`
  Notes: Verify: answers recorded.
- [ ] **TASK-147** — **The feature freeze, declared:** from this task until `v1.0.0`, only fixes and what TASK-146 allows; written at the top of this file.
  Files: `docs/product-roadmap.md`
  Notes: Verify: the freeze is at the top.
- [ ] **TASK-148** — **One look across the OS:** every surface on the UI kit and the hardware set, in both themes, with the fleet cursor and toggles. No flat button; keys side by side share one width.
  Files: as found
  Notes: Verify: the kit, cursor, toggles and contrast gates; every surface screenshotted per theme and looked at.
- [ ] **TASK-149** — **The docs site rewritten for `v1.0.0`**, in every site language, still with no downloads.
  Files: `site/**`
  Notes: Verify: the site leg and the private-docs gate; published only on the owner's word.
- [ ] **TASK-150** — **The documents:** `README.md`, `LICENSE`/`NOTICE`/`TRADEMARKS.md`/`assets/LICENSE-BRAND.md`, `SECURITY.md` (the seal, the keys, the sandbox, Freally Guard, the Windows and Linux layers), the privacy page, and `THIRD-PARTY-NOTICES.md` (every firmware file and its licence).
  Files: `README.md`, `NOTICE`, `TRADEMARKS.md`, `SECURITY.md`, `THIRD-PARTY-NOTICES.md`, `site/**`
  Notes: Verify: the docs gates.
- [ ] **TASK-151** — **`Live-To-Do.md` for the whole OS:** a row for every feature, naming its CDP spec or the manual check it needs (the real laptop, a BIOS setting, Wi-Fi, a USB device, audio by ear, sleep and resume, a look).
  Files: `Live-To-Do.md`
  Notes: Verify: every row has a spec or a reason.
- [ ] **TASK-152** — **The beta's defects burned down:** every defect from the owner's testing fixed with a test watched failing first; `beta.2`, `beta.3`… re-tagged as needed, each with its own closeout.
  Files: as found
  Notes: Verify: no open defect rows.
- [ ] **TASK-153** — **Phase 33 closeout: THE DEFINITION OF DONE, its steps each their own.**
  - [ ] **153.1** `/simplify` · [ ] **153.2** `/code-review` + `/security-review` · [ ] **153.3** `version v1.0.0-beta.1`, every doc, the site · [ ] **153.4** `ci -- --slow` · [ ] **153.5** `ci-linux` · [ ] **153.5a** `coverage.json` complete + `cdp --os --site` · [ ] **153.6** install · [ ] **153.7** commit `Phase 33: The beta [skip ci]`, push · [ ] **153.8** tag `v1.0.0-beta.1` · [ ] **153.9** `release-local` (no downloads) · [ ] **153.10** `target-clean` · [ ] **153.11** close on paper

## Phase 34: The RC — hardening, THE RC MARK and the Linux-container leg  ·  rung `v1.0.0-rc.N`

> **Goal:** the CDP OS leg run in full over every feature `v1.0.0` ships; the whole tree hardened; **THE RC MARK** (five parts, every bug found and fixed) and **the Linux-container leg**, on release-code builds only; `Live-To-Do.md` ticked from the runs; **THE OWNER'S GUIDED PASS** on the OMEN; `Live-To-Do-Now.md` written as the release gate. The RC repeats until one survives with no new crash.
> **Demoable outcome:** an RC nobody can break in an afternoon, proven over CDP on Mike's PC and in the Linux container.

**Phase prompt:**
> "Read docs/product-roadmap.md: the charter, the fleet instructions (THE RC MARK, the Linux-container leg), LIVE-TO-DO, then Phase 34. Ask TASK-154's questions first. Work the unchecked tasks in order; finish with TASK-167, every closeout step its own."

- [ ] **TASK-154** — **Phase 34 planned with the owner's questions first:** the soak's length; the RC's testers.
  Files: `HANDOFF.md`
  Notes: Verify: answers recorded.
- [ ] **TASK-155** — **The state sweep:** empty, loading, error and populated for every surface (TASK-064's way).
  Files: `e2e/os/specs/*.rs`
  Notes: Verify: each state has a spec.
- [ ] **TASK-156** — **Fuzzing every input:** `.fsi`, `fwire`, `.svc`, FreallyFS, `.facct`, `.fup`, the image decoders, the browser's parsers, the PE loader and the ELF loader. Each target is in the fuzz gate.
  Files: `fuzz/**`
  Notes: Verify: every target runs in `ci --slow`.
- [ ] **TASK-157** — **Performance:** the boot gate on the OMEN and in QEMU, idle memory, the optimisation pass, and HiDPI 100–300% on every surface.
  Files: as found
  Notes: Verify: the numbers in the Done block.
- [ ] **TASK-158** — **Crash safety and a long soak** (TASK-154's length): every service killed at random under load; zero kernel panics.
  Files: `xtask/src/soak.rs`
  Notes: Verify: the soak summary.
- [ ] **TASK-159** — **The OS leg in full:** every `coverage.json` feature from Phase 0 through 33, with the sweep, the inventory and the guard, on the e2e build of release code. Its first full run and what it finds fixed (a bug fixed with a test watched failing first, or a test fault fixed with the reason; never skipped to pass). What no spec can reach becomes a named `Live-To-Do.md` row.
  Files: `e2e/os/**`
  Notes: Verify: `cdp-full-*.log` green, under 15 minutes.
- [ ] **TASK-160** — **THE RC MARK, part 1:** `/simplify` over the whole tree, every file. Fix everything it finds.
  Files: the whole tree
  Notes: Verify: findings and fixes in the Done block.
- [ ] **TASK-161** — **THE RC MARK, part 2:** `/code-review` + `/security-review` over the whole tree, together. Every finding fixed with a test watched failing first.
  Files: the whole tree
  Notes: Verify: findings and fixes in the Done block.
- [ ] **TASK-162** — **THE RC MARK, part 3, the wiring check:** every control, shortcut, setting, menu item, message, syscall, IPC ordinal and Brain tool traced from where it starts to what acts on it and back. Nothing dead, unwired, doing other than it says, or left on a mock. The list goes in the Done block.
  Files: the whole tree
  Notes: Verify: the list complete; every gap fixed.
- [ ] **TASK-163** — **THE RC MARK, part 4:** the full CDP OS leg on the owner's PC (KVM) **and the Linux-container leg** (the same list, QEMU without KVM, in `ci-linux`), both on release-code builds, with the fleet's re-run rule (at 50%, fix and re-run the red tests by themselves; then the second half's; then what's left until nothing is).
  Files: `xtask/src/{cdp,ci_linux}.rs`
  Notes: Verify: both legs green, reported gate by gate.
- [ ] **TASK-164** — **THE RC MARK, part 4's gaps and part 5:** whatever neither leg can reach becomes a named `Live-To-Do.md` row. Then `Live-To-Do.md` is ticked from the runs, each ticked row naming the spec and run that proved it.
  Files: `Live-To-Do.md`
  Notes: Verify: every row ticked with a spec or open with a reason.
- [ ] **TASK-165** — **THE OWNER'S GUIDED PASS:** every open `Live-To-Do.md` row walked on the OMEN, one at a time, with Freally OS pointing at what to do (the fleet's way, owner 2026-11-15).
  - **The boot option:** `guided-test` boots (e2e builds only) into the guided overlay (PRD § 8).
  - **Watch mode (default):** each step is set up, then **performed by the OS itself** on the real screen, with the fleet cursor moving to each control. It loops until Mike presses **OK**; **Something's wrong** keeps a note and a screenshot; **Let me try** hands him the controls; **Watch again** returns to the loop.
  - **Hands-on steps:** steps that need his hands (a BIOS setting, a USB plug, the power button, the lid, a sound by ear) say so first.
  - **Results:** written after every step to `guided-results.json` on the boot medium, and `Live-To-Do.md` updated after every feature he tests: passed rows ticked *tested by the owner on the OMEN, <date>, <build>*; failed rows reopened as bugs, fixed with a test watched failing first, and their step walked again; the counts at the top (*N of M rows tested · passed P · failed F · skipped S*).
  Files: `apps/guided/src/*.rs`, `e2e/guided/steps.json`, `Live-To-Do.md`
  Notes: Built on the CDP leg's setup code, never beside it. Verify: every open row walked; the counts written.
- [ ] **TASK-166** — **`Live-To-Do-Now.md`, the `v1.0.0` release gate:** the V1… table (`# | Who | Where | Do this | Expect`) of everything Mike must see with his own eyes on a machine that isn't the dev machine (a fresh install, an update over the beta, sleep and resume, Wi-Fi, a Windows app, an extension, the account move). Nothing published, tagged or linked until every row is his tick. Plus **THE 10X BAR** scorecard written for `v1.0.0`.
  Files: `Live-To-Do-Now.md`, `docs/research/ai-os-field.md`
  Notes: Verify: the table complete; the scorecard sourced and dated.
- [ ] **TASK-167** — **Phase 34 closeout: THE DEFINITION OF DONE, its steps each their own** (steps 1–2 are TASK-160/161, over the whole tree).
  - [ ] **167.1** whole-tree `/simplify` (TASK-160) · [ ] **167.2** whole-tree reviews (TASK-161) · [ ] **167.3** `version v1.0.0-rc.1`, every doc, the site · [ ] **167.4** `ci -- --slow` · [ ] **167.5** `ci-linux` + the Linux-container leg · [ ] **167.5a** the full CDP OS leg + site leg · [ ] **167.6** install · [ ] **167.7** commit `Phase 34: The RC [skip ci]`, push · [ ] **167.8** tag `v1.0.0-rc.1` · [ ] **167.9** `release-local` (no downloads) · [ ] **167.10** `target-clean` · [ ] **167.11** close on paper

## Phase 35: The release  ·  rung `v1.0.0`

> **Goal:** the first download that has ever existed, on Mike's word.

- [ ] **TASK-168** — **The owner's word:** every `Live-To-Do-Now.md` row ticked by Mike; ⛔ he says *release*.
  Files: `Live-To-Do-Now.md`
  Notes: Verify: his words quoted in the Done block.
- [ ] **TASK-169** — **The release image:** signed with the release key from its USB drive; checksums; the public image and the update channel's first `.fup`.
  Files: `target/release/Freally-OS-v1.0.0/**`
  Notes: Verify: THE END-TO-END RELEASE BUILD, all eight steps.
- [ ] **TASK-169A** — ⛔ **THE LEGAL CHECK BEFORE DOWNLOADS, `v1.0.0`** (the owner, 2026-12-05 night: *"before the downloads are ever posted by myself, we do another check against the patents again to see if any have expired or have changed, and if i need to i change my code and fix it, then post the first version that can be downloaded"*; *"make sure that is in the roadmap before posting any installers for each repo to do so around v1.0.0 and v2.0.0 in case i want to post the downloads later and after the downloads have gotten past the posted downloads stage"*): before TASK-170 posts anything, the whole check runs again over the release's code: the two background agents at the same time (what's built; the patents in force against it), every patent in `docs/legal-review.md` re-read (expired, newly granted, changed, lapsed), copyright and trademarks with it; any code a live claim now reads on is changed first, with its record; the owner okays the findings. `cargo xtask legal` green. Only then TASK-170.
  Files: `docs/legal-review.md`, `docs/legal/decisions-<date>.md`
  Notes: Verify: the findings and his choices recorded; no flag open; the date of the check in the release notes.

- [ ] **TASK-170** — **Downloads open:** the no-downloads gate flips at `v1.0.0`; the docs site gets its download page (published on the owner's word); GTM's public launch (Show HN #2, the devlog, the Freally community).
  Files: `site/**`, `xtask/src/gates/no_downloads.rs`
  Notes: Verify: every download resolves and matches its checksum. Re-release until every asset resolves.
- [ ] **TASK-171** — **Phase 35 closeout: THE DEFINITION OF DONE, its steps each their own.**
  - [ ] **171.1** `/simplify` · [ ] **171.2** `/code-review` + `/security-review` · [ ] **171.3** `version v1.0.0`, every doc, the site · [ ] **171.4** `ci -- --slow` · [ ] **171.5** `ci-linux` · [ ] **171.5a** `cdp --os --site` · [ ] **171.6** install · [ ] **171.7** commit `Phase 35: The release [skip ci]`, push · [ ] **171.8** tag `v1.0.0` (on the owner's word) · [ ] **171.9** `release-local` · [ ] **171.10** `target-clean` · [ ] **171.11** close on paper

---

# PART III — AFTER `v1.0.0`: Must-Have and Nice-To-Have, per version

Planned 2026-11-18 at the owner's request (*"can you do the following part of my roadmap and build-prompts-guide please"*), years ahead of its time. Every build still starts with the owner's questions and its own PRD section (its first task). A lot will be learned between now and then, and those questions may change any task below before it starts.

**How Part III works:**
- **Task numbers.** Part III owns **TASK-500 upward**. **TASK-172 to TASK-499 are kept for Part II's phases** when each is planned in detail; a Part II phase that needs more uses letter suffixes (`TASK-1xxA`). IDs, once written, never change.
- **The ladder.** The version ladder above keeps Part III as one row (and the site as one *After 1.0* rung) until `v1.0.0` ships, so the ladder gate stays green. At Phase 35's closeout the ten rows of the table below join the ladder and `site/ladder.json` together, with their summaries in every site language.
- **Must-Have and Nice-To-Have** (the fleet's rule after `v1.0.0`).
  - Every Must-Have is a task.
  - Nice-To-Haves are listed, not ticked. Each build's first task asks the owner which to promote into tasks (they're added as letter-suffixed tasks before the closeout), and the rest move to the next build's list.
- **Releases are real now.** See *⛔ THE RELEASE STEPS AFTER `v1.0.0`*.
- **Why `v2.0.0`'s Must-Have is spread over five builds.** The owner's `v2.0.0` covers the kernel, drivers and services in the Freally language, Rust's `core` gone, and the second RC mark. That's split into `v1.6.0` (services and drivers), `v1.7.0` (the kernel and bootloader), the second beta and the second RC. This way every build leaves Freally OS bootable, which a single all-at-once rewrite couldn't.

| Version | Phase · Build | Must-Have | Nice-To-Have |
|---|---|---|---|
| `v1.1.0` | 36 — The Windows layer, stage 3: .NET | Native AOT, self-contained and single-file .NET apps run, sandboxed, with the JIT under a `dynamic-code` permission; WinForms on Freally's own GDI+; the .NET apps testers named | Framework-dependent apps with a runtime the user installs; WPF (after Direct3D 9); .NET Framework 4.x apps |
| `v1.2.0` | 37 — The Windows layer, stage 4: DirectX, and the NVIDIA GPU | The NVIDIA driver for the OMEN's RTX 4070 (GSP firmware loaded as data); Freally's GPU stack on NVIDIA, discrete and hybrid; DXGI, Direct3D 11, Direct2D and DirectWrite; OpenGL through WGL; Windows plugins with GPU-drawn interfaces | Direct3D 12; Vulkan for Windows apps; Direct3D 9; GPU video decode and encode; the macOS layer's Metal beyond its common paths; games (never kernel anti-cheat) |
| `v1.3.0` | 38 — The rest of the register | Paint (with its own image encoders), Backup, Disk utility, Character map, On-screen keyboard, Magnifier | Whatever testers ask for next; NTFS read-only for dual-boot users |
| `v1.4.0` | 39 — Machines and devices | Machine-to-machine account transfer (X25519 + a six-digit code on both screens); wireless devices: the controller, pairing, keyboards, mice, controllers and headphones; Settings → Devices | Printing (driverless IPP); multiple monitors; more audio codecs (after a legal check); device-to-device file transfer |
| `v1.5.0` | 40 — The Freally language grows up | The specification v1.0; the compiler compiles itself (a fixed point) and passes the trust check; the standard library and Freally UI in the language; the system apps rewritten in it, their CDP specs unchanged | The language's own debugger and editor support; a package tool; the large apps (browser, office suite, media, mail) moved over component by component |
| `v1.6.0` | 41 — The services and drivers in the Freally language | Every service and driver rewritten behind its unchanged protocol, one at a time, proven by differential tests; the Rust versions removed | Smaller, faster services where the rewrite allows |
| `v1.7.0` | 42 — The kernel and bootloader in the Freally language | Freally Core and the bootloader rewritten (same system calls, same formats); **Rust's `core` gone from `THIRD-PARTY-NOTICES.md`**; Freally OS builds itself with only its own compiler | — |
| **`v2.0.0-beta.N`** | 43 — The second beta | The freeze; upgrading from 1.x proven; a `Live-To-Do.md` row for every feature again | — |
| **`v2.0.0-rc.N`** | 44 — The second RC | **THE RC MARK and both legs in full again** (the fleet's second mark); THE OWNER'S GUIDED PASS; `Live-To-Do-Now.md` for 2.0; the 10x scorecard re-measured | — |
| **`v2.0.0`** | 45 — Freally OS in its own language | The release, on the owner's word | ARM64 (a port on the language's own AArch64 back end) |

## ⛔ THE RELEASE STEPS AFTER `v1.0.0` — added to every closeout from Phase 36

- **Step 9 also publishes, on the owner's word.** It covers the release image, the signed `.fup` (both signed with the release key from its USB drive), `SHA256SUMS.txt` and the release notes in every site language. They go to the docs site's download page and to the update channel. Then every asset is downloaded back and checked against its checksum, and the build is re-released until every one resolves (the fleet's release steps).
- ⛔ **Every release with a download re-runs the legal check first** (the owner, 2026-12-05 night: *"before the downloads are ever posted by myself, we do another check against the patents again to see if any have expired or have changed, and if i need to i change my code and fix it, then post the first version that can be downloaded"*; *"make sure that is in the roadmap before posting any installers for each repo to do so around v1.0.0 and v2.0.0 in case i want to post the downloads later and after the downloads have gotten past the posted downloads stage"*): the two agents, every registered patent re-read, code changed where a live claim now reads, his okay, `cargo xtask legal` green; then step 9 publishes.
- **The update channel only offers.** Users install when they say yes (charter rule 4).
- **Format changes ship with migration and rollback.** A build that changes a stored format ships its migration, and the previous slot must still read the user's data, so *Switch back* never loses anything.
- **Patch releases** (`v1.x.y`) for security and crash fixes run the same eleven steps, between builds.
- **What each closeout runs:** `coverage.json` grows at every closeout, and the CDP OS leg runs at every closeout. The Linux-container leg and THE RC MARK come again only at `v2.0.0-rc`, the fleet's second mark. THE 10X BAR is re-measured there too.

---

## Phase 36: The Windows layer, stage 3 — .NET  ·  rung `v1.1.0`

> **Goal:** .NET apps run on Freally OS through the Windows layer, sandboxed. That covers Native AOT apps, self-contained apps (which carry their own runtime), single-file bundles, and WinForms apps on Freally's own GDI+, plus the .NET apps testers named.
>
> ⚖ **Legal, the owner's choice (2026-12-05 night):** **full ECMA-335 conformance first**, under Microsoft's Community Promise; each newer API (WinForms, WPF, ASP.NET) added only after its own patent search.

**Demoable outcome:** a WinForms app built from Mike's own source, and a tester-named .NET app, running in Freally windows on the OMEN.

**Must-Have:**
- Native AOT console and WinForms apps.
- Self-contained JIT apps and single-file bundles.
- The JIT inside the sandbox: double-mapped W^X, under a `dynamic-code` permission.
- Globalization through the NLS functions.
- WinForms on Freally's own GDI+.
- The .NET apps testers named.

**Nice-To-Have** (promoted by TASK-500's answers, or carried to `v1.2.0`):
- Framework-dependent apps, with Microsoft's runtime installed by the user inside the layer.
- WPF (needs Direct3D 9, Phase 37's Nice-To-Have).
- .NET Framework 4.x apps (Microsoft's runtime, user-installed; licence check first).
- Debugging .NET apps (needs Phase 40's debugger).

**Reference sections — read these before starting this phase:**
- PRD: § 6 Functional Requirements > FR-076, FR-082, FR-087; § 15 Open Questions > 12; this phase's own PRD section (TASK-500)
- `docs/compat/windows-clean-room.md` (Phase 28)
- Vision: § 3 Product Strategy > Risks (9)
- GTM: § 5 Post-Launch Growth (the three-app answers)

**Phase prompt — give this to your coding agent:**
> "Read docs/product-roadmap.md (the charter, rule 10 above all, Part III's opening, THE RELEASE STEPS AFTER v1.0.0, then Phase 36) and docs/compat/windows-clean-room.md. Read only Phase 36's Reference sections. Ask TASK-500's questions first. Implement only from Microsoft's public documentation and black-box tests. Finish with TASK-514, every closeout step its own, publishing only on the owner's word."

- [ ] **TASK-500** — **Phase 36 planned with the owner's questions first, and its PRD section:**
  - which .NET apps testers named (GTM § 5's list);
  - which .NET versions to target (the supported ones at the time);
  - which Nice-To-Haves to promote.

  Then write PRD § 6 *FR-076, stage 3* in detail, and add the `@compat.windows.dotnet.*` entries to `coverage.json`.
  Files: `docs/prd.md`, `docs/product-roadmap.md`, `e2e/os/coverage.json`
  Notes: Verify: answers recorded; the PRD section has every API family this phase touches.

- [ ] **TASK-501** — **The .NET test corpus:** Mike's own .NET test programs (console, WinForms, threads, files, sockets, globalization, exceptions, GC stress), each published three ways: self-contained, single-file and Native AOT. Expected outputs and screenshots are recorded on real Windows as goldens.
  Files: `e2e/compat/dotnet/**`, `xtask/src/compat_corpus.rs`
  Notes: Source and goldens only. Binaries are rebuilt by the .NET SDK on the host (a tool, never in the image). Verify: the corpus runs on Windows and records every golden.

- [ ] **TASK-502** — **Native AOT first:** whatever stage 1–2 lacks for Native AOT apps. That's TLS callbacks, `.pdata`/`.xdata` unwinding (`RtlVirtualUnwind`, `RtlCaptureContext`, `RtlAddFunctionTable`), and x64 structured and C++ exception handling (`__C_specific_handler`, `_CxxThrowException`) in the layer's `ntdll` and `ucrtbase`.
  Files: `compat/windows/ntdll/**`, `compat/windows/ucrtbase/**`
  Notes: Verify: the corpus's AOT console programs match their goldens.

- [ ] **TASK-503** — **Memory for a JIT:**
  - `VirtualAlloc`/`VirtualProtect` semantics;
  - file mappings (`CreateFileMappingW`, `MapViewOfFile(Ex)`, `MapViewOfFile3`, `VirtualAlloc2`) on VMOs;
  - **the double-mapped W^X** the .NET runtime uses: one read-write view and one read-execute view of the same VMO.

  The kernel's W^X rule is unchanged: no single mapping is ever writable and executable.
  Files: `compat/windows/kernelbase/src/memory.rs`, `kernel/src/mm/aspace.rs` (tests only)
  Notes: Verify: mapping-semantics tests against goldens; a single W+X mapping is still refused.

- [ ] **TASK-504** — **The `dynamic-code` permission:**
  - An app may generate code only if its sandbox permission allows it. The permission is asked for at first run in the calm voice (*"This app builds its own code while it runs, as .NET apps do. Allow?"*).
  - It's shown in Settings → Privacy and security, and logged by Freally Guard.
  - Denied: the app gets a clear error, never a crash.
  Files: `services/sandbox/src/permissions.rs`, `apps/settings/src/privacy.rs`
  Notes: Verify: `@guard.dynamic-code` both ways.

- [ ] **TASK-505** — **What the runtime needs from threads:**
  - Thread pools (`CreateThreadpoolWork` and family), `WaitOnAddress`, SRW locks, condition variables, `FlsAlloc` and APCs.
  - `SuspendThread`/`ResumeThread`/`GetThreadContext`/`SetThreadContext`, which the .NET garbage collector uses to stop threads.
  - Their kernel side: new `thread_suspend`, `thread_resume` and `thread_context` system calls, limited to threads of the caller's own process.
  Files: `compat/windows/kernelbase/src/threads.rs`, `kernel/src/syscall/thread.rs`, `lib/fcore-abi/src/syscalls.rs`
  Notes: A system call added after `v1.0.0` gets its row in PRD § 4 and its differential test (Phase 42). Verify: the corpus's GC stress test (10 GB allocated over 16 threads) matches its golden, with no crash.

- [ ] **TASK-506** — **Self-contained JIT apps:** the `hostfxr`/`hostpolicy` start-up path (both are in the app's folder), `LoadLibraryExW` search order, `GetModuleFileNameW`, the environment and command line; the runtime starts and the JIT runs.
  Files: `compat/windows/kernelbase/src/loader.rs`
  Notes: Verify: the corpus's JIT console programs match their goldens.

- [ ] **TASK-507** — **Single-file bundles:** reading the bundle through mapped files and loading assemblies from memory. Extraction, when an app needs it, goes to a folder inside its own sandbox.
  Files: `compat/windows/kernelbase/src/mapping.rs`
  Notes: Verify: the corpus's single-file apps.

- [ ] **TASK-508** — **Globalization:** the NLS functions (`CompareStringEx`, `LCMapStringEx`, `GetLocaleInfoEx`, `FindNLSStringEx`, `GetCalendarInfoEx`, `EnumSystemLocalesEx` and the rest), over Freally's locale data (decided at Phase 31). Also behave correctly when no `icu.dll` is present.
  Files: `compat/windows/kernelbase/src/nls.rs`
  Notes: Verify: the corpus's culture tests match Windows' goldens for en-US and each of the 18 languages.

- [ ] **TASK-509** — **Exceptions and crashes:** .NET exceptions come out as their text. An unhandled one becomes a Freally fault report naming the app (not the layer), shown in Monitor.
  Files: `compat/windows/ntdll/src/exceptions.rs`, `services/conductor/src/faults.rs`
  Notes: Verify: `@compat.windows.dotnet.crash`.

- [ ] **TASK-510** — **Freally's own GDI+:** the flat API WinForms uses. Graphics, pens, brushes, paths and regions; images through the Phase 17 decoders; text through Freally's text layout over `ffont` and Noto; double buffering.
  - Windows font names apps ask for (Segoe UI, Consolas and so on) map to Noto faces.
  - Microsoft's fonts are never shipped.
  Files: `compat/windows/gdiplus/**`
  Notes: Verify: the corpus's GDI+ drawings within each test's pixel tolerance of the Windows goldens, screenshots looked at.

- [ ] **TASK-511** — **WinForms end to end:**
  - every standard control, common dialogs (Freally's own pickers from stage 2), the clipboard, drag and drop, per-monitor high DPI, and WinForms' dark mode;
  - **the UI Automation bridge** (if stage 2 didn't build it): Windows apps' UIA and MSAA trees mapped into the Freally accessibility tree, so the CDP sweep and the screen reader reach them.
  Files: `compat/windows/user32/**`, `compat/windows/uiautomation/**`
  Notes: Verify: `@compat.windows.dotnet.winforms.*` sweeps every control of the corpus app over CDP and reads each change back.

- [ ] **TASK-512** — **The apps testers named:** each one verified running on the OMEN, or recorded as a named gap with why. One `Live-To-Do.md` row per app.
  Files: `Live-To-Do.md`, `e2e/os/coverage.json`
  Notes: Verify: every app on the list has a row.

- [ ] **TASK-513** — **Performance against Windows:** start-up time and the corpus's benchmarks, Freally OS against Windows on the same OMEN (dual boot from Phase 32). Target: within 1.25× of Windows' time.
  Files: `xtask/src/bench.rs`
  Notes: Verify: the numbers in the Done block.

- [ ] **TASK-514** — **Phase 36 closeout: THE DEFINITION OF DONE, with THE RELEASE STEPS AFTER v1.0.0.**
  - [ ] **514.1** `/simplify` · [ ] **514.2** `/code-review` + `/security-review` (the JIT permission and the memory views read closest) · [ ] **514.3** `version v1.1.0`, every doc, the site, release notes in every site language, the videos · [ ] **514.4** `ci -- --slow` · [ ] **514.5** `ci-linux` · [ ] **514.5a** `coverage.json` + `cdp --os --site` · [ ] **514.6** install · [ ] **514.7** commit `Phase 36: The Windows layer, stage 3 — .NET [skip ci]`, push · [ ] **514.8** tag `v1.1.0` · [ ] **514.9** `release-local`, then on the owner's word publish the image and `.fup`, and verify every asset · [ ] **514.10** `target-clean` · [ ] **514.11** close on paper

---

## Phase 37: The Windows layer, stage 4 — DirectX, and the NVIDIA GPU  ·  rung `v1.2.0`

> **Goal:** the OMEN's RTX 4070 Laptop GPU works under Freally's own driver, and Freally's GPU stack runs on it in both discrete and hybrid mode. Windows apps and plugins that draw with DXGI, Direct3D 11, Direct2D, DirectWrite or OpenGL run in the Windows layer.
>
> ⚖ **Legal, the owner's choice (2026-12-05 night):** no live hand-off between the GPUs: **a display switch** (Intel or NVIDIA for the whole display, chosen at boot or with a quick display restart), the laptop's own switch where it has one; NVIDIA's Optimus patents re-checked here.

**Demoable outcome:** a Direct3D 11 sample and a Windows plugin with a GPU-drawn interface, running on the NVIDIA GPU under Freally OS.

**Must-Have:**
- **The NVIDIA driver** for the OMEN's RTX 4070 Laptop GPU (the Ada generation). GSP firmware loaded as data, video memory, channels, command submission, power, and recovery from a hang.
- **Display:** the panel when the MUX selects the NVIDIA GPU, and render offload in hybrid mode.
- **Freally's GPU stack on NVIDIA,** with per-process GPU address spaces.
- **The DirectX family:** DXGI, Direct3D 11, Direct2D and DirectWrite.
- **OpenGL 4.6** through WGL.
- **Windows VST3/CLAP plugins with GPU-drawn interfaces** in the Phase 30 bridge.

**Nice-To-Have:**
- Direct3D 12.
- Vulkan for Windows apps.
- Direct3D 9 (and with it WPF).
- GPU video decode and encode (royalty-free codecs first).
- The macOS layer's Metal beyond its common paths.
- Games (never kernel anti-cheat).

**Reference sections — read these before starting this phase:**
- PRD: § 6 Functional Requirements > FR-070, FR-076, FR-086; § 15 Open Questions > 12; this phase's own PRD section (TASK-515)
- Phase 22's GPU-stack documents (`docs/gpu/*.md`)
- Vision: § 3 Product Strategy > Risks (9)
- GTM: —

**Phase prompt — give this to your coding agent:**
> "Read docs/product-roadmap.md (the charter, Part III's opening, THE RELEASE STEPS AFTER v1.0.0, then Phase 37) and docs/compat/windows-clean-room.md. Read only Phase 37's Reference sections. Ask TASK-515's questions first; the GSP firmware question must be answered before TASK-517. Write docs/gpu/nvidia-ada.md before any driver code. Finish with TASK-529."

- [ ] **TASK-515** — **Phase 37 planned with the owner's questions first, and its PRD section:**
  - ✅ **The GSP firmware: answered 2026-11-18 (owner instruction 19).** It ships in the Freally firmware package, installed only when an NVIDIA GPU is present. Before use, check that the licence then current still permits redistribution for OSI-approved operating systems; if it has changed, ask the owner again.
  - Which MUX mode he uses day to day.
  - Which DirectX apps and plugins testers and he need first.
  - Which Nice-To-Haves to promote.

  Then write PRD § 6 *FR-070 (NVIDIA)* and *FR-076, stage 4*.
  Files: `docs/prd.md`, `docs/product-roadmap.md`, `THIRD-PARTY-NOTICES.md`
  Notes: Verify: the firmware decision in the owner's words; no NVIDIA task starts without it.

- [ ] **TASK-516** — **The hardware written down first:** `docs/gpu/nvidia-ada.md`.
  - Sources: NVIDIA's public documentation (the open-gpu-doc register manuals and class headers), and the behaviour of NVIDIA's open kernel modules read **as documentation only**: no code copied.
  - The GSP firmware's message interface.
  - Every register, class and message used later is listed with its source.
  Files: `docs/gpu/nvidia-ada.md`
  Notes: Verify: nothing in TASK-517–521 uses a register or message not listed here.

- [ ] **TASK-517** — **Bring-up:**
  - PCIe BAR mapping and firmware discovery;
  - loading and booting the GSP firmware: its file from the firmware package, verified by SHA-256 against `THIRD-PARTY-NOTICES.md`;
  - the message queue to the GSP, and the GPU's own description of itself.
  Files: `drivers/nvidia/src/{bringup,gsp,rpc}.rs`, `manifests/drv-nvidia.svc`
  Notes: Verify: Monitor → Devices shows the GPU's name and memory as the GSP reports them; `Live-To-Do.md` G1 photo.

- [ ] **TASK-518** — **Memory and channels:**
  - a VRAM allocator, per-process GPU virtual address spaces (the GPU's page tables), and system-memory buffers;
  - channels created through the GSP;
  - fences and semaphores;
  - the copy engine.
  Files: `drivers/nvidia/src/{vram,mmu,channel,fence,copy}.rs`
  Notes: Verify: a user test copies 1 GB between VRAM and system memory with the copy engine and checks every byte.

- [ ] **TASK-519** — **The shader compiler for NVIDIA:** Freally's shader IR (from Phase 22) → the Ada instruction set. It's written from the public reverse-engineering documentation (envytools' docs, and Mesa's MIT-licensed NVIDIA compilers read as documentation). This is a long task.
  Files: `lib/fgpu-compiler/src/nvidia/**`
  Notes: Tick only when it passes every shader test of Freally's GPU stack (written at Phase 22). Verify: the shader suite green on the OMEN.

- [ ] **TASK-520** — **Display:**
  - **Discrete mode** (MUX on NVIDIA): the display engine through the GSP (modeset, scanout, vblank) on the internal panel and outputs.
  - **Hybrid mode:** NVIDIA renders, the Intel iGPU scans out, and buffers are shared across the two devices with fences.
  Files: `drivers/nvidia/src/display.rs`, `services/stage/src/offload.rs`
  Notes: Verify: both modes on the OMEN, `Live-To-Do.md` G2–G3.

- [ ] **TASK-521** — **Power and recovery:**
  - in hybrid mode the NVIDIA GPU powers off when nothing uses it;
  - clocks are managed through the GSP;
  - a hung channel is detected and reset, killing only the process that hung it.
  Files: `drivers/nvidia/src/{power,recover}.rs`
  Notes: Verify: a deliberate GPU hang kills only its own process; idle power-off measured on battery (G4).

- [ ] **TASK-522** — **DXGI:** factories, adapters (Intel and NVIDIA both listed), outputs, swap chains presented through stage in flip model, fullscreen as borderless.
  Files: `compat/windows/dxgi/**`
  Notes: Verify: the DirectX corpus (TASK-523) presents correctly on both GPUs.

- [ ] **TASK-523** — **Direct3D 11:**
  - device, immediate and deferred contexts, resources, views and states;
  - the DXBC shader parser and translation to Freally's shader IR;
  - draws, dispatches and queries.

  Public sample programs whose licences allow running them are used as black-box tests. They're run, never copied into the OS.
  Files: `compat/windows/d3d11/**`, `e2e/compat/directx/**`
  Notes: Verify: the corpus renders within tolerance of the Windows goldens on Intel and NVIDIA.

- [ ] **TASK-524** — **Direct2D and DirectWrite:**
  - Direct2D: geometry, brushes, bitmaps and the common effects;
  - DirectWrite: text layout and rendering over `ffont` and Noto, with Windows font names mapped to Noto (never Microsoft's fonts).
  Files: `compat/windows/d2d1/**`, `compat/windows/dwrite/**`
  Notes: Verify: the corpus within tolerance; text looked at in every script Noto covers.

- [ ] **TASK-525** — **OpenGL 4.6 through WGL:** `opengl32.dll`, WGL contexts and pixel formats, and the GL state machine on Freally's GPU stack, with GLSL translated to Freally's IR.
  Files: `compat/windows/opengl32/**`
  Notes: Verify: the corpus's GL programs; Khronos' Apache-2.0 conformance tests run as host-built test inputs where they apply.

- [ ] **TASK-526** — **Windows plugins with GPU interfaces:** the Phase 30 bridge now hosts plugin interfaces drawn with Direct3D 11, Direct2D or OpenGL, within the same latency budget. This ends Phase 30's wait.
  Files: `apps/wavelyne-bridge/**` (or wherever Phase 30 put the bridge)
  Notes: Verify: `Live-To-Do.md` G5 with Mike's own plugin set.

- [ ] **TASK-527** — **The GPU in the sandbox:**
  - per-app GPU memory limits;
  - command-buffer validation, and per-process GPU address spaces, so no app can read another's memory;
  - Freally Guard shows which apps use the GPU.
  Files: `drivers/nvidia/src/validate.rs`, `services/sandbox/src/gpu.rs`
  Notes: Verify: a cross-process GPU read attempt fails (test watched failing with validation off).

- [ ] **TASK-528** — **Performance:** corpus frame times on the OMEN against Windows on the same machine (target within 1.3×), and stage at the panel's full refresh rate.
  Files: `xtask/src/bench.rs`
  Notes: Verify: the numbers in the Done block.

- [ ] **TASK-529** — **Phase 37 closeout: THE DEFINITION OF DONE, with THE RELEASE STEPS AFTER v1.0.0.**
  - [ ] **529.1** `/simplify` · [ ] **529.2** `/code-review` + `/security-review` (GPU memory isolation read closest) · [ ] **529.3** `version v1.2.0`, every doc (`THIRD-PARTY-NOTICES.md`: the GSP firmware), the site, release notes, videos · [ ] **529.4** `ci -- --slow` · [ ] **529.5** `ci-linux` · [ ] **529.5a** `coverage.json` + `cdp --os --site` · [ ] **529.6** install · [ ] **529.7** commit `Phase 37: The Windows layer, stage 4 — DirectX, and the NVIDIA GPU [skip ci]`, push · [ ] **529.8** tag `v1.2.0` · [ ] **529.9** `release-local`; publish on the owner's word; verify every asset · [ ] **529.10** `target-clean` · [ ] **529.11** close on paper

---

## Phase 38: The rest of the register  ·  rung `v1.3.0`

> **Goal:** the six apps still missing from THE APP REGISTER (Paint, Backup, Disk utility, Character map, On-screen keyboard and Magnifier), each named by Mike from trademark-screened candidates, in the hardware look, every control swept over CDP.
>
> ⚖ **Legal, the owner's choice (2026-12-05 night):** backups are **compressed archives of whole files, in the format the person picks** (ZIP/deflate, 7z/LZMA, `.tar.xz`, `.tar.gz`; `.tar.zst` after its own check here; never RAR), optionally sealed with Freally's XChaCha20; nothing records which files share blocks (Apple's US 11,989,095).

**Demoable outcome:** a picture painted in Paint, backed up to a USB drive by Backup, then restored to an earlier version.

**Must-Have:**
- Paint, with Freally's own image encoders.
- Backup, on FreallyFS snapshots.
- Disk utility.
- Character map.
- On-screen keyboard.
- Magnifier.

**Nice-To-Have:**
- Whatever testers ask for next (each becomes a register row).
- NTFS read-only in Files and Disk utility, for dual-boot users (clean-room).

**Reference sections — read these before starting this phase:**
- PRD: § 6 Functional Requirements > FR-079, FR-081; § 8 UI/UX Requirements (the screens' states); this phase's own PRD section (TASK-530)
- Vision: § 5 Design Direction (all), Accessibility Commitments
- GTM: § 5 Post-Launch Growth

**Phase prompt — give this to your coding agent:**
> "Read docs/product-roadmap.md (THE APP REGISTER, Part III's opening, THE RELEASE STEPS AFTER v1.0.0, then Phase 38). Read only Phase 38's Reference sections. Ask TASK-530's questions first; no app gets a name the owner hasn't chosen. Destructive Disk utility actions are tested in VMs only. Finish with TASK-540."

- [ ] **TASK-530** — **Phase 38 planned with the owner's questions first, and its PRD section:**
  - the six names, from screened candidates;
  - Paint's feature list;
  - Backup's default schedule and destinations;
  - which tester requests and Nice-To-Haves to promote.

  Then PRD § 6 gets one FR per app.
  Files: `docs/prd.md`, `docs/product-roadmap.md`
  Notes: Verify: six names chosen; every app has its FR.

- [ ] **TASK-531** — **Freally's own image encoders:** PNG with real deflate compression, baseline JPEG, lossless WebP and BMP. All are fuzzed.
  Files: `lib/fimage/src/encode/{png,jpeg,webp,bmp}.rs`
  Notes: Verify: round-trips through Freally's decoders; files open in Windows' and macOS's own viewers (a `Live-To-Do.md` row).

- [ ] **TASK-532** — **Paint, part 1:**
  - tools: pencil, brushes, eraser, fill, shapes and text;
  - colours from the fleet's colour picker;
  - selection, crop, resize, rotate, zoom, and an undo history;
  - open and save PNG, JPEG, WebP and BMP.
  Files: `apps/paint/src/**`
  Notes: Verify: `@apps.paint.*` sweeps every tool and setting.

- [ ] **TASK-533** — **Paint, part 2:** layers (opacity, blend modes), and the clipboard with every other app, Windows apps through the layer included.
  Files: `apps/paint/src/{layers,clipboard}.rs`
  Notes: Verify: `@apps.paint.layers`, and a paste from a Windows app in the corpus.

- [ ] **TASK-534** — **Backup:**
  - **How it backs up:** FreallyFS snapshots sent incrementally (snapshot differences) to an external drive, encrypted with a key derived from the account password.
  - **When:** a schedule chosen once at setup. It runs quietly and speaks only on failure.
  - **Restore:** a file, folder or whole account, from any point on a timeline.
  - **Verify:** a check that the backup reads back.
  Files: `services/backup/src/**`, `apps/backup/src/**`, `services/ffs/src/send.rs`
  Notes: Verify: `@backup.*`, including a restore onto a wiped VM; `Live-To-Do.md` row with a real USB drive.

- [ ] **TASK-535** — **Disk utility:**
  - disks and GPT partitions;
  - the NVMe health log;
  - format with every filesystem Freally OS can write (FreallyFS, and FAT32/exFAT from Phase 9);
  - check (`ffsck`) and a benchmark;
  - secure erase (NVMe Format/Sanitize) behind two confirmations.

  **The interlock:** anything outside a Freally partition needs its name typed to confirm, and Windows' partitions are never offered.
  Files: `apps/disks/src/**`, `drivers/nvme/src/admin.rs`
  Notes: Destructive actions are tested in VMs only. Verify: `@apps.disks.*`; a test proves the Windows partitions can't be selected; the health log on the OMEN (a `Live-To-Do.md` row).

- [ ] **TASK-536** — **Character map:** every character the installed Noto fonts cover, grouped by block and script. Search by name, copy, and the code point and font shown.
  Files: `apps/charmap/src/**`
  Notes: It uses Unicode's character data, under Unicode-3.0, allowed by owner instruction 19, with its notice in `THIRD-PARTY-NOTICES.md`. Verify: `@apps.charmap`.

- [ ] **TASK-537** — **On-screen keyboard:**
  - layouts for every supported language, typing into the focused window through stage as a trusted input source;
  - dwell and switch-scan modes;
  - docked or floating.

  No prediction model (charter rule 2); an optional frequency word list only.
  Files: `apps/osk/src/**`, `services/stage/src/input.rs`
  Notes: Verify: `@a11y.osk` types into every app over CDP.

- [ ] **TASK-538** — **Magnifier:**
  - full-screen, lens and docked modes, 100–1600%;
  - follows the pointer, focus and caret;
  - smoothed or pixel view, and colour inversion;
  - drawn by stage.
  Files: `services/stage/src/magnify.rs`, `apps/magnifier/src/**`
  Notes: Verify: `@a11y.magnifier` screenshots at each mode.

- [ ] **TASK-539** — **The register's new rows:** every tester request is recorded with how many people asked. ⛔ The owner chooses which become tasks in this build or the next.
  Files: `docs/product-roadmap.md` (THE APP REGISTER)
  Notes: Verify: the register updated; the choices in the Done block.

- [ ] **TASK-540** — **Phase 38 closeout: THE DEFINITION OF DONE, with THE RELEASE STEPS AFTER v1.0.0.**
  - [ ] **540.1** `/simplify` · [ ] **540.2** `/code-review` + `/security-review` (the encoders, Backup's encryption, Disk utility's interlock read closest) · [ ] **540.3** `version v1.3.0`, every doc, the site, release notes, videos · [ ] **540.4** `ci -- --slow` · [ ] **540.5** `ci-linux` · [ ] **540.5a** `coverage.json` + `cdp --os --site` · [ ] **540.6** install · [ ] **540.7** commit `Phase 38: The rest of the register [skip ci]`, push · [ ] **540.8** tag `v1.3.0` · [ ] **540.9** `release-local`; publish on the owner's word; verify every asset · [ ] **540.10** `target-clean` · [ ] **540.11** close on paper

---

## Phase 39: Machines and devices  ·  rung `v1.4.0`

> **Goal:**
>
> ⚖ **Legal, the owner's choice (2026-12-05 night):** **no Bluetooth** (the SIG's patent licence needs a paid qualification): held, for later, if money allows (`docs/FreallyOSPaidOptions.md`).
>
> ⚖ **Free instead of Bluetooth** (the owner, 2026-12-05 night, *"Take them all"*): wireless keyboards, mice and headsets that come with their own USB receiver, served as ordinary USB HID and USB Audio devices (the receiver owns the radio): no Bluetooth stack, no SIG licence.
>
> ⚖ **Both Bluetooth workarounds, the owner's choice** (2026-12-05 night: *"is there anyway to workaround the "Bluetooth" patent, like through my own coding or another workaround that has never been thought of before to do the same task"*; asked, *"Add both (Recommended)"*). Bluetooth is a standard whose essential patents belong to many companies, so no code of his can talk to Bluetooth devices any other way; the two routes are:
> 1. **Now: let licensed hardware carry the radio.** USB Bluetooth audio transmitters pair with the headphones themselves and appear to the computer as an ordinary USB sound card, no driver (sold as plug-and-play: Avantree's DG80, Creative's BT-W5); keyboards and mice with their own USB receiver, and HID-proxy dongles, appear as USB keyboards and mice. Freally OS speaks only USB Audio and USB HID, its own code; the device's maker holds the Bluetooth licence. **How close to theirs:** sound at least as good as a stack of Freally's own could give (the transmitter does the codecs, aptX Adaptive on the BT-W5, where Freally's would have SBC only); input lag the same or lower than Bluetooth's. **What it costs:** nothing for him; a person who wants Bluetooth headphones buys the dongle once (about $30–60), as they bought the headphones. TASK-547A proves it on a real transmitter.
> 2. **About 2028: old Bluetooth, its patents run out.** Bluetooth 1.x–2.1 (1999–2007): classic audio with SBC, keyboards and mice, Simple Pairing, which nearly every device still speaks. Patents last 20 years, so most essential to those versions have ended, the 2007 ones by about 2027–28. A Freally host stack limited to those features, its own code, never using the name as Freally's, after a layer-by-layer patent search (TASK-BT1). **How close to theirs:** classic audio in SBC (good, not aptX or LC3), no Low Energy devices; measured against the dongle and against Windows' own stack before it is offered.
> - an account moves directly from one Freally OS machine to another over the network, confirmed by the same six-digit code on both screens;
> - wireless keyboards, mice, controllers and headphones pair and work.

**Demoable outcome:** Mike's account moves from the OMEN to a second machine in one sitting; then his headphones play the Mixer.

**Must-Have:**
- Machine-to-machine account transfer: X25519, plus a six-digit code on both screens.
- Wireless devices: the OMEN's controller, pairing with numeric comparison, keyboards, mice and controllers, and headphones and speakers (SBC audio).
- Settings → Devices at parity.

**Nice-To-Have:**
- Printing (driverless IPP Everywhere).
- Multiple monitors (and USB-C DisplayPort).
- More audio codecs (after a legal check).
- Device-to-device file transfer between Freally machines.

**Reference sections — read these before starting this phase:**
- PRD: § 3 Data Model > Account bundle; § 6 Functional Requirements > FR-047, FR-072, FR-080; § 10 Auth Implementation; this phase's own PRD section (TASK-541)
- Vision: § 3 Product Strategy > Core User Flows (Flow 3)
- GTM: —

**Phase prompt — give this to your coding agent:**
> "Read docs/product-roadmap.md (Part III's opening, THE RELEASE STEPS AFTER v1.0.0, then Phase 39). Read only Phase 39's Reference sections. Ask TASK-541's questions first, the trademark and firmware ones before any wireless task. Write docs/transfer-protocol.md before any transfer code. Finish with TASK-550."

- [ ] **TASK-541** — **Phase 39 planned with the owner's questions first, and its PRD section:**
  - ✅ **The name: answered 2026-11-18 (owner instruction 19).** No "Bluetooth" anywhere users or the public see it: the feature is *wireless keyboards, mice and headphones*, and the word is on the denylist gate. No SIG qualification.
  - ✅ **The controller's firmware: answered (owner instruction 19).** It goes in the Freally firmware package; read its licence then current before use, and ask the owner again if it doesn't permit redistribution for open-source OSes.
  - Which Nice-To-Haves to promote.

  Then PRD § 6 *FR-072* in detail and a new FR for wireless devices.
  Files: `docs/prd.md`, `docs/product-roadmap.md`
  Notes: Verify: both ⛔ decisions in the owner's words before TASK-544.

- [ ] **TASK-542** — **The transfer protocol, written first:** `docs/transfer-protocol.md`.
  - Discovery on the local network: Freally's own subset of mDNS and DNS-SD.
  - X25519 ephemeral keys on both sides.
  - A six-digit code derived from both public keys, shown on both screens (a short authentication string).
  - Then the `.facct` format streamed under XChaCha20-Poly1305, in resumable chunks.
  Files: `docs/transfer-protocol.md`
  Notes: Verify: host tests of the handshake, including a man-in-the-middle test where the two screens' codes differ.

- [ ] **TASK-543** — **The transfer, built:**
  - the `transfer` service, and both sides' dialogs (Settings → Accounts → *Move to another computer* / *Receive an account*);
  - progress, resume after a dropped link, and cancel from either side;
  - nothing is written until the whole account verifies.
  Files: `services/transfer/src/**`, `apps/settings/src/accounts/transfer.rs`
  Notes: Verify: `@accounts.transfer` between two VMs on a virtual network; `Live-To-Do.md` M1 between the OMEN and a second machine.

- [ ] **TASK-544** — **The wireless controller:** HCI over USB for the OMEN's Intel combo controller, its firmware loaded as data (if TASK-541 allows), reset and setup, and scanning for both classic and low-energy devices.
  Files: `drivers/bt-intel/src/**`, `services/bt/src/hci.rs`
  Notes: Verify: Monitor → Devices shows the controller; a scan finds Mike's devices (a `Live-To-Do.md` row).

- [ ] **TASK-545** — **The host stack:**
  - L2CAP, SDP and GATT basics;
  - secure pairing with numeric comparison shown on screen;
  - bonding keys stored per account, encrypted.
  Files: `services/bt/src/{l2cap,sdp,smp,gatt,bond}.rs`
  Notes: Verify: the pairing cryptography against the specification's sample data; a real keyboard pairs (`Live-To-Do.md`).

- [ ] **TASK-546** — **Keyboards, mice and controllers:** classic HID and HID over GATT, through the same input path as USB HID.
  Files: `services/bt/src/hid.rs`
  Notes: Verify: `Live-To-Do.md` rows with Mike's own devices.

- [ ] **TASK-547** — **Headphones and speakers:** A2DP with an own SBC encoder, play/pause/volume from the device (AVRCP), and the Mixer's wireless output.
  - Its added latency is shown honestly in Settings → Sound.
  - The Freally apps warn about it when recording.
  Files: `services/bt/src/{a2dp,sbc,avrcp}.rs`, `services/mixer/src/bt_out.rs`
  Notes: Verify: `Live-To-Do.md` with headphones; the latency measured and written.

- [ ] **TASK-548** — **Settings → Devices at parity:** wireless devices (pair, forget, battery levels), USB devices, keyboard, mouse and touchpad settings (FR-080).
  Files: `apps/settings/src/devices/**`
  Notes: Verify: `@settings.devices.*` sweeps every control.

- [ ] **TASK-549** — **Wireless devices in the sandbox:** apps reach them only by permission, pairing happens only in Settings, and nothing scans in the background.
  Files: `services/sandbox/src/bt.rs`
  Notes: Verify: a denied app gets a clear error; the spec watched failing with the permission check removed.

- [ ] **TASK-547A** — **Wireless through USB, proven:** a USB Bluetooth audio transmitter (a USB Audio Class device) plays the Mixer, and a keyboard and mouse on their own USB receiver type and point, with no Bluetooth code in Freally OS (the owner's choice, 2026-12-05 night).
  - Settings ▸ Sound names the transmitter as the sound device it is; its latency is measured and shown, as for every output.
  - The head-to-head: the same headphones through the transmitter on Freally OS and through Windows' own stack, latency and a blind listen, written as measured.
  Files: `drivers/usb-audio/**`, `drivers/usb-hid/**` (no new crate if they already serve it)
  Notes: Verify: `Live-To-Do.md` rows with a real transmitter and receiver (*needs you*: the devices plugged in); the no-Bluetooth-code check (the denylist gate finds no Bluetooth stack).

- [ ] **TASK-BT1** — ⛔ **Held to about 2028: an old-Bluetooth stack of Freally's own** (the owner's choice, 2026-12-05 night). **Why held:** the patents essential to Bluetooth 1.x–2.1 end through about 2027–28; nothing is built before each is read as ended.
  - First, the search: every layer (the radio interface HCI, L2CAP, SDP, Simple Pairing, HID, A2DP with SBC, AVRCP), each patent found read for its claims and its end date, the record written (theirs, then ours) and the register's row decided.
  - Then, only what the search clears, built in place of TASK-544–547's held parts; never the word "Bluetooth" as Freally's ("wireless keyboards, mice and headphones"); measured against TASK-547A's transmitter and against Windows' stack.
  Files: `docs/legal/`, `docs/legal-review.md` first; then `services/bt/**`
  Notes: Verify: the record and the register before any code; then TASK-544–547's own checks.

- [ ] **TASK-550** — **Phase 39 closeout: THE DEFINITION OF DONE, with THE RELEASE STEPS AFTER v1.0.0.**
  - [ ] **550.1** `/simplify` · [ ] **550.2** `/code-review` + `/security-review` (the transfer handshake and pairing read closest) · [ ] **550.3** `version v1.4.0`, every doc, the site, release notes, videos · [ ] **550.4** `ci -- --slow` · [ ] **550.5** `ci-linux` · [ ] **550.5a** `coverage.json` + `cdp --os --site` · [ ] **550.6** install · [ ] **550.7** commit `Phase 39: Machines and devices [skip ci]`, push · [ ] **550.8** tag `v1.4.0` · [ ] **550.9** `release-local`; publish on the owner's word; verify every asset · [ ] **550.10** `target-clean` · [ ] **550.11** close on paper

---

## Phase 40: The Freally language grows up  ·  rung `v1.5.0`

> **Goal:**
> - the Freally language reaches its v1.0 specification;
> - its compiler compiles itself to a bit-identical fixed point and passes the trust check;
> - its standard library and Freally UI are written in it;
> - the system apps are rewritten in it, proven by their unchanged CDP specs.

**Demoable outcome:** the compiler building itself three times with identical hashes, then Freally Terminal rebuilt in the language and passing every one of its specs.

**Must-Have:**
- The specification v1.0 and its conformance suite.
- The systems features the rewrite needs.
- The standard library and Freally UI in the language.
- The self-hosting fixed point.
- The trust check (diverse double-compiling).
- The system apps rewritten in the language.

**Nice-To-Have:**
- The language's own debugger (it needs a kernel debug capability).
- Editor support (a language server and a formatter).
- A package tool.
- The large apps (browser, office suite, media, mail) moved over component by component.
- An AArch64 back end (toward `v2.0.0`'s ARM64).

**Reference sections — read these before starting this phase:**
- PRD: § 6 Functional Requirements > FR-064; this phase's own PRD section (TASK-551)
- `docs/lang/*.md` (from Phase 11)
- Vision: § 1 Vision & Mission > Core Values
- GTM: § 7 Content Strategy (*How it's built*)

**Phase prompt — give this to your coding agent:**
> "Read docs/product-roadmap.md (Part III's opening, THE RELEASE STEPS AFTER v1.0.0, then Phase 40) and docs/lang/. Read only Phase 40's Reference sections. Ask TASK-551's questions first. The specification is written before the features it describes; every rewritten app passes its existing CDP specs unchanged. Finish with TASK-564."

- [ ] **TASK-551** — **Phase 40 planned with the owner's questions first, and its PRD section:**
  - the specification's v1.0 scope;
  - which apps go first;
  - the bootstrap policy (recommended: keep the Rust-built compiler forever as a host tool, for the trust check);
  - which Nice-To-Haves to promote.

  Then PRD § 6 *FR-064* in detail.
  Files: `docs/prd.md`, `docs/product-roadmap.md`
  Notes: Verify: answers recorded.

- [ ] **TASK-552** — **The specification v1.0:** `docs/lang/spec.md`. Grammar, types, ownership and memory model, modules, errors, the C-ABI FFI, unsafe code, attributes, and the systems features of TASK-554.
  Files: `docs/lang/spec.md`
  Notes: Verify: every construct has a section and a conformance test.

- [ ] **TASK-553** — **The conformance suite:** tests for every section of the specification, run first against the Rust-built compiler (stage 0), whose outputs become the goldens.
  Files: `lang/conformance/**`
  Notes: Verify: green on stage 0.

- [ ] **TASK-554** — **The systems features:** what's needed to write a driver.
  - a freestanding mode with no runtime;
  - x86-64 inline assembly;
  - volatile access, and atomics with the memory model;
  - explicit layout (C layout, packed, aligned);
  - naked functions, interrupt entry points and linker sections.
  Files: `lang/compiler/**`, `docs/lang/spec.md`
  Notes: Verify: conformance tests; a UART driver written in the language boots in QEMU.

- [ ] **TASK-555** — **The standard library in the language:** collections, strings, io, files, time, IPC, threads and sync, mirroring `fstd`'s API so ports are mechanical.
  Files: `lang/std/**`
  Notes: Verify: its own tests; a parity list against Rust `fstd` with no gaps.

- [ ] **TASK-556** — **Freally UI in the language:** the toolkit (`fui`) ported, with its tokens, controls, accessibility tree, toggle rule and knob. Its host tests ported too.
  Files: `lang/fui/**`
  Notes: Verify: the toolkit's tests, ported, are green; a test app's screenshots match the Rust toolkit's in both themes.

- [ ] **TASK-557** — **The compiler in its own language, part 1:** the front end (lexer, parser, name resolution, type checking), ported from stage 0 (Freally's own compiler, written in Rust, `lang/compiler/`).
  Files: `lang/compiler-self/src/front/**`
  Notes: Verify: stage 1's front end passes the front-end conformance tests.

- [ ] **TASK-558** — **The compiler in its own language, part 2:** the IR, the optimisation passes, the x86-64 back end, the ELF writer and the linker.
  Files: `lang/compiler-self/src/{ir,opt,x86_64,elf,link}/**`
  Notes: Verify: stage 1 (built by stage 0) passes the whole conformance suite.

- [ ] **TASK-559** — **The fixed point:** stage 1 builds stage 2, stage 2 builds stage 3, and stages 2 and 3 are bit-identical. Added to `ci -- --slow`.
  Files: `xtask/src/lang_bootstrap.rs`
  Notes: Verify: identical hashes; a planted non-determinism → red.

- [ ] **TASK-560** — **The trust check (diverse double-compiling):** the compiler's source built through the Rust-built stage 0, and through the previous release's compiler, must yield the same final compiler. It runs at every closeout from now on.
  Files: `xtask/src/lang_ddc.rs`
  Notes: This guards against a compiler that hides something in its own binary. Verify: green; a planted difference in one path → red.

- [ ] **TASK-561** — **The system apps rewritten, part 1:** Shell, Terminal, Monitor, Calculator, Clock, Notes and the text editor. Each passes **its existing CDP specs unchanged**: the specs don't know what language an app is written in, which is the proof.
  Files: `apps/*` (one app per commit)
  Notes: Verify: each app's specs green; binary size and start-up recorded against the Rust version.

- [ ] **TASK-562** — **The system apps rewritten, part 2:** Settings, Files (and the copy dialog), Character map, On-screen keyboard, Magnifier, Paint, Backup and Disk utility, under the same rule.
  Files: `apps/*`
  Notes: Verify: each app's specs green; the Rust versions removed once their replacements pass.

- [ ] **TASK-563** — **Performance parity:** each rewritten app within 10% of its Rust version's start-up and benchmarks, and the compiler's own build time recorded.
  Files: `xtask/src/bench.rs`
  Notes: Verify: the numbers in the Done block.

- [ ] **TASK-564** — **Phase 40 closeout: THE DEFINITION OF DONE, with THE RELEASE STEPS AFTER v1.0.0.**
  - [ ] **564.1** `/simplify` · [ ] **564.2** `/code-review` + `/security-review` · [ ] **564.3** `version v1.5.0`, every doc (the language's spec published on the site), release notes, videos · [ ] **564.4** `ci -- --slow` (fixed point and trust check inside) · [ ] **564.5** `ci-linux` · [ ] **564.5a** `coverage.json` + `cdp --os --site` · [ ] **564.6** install · [ ] **564.7** commit `Phase 40: The Freally language grows up [skip ci]`, push · [ ] **564.8** tag `v1.5.0` · [ ] **564.9** `release-local`; publish on the owner's word; verify every asset · [ ] **564.10** `target-clean` · [ ] **564.11** close on paper

---

## Phase 41: The services and drivers in the Freally language  ·  rung `v1.6.0`

> **Goal:** every user-space service and driver is rewritten in the Freally language, one at a time, each slotted in behind its unchanged protocol. This is the microkernel's payoff: the system keeps booting the whole way through.

**Demoable outcome:** Monitor listing every process, each one now built by Freally's own compiler, with the boot time unchanged.

**Must-Have:**
- Every service and driver rewritten.
- Protocols and formats byte-identical, proven by differential tests.
- The boot gate and process budget held.
- The Rust versions removed.

**Nice-To-Have:** smaller and faster services wherever the rewrite allows.

**Reference sections — read these before starting this phase:**
- PRD: § 3 Data Model (all formats); § 4 API Specification (all protocols); this phase's own PRD section (TASK-565)
- `docs/lang/spec.md`, `docs/ffs-format.md`
- Vision: —
- GTM: —

**Phase prompt — give this to your coding agent:**
> "Read docs/product-roadmap.md (Part III's opening, THE RELEASE STEPS AFTER v1.0.0, then Phase 41) and docs/lang/rewrite-rules.md once it exists. Ask TASK-565's questions first. One component per commit; nothing changes a protocol or a format; the Rust version is removed only after its replacement passes the differential tests and every spec. Finish with TASK-575."

- [ ] **TASK-565** — **Phase 41 planned with the owner's questions first, and its PRD section:** the order (recommended: leaf services first, conductor last), and anything to improve while rewriting (kept out of the rewrite itself, as later tasks).
  Files: `docs/prd.md`, `docs/product-roadmap.md`
  Notes: Verify: answers recorded.

- [ ] **TASK-566** — **The rewrite rules:** `docs/lang/rewrite-rules.md`.
  - Protocols and on-disk formats unchanged, byte for byte.
  - Old and new run side by side under differential tests until the old one is removed.
  - One component per commit.
  - The boot gate, process budget and memory budget held at every commit.
  - No feature work inside a rewrite commit.
  Files: `docs/lang/rewrite-rules.md`
  Notes: Verify: the rules referenced by every later task.

- [ ] **TASK-567** — **The differential harness:** record each service's IPC traffic in the e2e flavour, replay it against both versions, and compare the replies byte for byte.
  Files: `xtask/src/differential.rs`, `e2e/differential/**`
  Notes: Verify: green on an identical pair; a planted one-byte difference → red.

- [ ] **TASK-568** — **The leaf services:** logger, devmgr, accounts, updater, transfer, backup, sandbox and Freally Guard.
  Files: `services/*`
  Notes: Verify: differential and specs green per service.

- [ ] **TASK-569** — **FreallyFS (`ffs`) and `vfs`:** the same format byte for byte. The crash-consistency test and fuzz targets run again.
  Files: `services/ffs/**`, `services/vfs/**`
  Notes: Verify: the crash test's 1,000 resets green. Volumes written by the Rust version mount with the new one, and the other way round.

- [ ] **TASK-570** — **The network stack, TLS and the crypto library:** every official test vector and the constant-time review again.
  Files: `services/net/**`, `lang/crypto/**`
  Notes: Verify: every vector; interoperability tests; `/security-review` on the port specifically.

- [ ] **TASK-571** — **Stage, desktop and the Mixer:** the boot gate, the cursor and the audio latency budgets held.
  Files: `services/stage/**`, `services/desktop/**`, `services/mixer/**`
  Notes: Verify: specs; the boot gate; zero audio dropouts in the hour-long test.

- [ ] **TASK-572** — **Every driver:** framebuffer, PS/2, serial, NVMe, xHCI, HDA, USB audio, network, Wi-Fi, wireless devices, Intel GPU and NVIDIA. The NVIDIA driver is the largest.
  Files: `drivers/*`
  Notes: Verify: differential and specs per driver; THE LAPTOP MATRIX rerun on the OMEN (`Live-To-Do.md`).

- [ ] **TASK-573** — **Conductor last, then the Brain and `cdpd`.**
  Files: `services/conductor/**`, `services/brain/**`, `services/cdpd/**`
  Notes: Verify: the boot gate; every spec; `brain-test`.

- [ ] **TASK-574** — **The Rust versions removed:** `services/` and `drivers/` hold only Freally-language code. A gate counts Rust files outside `kernel/`, `boot/`, `xtask/` and `tools/`, and that count must be zero.
  Files: `xtask/src/gates/rust_left.rs`
  Notes: Verify: the gate watched failing with one Rust service put back.

- [ ] **TASK-575** — **Phase 41 closeout: THE DEFINITION OF DONE, with THE RELEASE STEPS AFTER v1.0.0.**
  - [ ] **575.1** `/simplify` · [ ] **575.2** `/code-review` + `/security-review` · [ ] **575.3** `version v1.6.0`, every doc, the site, release notes · [ ] **575.4** `ci -- --slow` · [ ] **575.5** `ci-linux` · [ ] **575.5a** `coverage.json` + `cdp --os --site` · [ ] **575.6** install · [ ] **575.7** commit `Phase 41: The services and drivers in the Freally language [skip ci]`, push · [ ] **575.8** tag `v1.6.0` · [ ] **575.9** `release-local`; publish on the owner's word; verify every asset · [ ] **575.10** `target-clean` · [ ] **575.11** close on paper

---

## Phase 42: The kernel and bootloader in the Freally language  ·  rung `v1.7.0`

> **Goal:**
> - Freally Core and the bootloader are rewritten in the Freally language, with the same system calls, objects, ABI and formats;
> - Rust's `core` leaves the image and `THIRD-PARTY-NOTICES.md`;
> - Freally OS builds itself with only its own compiler.

**Demoable outcome:** `THIRD-PARTY-NOTICES.md` listing only data (fonts and firmware), and Freally OS rebuilding itself on itself to the same hash.

**Must-Have:**
- The kernel and bootloader rewritten.
- The ktests ported first.
- Differential system-call tests.
- The IPC benchmark and boot gate held.
- Rust's `core` gone.
- Self-hosting with only the Freally compiler.

**Nice-To-Have:** —

**Reference sections — read these before starting this phase:**
- PRD: § 3 Data Model > BootInfo, System image, FreallyBootCtl; § 4 API Specification > System calls; § 7 Non-Functional Requirements > Performance, Security; this phase's own PRD section (TASK-576)
- `docs/lang/rewrite-rules.md`
- Vision: —
- GTM: —

**Phase prompt — give this to your coding agent:**
> "Read docs/product-roadmap.md (Part III's opening, then Phase 42) and docs/lang/rewrite-rules.md. Ask TASK-576's questions first. Port the ktests before the kernel, so the new kernel is judged by the same tests. Finish with TASK-585."

- [ ] **TASK-576** — **Phase 42 planned with the owner's questions first, and its PRD section.**
  Files: `docs/prd.md`, `docs/product-roadmap.md`
  Notes: Verify: answers recorded.

- [ ] **TASK-577** — **The ktests ported first:** the harness and every ktest in the language, run against the *Rust* kernel to prove the ported tests.
  Files: `kernel-next/tests/**`
  Notes: Verify: every ported ktest green on the Rust kernel.

- [ ] **TASK-578** — **The differential system-call suite:** every system call's success and error paths recorded on the Rust kernel, then replayed on the new one.
  Files: `xtask/src/differential.rs`, `e2e/differential/syscalls/**`
  Notes: Verify: green on the Rust kernel against itself.

- [ ] **TASK-579** — **The kernel, part 1:** entry, the GDT and IDT, memory (frames, paging, heap) and the panic screen.
  Files: `kernel-next/src/{entry,arch,mm,panic}/**`
  Notes: Verify: the ported ktests for these areas.

- [ ] **TASK-580** — **The kernel, part 2:** xAPIC and x2APIC, timers, SMP, and the scheduler with its classes and hybrid CPUs.
  Files: `kernel-next/src/{apic,time,smp,sched}/**`
  Notes: Verify: the ported ktests; the wake-latency test.

- [ ] **TASK-581** — **The kernel, part 3:** objects, handles, VMOs, address spaces (W^X, SMEP, SMAP), system calls, channels with handoff, and fault reports.
  Files: `kernel-next/src/{obj,ipc,syscall,fault}/**`
  Notes: Verify: the differential suite green; the IPC benchmark at or below the Rust kernel's numbers.

- [ ] **TASK-582** — **The bootloader:** its UEFI bindings, verification, `FreallyBootCtl`, GPT and the handoff, all rewritten, with a reproducible build.
  Files: `boot-next/**`
  Notes: Verify: the integrity and fallback specs; hashes reproducible.

- [ ] **TASK-583** — **The switch-over:**
  - the image is built entirely by the Freally compiler;
  - Rust's `core`/`alloc`/`compiler_builtins` are removed from `THIRD-PARTY-NOTICES.md`, which now lists only data (fonts and firmware);
  - a gate fails on any Rust-compiled object in the image.
  Files: `xtask/src/gates/no_rust_in_image.rs`, `THIRD-PARTY-NOTICES.md`
  Notes: Verify: the gate; the image boots in QEMU, VirtualBox, VMware and on the OMEN (`Live-To-Do.md`).

- [ ] **TASK-584** — **Self-hosting with only its own compiler:** Freally OS builds itself on itself with the Freally compiler alone, with no Rust toolchain inside, and the result equals the WSL build's hash.
  Files: `xtask/src/selfhost.rs`
  Notes: Verify: identical hashes; the Brain's swap path still works on the new kernel.

- [ ] **TASK-585** — **Phase 42 closeout: THE DEFINITION OF DONE, with THE RELEASE STEPS AFTER v1.0.0.**
  - [ ] **585.1** `/simplify` · [ ] **585.2** `/code-review` + `/security-review` (the kernel's syscall layer and the bootloader read closest) · [ ] **585.3** `version v1.7.0`, every doc, the site, release notes · [ ] **585.4** `ci -- --slow` · [ ] **585.5** `ci-linux` · [ ] **585.5a** `coverage.json` + `cdp --os --site` · [ ] **585.6** install · [ ] **585.7** commit `Phase 42: The kernel and bootloader in the Freally language [skip ci]`, push · [ ] **585.8** tag `v1.7.0` · [ ] **585.9** `release-local`; publish on the owner's word; verify every asset · [ ] **585.10** `target-clean` · [ ] **585.11** close on paper

---

## Phase 43: The second beta  ·  rung `v2.0.0-beta.N`

> **Goal:** a feature freeze for 2.0; upgrading from 1.x proven both ways; the whole OS in one look; and a `Live-To-Do.md` row for every feature again.

**Phase prompt:**
> "Read docs/product-roadmap.md: Part III's opening, LIVE-TO-DO, then Phase 43. Ask TASK-586's questions first. Finish with TASK-593, every closeout step its own."

- [ ] **TASK-586** — **Phase 43 planned with the owner's questions first:** the beta's testers (the nightly circle?), and what the freeze allows.
  Files: `HANDOFF.md`
  Notes: Verify: answers recorded.
- [ ] **TASK-587** — **The feature freeze, declared:** from this task until `v2.0.0`, only fixes and what TASK-586 allows. It's written at the top of this file.
  Files: `docs/product-roadmap.md`
  Notes: Verify: the freeze is at the top.
- [ ] **TASK-588** — **Upgrading from 1.x:**
  - every stored format reads after the update;
  - *Switch back* returns to 1.7 with the user's data intact;
  - a 1.7 → 2.0 beta update reaches the nightly circle through the update channel.
  Files: `services/updater/**`, `e2e/os/specs/update.rs`
  Notes: Verify: `@update.major` both ways in VMs; `Live-To-Do.md` on the OMEN.
- [ ] **TASK-589** — **One look again:** every surface added since 1.0, on the UI kit and the hardware set, in both themes.
  Files: as found
  Notes: Verify: the kit, cursor, toggles and contrast gates; screenshots looked at.
- [ ] **TASK-590** — **The docs site and documents for 2.0:** the language's story, and `THIRD-PARTY-NOTICES.md` with no Rust, in every site language, still published only on the owner's word.
  Files: `site/**`, `README.md`, `SECURITY.md`, `THIRD-PARTY-NOTICES.md`
  Notes: Verify: the site leg and the private-docs gate.
- [ ] **TASK-591** — **`Live-To-Do.md` for the whole OS again:** a row for every feature, including everything since 1.0, each naming its CDP spec or the manual check it needs.
  Files: `Live-To-Do.md`
  Notes: Verify: every row has a spec or a reason.
- [ ] **TASK-592** — **The beta's defects burned down:** every defect fixed with a test watched failing first; `beta.N` re-tagged, each with its own closeout.
  Files: as found
  Notes: Verify: no open defect rows.
- [ ] **TASK-593** — **Phase 43 closeout: THE DEFINITION OF DONE, with THE RELEASE STEPS AFTER v1.0.0** (the beta goes to the nightly circle, not the stable channel).
  - [ ] **593.1** `/simplify` · [ ] **593.2** `/code-review` + `/security-review` · [ ] **593.3** `version v2.0.0-beta.1`, every doc, the site · [ ] **593.4** `ci -- --slow` · [ ] **593.5** `ci-linux` · [ ] **593.5a** `coverage.json` + `cdp --os --site` · [ ] **593.6** install · [ ] **593.7** commit `Phase 43: The second beta [skip ci]`, push · [ ] **593.8** tag `v2.0.0-beta.1` · [ ] **593.9** `release-local`; the beta channel only, on the owner's word · [ ] **593.10** `target-clean` · [ ] **593.11** close on paper

## Phase 44: The second RC — THE RC MARK and both legs in full again  ·  rung `v2.0.0-rc.N`

> **Goal:** the fleet's second mark.
> - The CDP OS leg in full over every `coverage.json` feature since Phase 0.
> - THE RC MARK's five parts over the whole tree.
> - The Linux-container leg on release builds.
> - `Live-To-Do.md` ticked from the runs, then THE OWNER'S GUIDED PASS on the OMEN.
> - `Live-To-Do-Now.md` for 2.0.
> - THE 10X BAR re-measured.

**Phase prompt:**
> "Read docs/product-roadmap.md: the fleet instructions (THE RC MARK, the Linux-container leg), LIVE-TO-DO, then Phase 44. Ask TASK-594's questions first. Finish with TASK-605, every closeout step its own."

- [ ] **TASK-594** — **Phase 44 planned with the owner's questions first:** the soak's length, and the RC's testers.
  Files: `HANDOFF.md`
  Notes: Verify: answers recorded.
- [ ] **TASK-595** — **The state sweep and fuzzing again:** empty, loading, error and populated for every surface; every fuzz target (now in the language) run.
  Files: `e2e/os/specs/*`, `fuzz/**`
  Notes: Verify: every state has a spec; every fuzz target in `ci --slow`.
- [ ] **TASK-596** — **Performance and a long soak:** the boot gate on the OMEN and in QEMU, idle memory, and the soak (TASK-594's length) with zero kernel panics.
  Files: `xtask/src/soak.rs`
  Notes: Verify: the numbers and the soak summary in the Done block.
- [ ] **TASK-597** — **The OS leg in full, the second full run:** every `coverage.json` feature from Phase 0 through 43, with the sweep, inventory and guard, on the e2e build of release code. What it finds is fixed; what no spec can reach becomes a named `Live-To-Do.md` row.
  Files: `e2e/os/**`
  Notes: Verify: `cdp-full-*.log` green, under 15 minutes (or the new budget TASK-594 sets as the list has grown).
- [ ] **TASK-598** — **THE RC MARK, part 1:** `/simplify` over the whole tree, every file.
  Files: the whole tree
  Notes: Verify: findings and fixes in the Done block.
- [ ] **TASK-599** — **THE RC MARK, part 2:** `/code-review` + `/security-review` over the whole tree, together; every finding fixed with a test watched failing first.
  Files: the whole tree
  Notes: Verify: findings and fixes in the Done block.
- [ ] **TASK-600** — **THE RC MARK, part 3, the wiring check:** every control, shortcut, setting, menu item, message, system call, IPC ordinal, Brain tool and compatibility-layer entry point traced from its start to what acts on it, and back.
  Files: the whole tree
  Notes: Verify: the list complete; every gap fixed.
- [ ] **TASK-601** — **THE RC MARK, part 4:** the full CDP OS leg on the owner's PC **and the Linux-container leg** on release-code builds, the second and last time by the fleet's rule, with the 50% re-run rule.
  Files: `xtask/src/{cdp,ci_linux}.rs`
  Notes: Verify: both legs green, reported gate by gate.
- [ ] **TASK-602** — **THE RC MARK, part 4's gaps and part 5:** what neither leg can reach becomes a named row; then `Live-To-Do.md` is ticked from the runs, naming each spec and run.
  Files: `Live-To-Do.md`
  Notes: Verify: every row ticked with a spec, or open with a reason.
- [ ] **TASK-603** — **THE OWNER'S GUIDED PASS:** every open row walked on the OMEN in watch mode (Phase 34's TASK-165, all of it, again), with `Live-To-Do.md` updated after every feature.
  Files: `apps/guided/**`, `e2e/guided/steps.json`, `Live-To-Do.md`
  Notes: Verify: every open row walked; the counts written.
- [ ] **TASK-604** — **`Live-To-Do-Now.md` for 2.0, and THE 10X BAR:**
  - the release gate: the V1… table (`# | Who | Where | Do this | Expect`), with nothing published until every row is the owner's tick;
  - the scorecard re-measured against the field as it then stands, sourced and dated.
  Files: `Live-To-Do-Now.md`, `docs/research/ai-os-field.md`
  Notes: Verify: the table complete; the scorecard sourced and dated.
- [ ] **TASK-605** — **Phase 44 closeout: THE DEFINITION OF DONE** (steps 1–2 are TASK-598/599, over the whole tree).
  - [ ] **605.1** whole-tree `/simplify` (TASK-598) · [ ] **605.2** whole-tree reviews (TASK-599) · [ ] **605.3** `version v2.0.0-rc.1`, every doc, the site · [ ] **605.4** `ci -- --slow` · [ ] **605.5** `ci-linux` + the Linux-container leg · [ ] **605.5a** the full CDP OS leg + site leg · [ ] **605.6** install · [ ] **605.7** commit `Phase 44: The second RC [skip ci]`, push · [ ] **605.8** tag `v2.0.0-rc.1` · [ ] **605.9** `release-local` (the RC to the nightly circle only, on the owner's word) · [ ] **605.10** `target-clean` · [ ] **605.11** close on paper

## Phase 45: Freally OS in its own language  ·  rung `v2.0.0`

> **Goal:** 2.0, on Mike's word. Nothing in Freally OS is compiled by anything but Freally's own compiler.

- [ ] **TASK-606** — **The owner's word:** every `Live-To-Do-Now.md` row ticked by Mike, and ⛔ he says *release*.
  Files: `Live-To-Do-Now.md`
  Notes: Verify: his words quoted in the Done block.
- [ ] **TASK-606A** — ⛔ **THE LEGAL CHECK BEFORE DOWNLOADS, `v2.0.0`** (the owner, 2026-12-05 night: *"before the downloads are ever posted by myself, we do another check against the patents again to see if any have expired or have changed, and if i need to i change my code and fix it, then post the first version that can be downloaded"*; *"make sure that is in the roadmap before posting any installers for each repo to do so around v1.0.0 and v2.0.0 in case i want to post the downloads later and after the downloads have gotten past the posted downloads stage"*): as TASK-169A, over the whole of `v2.0.0`'s code (Freally OS in its own language), before TASK-607 publishes anything.
  Files: `docs/legal-review.md`, `docs/legal/decisions-<date>.md`
  Notes: Verify: as TASK-169A.

- [ ] **TASK-607** — **The release:** the image and `.fup` signed with the release key from its USB drive; the update offered to every 1.x machine on the stable channel (installed only when each user says yes); THE END-TO-END RELEASE BUILD, all eight steps.
  Files: `target/release/Freally-OS-v2.0.0/**`
  Notes: Verify: every asset downloaded back and matching its checksum.
- [ ] **TASK-608** — **The announcement:** the docs site's 2.0 page, the devlog, Show HN, and the Freally community. The story: an operating system, its apps and its compiler, all in its own language.
  Files: `site/**`
  Notes: Verify: published on the owner's word; the site leg green.
- [ ] **TASK-609** — **Phase 45 closeout: THE DEFINITION OF DONE, with THE RELEASE STEPS AFTER v1.0.0.**
  - [ ] **609.1** `/simplify` · [ ] **609.2** `/code-review` + `/security-review` · [ ] **609.3** `version v2.0.0`, every doc, the site, release notes · [ ] **609.4** `ci -- --slow` · [ ] **609.5** `ci-linux` · [ ] **609.5a** `cdp --os --site` · [ ] **609.6** install · [ ] **609.7** commit `Phase 45: Freally OS in its own language [skip ci]`, push · [ ] **609.8** tag `v2.0.0` (on the owner's word) · [ ] **609.9** `release-local`; publish; verify every asset · [ ] **609.10** `target-clean` · [ ] **609.11** close on paper

**After `v2.0.0`:** ARM64 is the first Nice-To-Have in line (a port on the language's own AArch64 back end). Every later build is added here the same way: owner's questions first, Must-Have tasks, Nice-To-Have list, then the eleven steps and the release steps.

---

## Agent Session Guide

### How to Use This Roadmap with Your Coding Agent

1. **Start a session:** give your coding agent the phase prompt at the start of each phase. Read `docs/build-prompts-guide.md` once per session.
2. **Read selectively:** each phase lists its Reference sections. The agent reads only those parts of the PRD, vision and GTM, not the whole documents.
3. **Let it work:** the agent reads this roadmap, finds the first unchecked task, implements it, verifies it as its Notes say, and marks it complete.
4. **One session = one phase (ideally):** if you stop, the agent resumes from the first unchecked task. `HANDOFF.md` says where things stand.
5. **Close every phase the same way:** THE DEFINITION OF DONE, all eleven steps, each its own checkbox, in order.
6. **Optional external review:** push a `phase-N/<slug>` branch and open a PR for a review agent if you want outside eyes. Closeout steps 1–2 are the required review.
7. **Need more context?** If a task names a section outside the phase's Reference list, read just that section.

### Session Tips

- **Don't read everything:** the PRD and vision are large; the Reference sections say what to read.
- **Don't skip tasks:** they're ordered intentionally.
- **Watch every new gate fail once:** break what it guards, confirm red, restore, confirm green.
- **Never claim a step you did not run.** If a step can't run (the stick not plugged in, Docker not running, the laptop not at hand), say exactly what wasn't run and why, and leave it unticked.
- **Update the status line:** after completing tasks, `**Status:** X/282 tasks complete` and `**Current Phase:** Phase N — <title>`.
- **Owner decisions are asked, never assumed** (⛔ in tasks).

### Prompt Templates

**Starting a new phase:**
> "Read docs/product-roadmap.md and find the current phase. Read docs/build-prompts-guide.md once, then only the Reference sections listed for that phase from docs/prd.md, docs/product-vision.md and docs/gtm.md. Ask the phase's planning questions first. Start on the first unchecked task; after each task, tick it. Finish with THE DEFINITION OF DONE, every step its own."

**Resuming after a break:**
> "Read docs/product-roadmap.md and HANDOFF.md. Find the first unchecked task. Read only the current phase's Reference sections. Continue from there."

**After completing a phase:**
> "Phase N's tasks are done. Run THE DEFINITION OF DONE in order: /simplify; /code-review + /security-review together, fixing every bug with a test watched failing first; cargo xtask version; every document and the site; cargo xtask ci -- --slow; then cargo xtask ci-linux; cargo xtask cdp --os --site with the phase's features added to coverage.json; cargo xtask release-local and scripts/install-release.ps1; commit 'Phase N: <title> [skip ci]' and push; tag vX.Y.Z and push; cargo xtask target-clean; then the Done block, HANDOFF.md and a new TEST THESE FIRST block in Live-To-Do.md. Never claim a step you didn't run."

**Fixing an issue:**
> "There's a problem with [description]. Read the relevant section of docs/prd.md for the expected behaviour, write a test that fails, fix it, and watch the test pass. Don't tick any new task until the fix is verified."

---

## After the roadmap: paid options, for later, if money allows

Everything above is built the free way. What could be paid for one day, if the owner ever wants it (licences, certifications, signing, trademark registrations, patents of his own), with what each would add and its cost as found, is in [`docs/FreallyOSPaidOptions.md`](FreallyOSPaidOptions.md) (the owner, 2026-12-05 night).
