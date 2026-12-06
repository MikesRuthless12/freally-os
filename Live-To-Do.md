# Freally OS — Live-To-Do

> ⛔ **Private** (house `.gitignore`), even though Freally OS's code is public.
>
> This is where CI's reach ends and yours begins: the real laptop, a BIOS setting, a USB stick in your hand, the key ceremony, a look. It works the way Freally Wavelyne's does:
> - **Newest first.** Every closeout adds a **TEST THESE FIRST — vX.Y.Z** block at the top, with what was installed (with its SHA-256), what it brought, what CDP already proved, and the numbered checks only you can do.
> - **Matrices below.** Each row is `☐` until you tick it `☑` with the date and build.
> - **At the beta** (Phase 33), this file gets a row for every feature. At the RC (Phase 34), the runs tick what they prove, THE OWNER'S GUIDED PASS walks the rest with you in watch mode, and `Live-To-Do-Now.md` becomes the `v1.0.0` release gate.
>
> **Counts:** 0 of 33 rows tested (you and the OMEN: 27 · VMs: 4 · testers: 2) · passed 0 · failed 0 · skipped 0

---

## ▶▶▶ TEST THESE FIRST — v0.8.0, signed (2026-12-06: the first release signed with your release key)

**Installed** (from `target\release\Freally-OS-v0.8.0\`, commit `1b100e2`, tag `v0.8.0`):
- the `FREALLYBOOT` stick (D:, label and marker checked) and `C:\Users\miken\Freally OS VMs\Freally-OS-v0.8.0\`: `BOOTX64.EFI` (`aa128c1d…c518180`) and `SYSTEM_A.FSI` (202 MB, `5d4f7d7e…7d97993`);
- the tester image `C:\Users\miken\Freally OS VMs\Freally-OS-v0.8.0-tester.img` (1154 MiB; SHA-256 starts `7327d5fc`), with its first boot's picture beside it.

**What it brought:** Phases 4–7 (the laptop, the Brain in developer builds only, FreallyFS and accounts, Settings and Files, updates from a file, the Calculator, the tester image), signed with the release key; a release bootloader now trusts that key alone and refuses anything else.

**What's proved (the logs in `~\.claude\ci-logs\Freally OS\`):** K5 on `main` (`…-1108-k5`): every flavour builds, validate says the bootloader embeds one key, release, and `@boot.release` sees the staging-signed build refused (UnknownKey). The signing (your window): `signed_with: release`, five boots to the title (1.86 s median), `@boot.release` on the signed image. `cargo xtask verify`: *Freally OS 0.8.0 (release), signed by the release key, 73 files*. The tester image's first boot: the data partition grown to 3,006 MiB, FreallyFS clean, Welcome (the window you saw: *"this looks sooooo GOOD!!!!"*).

**Only you can:**
1. ☐ **needs you (the laptop): boot the OMEN from `FREALLYBOOT`** (Secure Boot off, F9 boot menu): it is `v0.8.0` now, signed with your key. THE LAPTOP MATRIX rows (the native display, the keyboard, boot time).
2. ☐ **needs you (a VM): V1–V3**, the signed tester image in QEMU, VirtualBox and VMware, following `docs/TESTER-GUIDE.md` (the image above).
3. ☐ **needs you (a look):** the films in `Desktop\Havoc Software\Freally OS - specimens\videos\` (six, VP9): say OK, or what to change, before any goes on the site. Every film is also kept in the repository's `target\films\`, which the clean now keeps.
4. ☐ **needs you (your hands): B2**, the Brain demo (still open, below).
5. ☐ **needs you (two people): T1–T2**, the tester cold run, now that the image is signed.
6. ☑ **done (2026-12-06): the passphrase now shows one `*` per character** (your ask after the signing; Backspace takes one back). It's the same passphrase: the keys typed give the same bytes as before.

---

## ▶▶▶ TEST THESE FIRST — v0.9.0 (2026-12-06, Phase 8's closeout in progress: it stops at 188.6 for the signing sitting, after v0.8.0's)

**Installed:** nothing new yet: both releases are signed with the release key at one sitting (`v0.8.0`'s 120.6, then `v0.9.0`'s 188.6), with the key's drive and the FREALLYBOOT stick, each checked by its name first.

**What it brought:** Phase 8, the network and online updates: virtio-net and e1000/e1000e drivers; IPv4, DHCP, IPv6 with SLAAC, DNS and TCP, every line its own; a TLS 1.3 client and X.509; HTTP and the shell's `fetch` (developer and test images); online updates only when asked, an older update list refused; Settings ▸ Network and Monitor's Network tab. And tonight's fixes and copyright work (the changelog's Phase 8 and legal-review sections).

**What's proved so far (the runs' logs in `~\.claude\ci-logs\Freally OS\`):** the kernel tests 416 of 416 (`ci-local-only-20261206-0141-p8-ktests`); the soak's faults and the freeze guard in VMs (6 of 8, then the two reds fixed and green); the copy dialog's new words and `@shell.builtins` (3 of 3, 1.1 min); the films' specs (`@update.online` 27.6 s, the network four in 0.5 min); GitHub's Linux and macOS runners, 22 of 23 on both (the red: the legal flag); `ci-linux`: builds reproducible, the container 23 of 24 (the legal flag); the full leg 108 of 112 (a boot record bug found and fixed; its four reds green alone, 1.7 min). Held: the whole leg again and `ci --slow` (item 8).

**Only you can:**
1. ☑ **done (2026-12-06, your screenshot: 0 disclosures): Argon2's IETF IPR statement** (TASK-LEGAL1B); the legal gate is open. Open https://datatracker.ietf.org/ipr/search/?rfc=9106&submit=rfc in your browser (it refuses automated reading) and send what it shows (who, which patents, the licensing line). Until then the legal gate refuses `release-local` **and** `site-build`: no release and no site publish.
2. ◐ **needs you (a sitting): the signing**, `v0.8.0` ☑ (2026-12-06, the block above) then `v0.9.0` (after `phase-8`'s `ci --slow` and the merge): the key's drive and your passphrase (typed only in the key tool's own window), the FREALLYBOOT stick back in. 120.6–120.9 and 188.6–188.8 then run.
3. ☐ **needs you (a look):** the two new films in `Desktop\Havoc Software\Freally OS - specimens\videos\`: `update-online.webm` (Settings ▸ Update finds 0.9.1, installs it, restarts into it) and `network.webm` (the shell's ping, Monitor's Network tab, Settings ▸ Network). ⚠ The network film shows no page fetched on screen (the fetch runs through the test door); say if you want a spec that types `fetch` in a terminal for one. ⚠ The four `v0.8.0` films (Brain swap, screensaver, accounts, Calculator) and their folder were gone from this PC; they're filmed again in VP9 into the same folder.
4. ☐ **needs you (a look):** Freally Terminal's own 16 colours (in place of Tailwind CSS's), and the copy dialog's new words (*A file called … is already there*, *Put this one in its place*, *Leave the one there*, *Choose file by file*, *Same for the rest*, *Show the speed*).
5. ☑ **done for `v0.8.0` (2026-12-06, your rule that day: the clean right after each release build, keeping the release files): 188.10, cleaning `target/`.** 7.2 GB pruned; both releases and the films kept. `phase-8`'s cache is cleaned after its own release. Your rule: nothing is deleted without your word at the time. Say so and I list exactly what it would remove (build intermediates only; the release builds and installers kept) before anything goes.
6. ☑ **decided (2026-12-06, your *"use your best judgement"*): the kit's own values, by the terminal's rule; Freally Bugs' next task (the fleet handoff).** Was: the UI kit's colours. `Freally Bugs/ui-kit`'s theme uses a few of Tailwind CSS's exact values (MIT): a credit in each app's notices, or the kit's own values by a rule like the terminal's (`docs/legal/decisions-2026-12-05.md` § 5.4).
7. ☐ **needs you (a decision, later): the root certificates in release images** (TASK-180's last item), once you say where updates are hosted (TASK-182A).
8. ◐ **your word given (2026-12-06): the two held runs.** The whole leg ran: 112 of 112 OS specs green in 34 min (its site part waits for today's changelog translations); `ci --slow` is next. Was: At 07:57 Windows fell to 3.4 GB free during the full CDP leg's second run; Claude Code stopped it and asked that it start again only when you ask. Say *run them* and I run 188.5a's whole leg (~20 min) and 188.4 `ci --slow` (~55 min), one heavy job at a time with the other sessions.

---

## ▶▶▶ TEST THESE FIRST — v0.8.0 (2026-11-19, closeout in progress: it stops at 120.6 for your key ceremony)

**Installed:** nothing new yet: `release-local` signs with the release key, which only your ceremony makes (K1–K5 below). The tester image is built and checked (`cargo xtask tester-image --check`: grown to 4 GiB, first screen Welcome).

**What it brought:** Phases 5–7, and Phase 4's code (the laptop rows are yours): the Brain (developer images: services swapped live); FreallyFS with encrypted homes (1,000 power cuts, every one whole); accounts, Welcome and Login; Settings (look, accounts, updates, hardware report) and Files with the copy engine; offline updates with trial and fallback; the Calculator; the tester image and guide; the release-key tooling.

**What's proved so far:** every storage, account, Settings, Files, update and session spec green in order; the review's findings fixed (the account records were readable by any app; a display name could lock its owner out; the clipboard crossed sessions; the repository itself didn't build: `HANDOFF.md`, ~09:20). On 2026-11-24, the closeout's machine steps on `main`: `ci --slow` (the crash test's 1,000 resets whole, fuzzing at 2,000); `ci-linux`, every gate green and the builds reproducible; the full CDP leg, 95 of 95 green on `057c687` (16.9 min) after its inventory (every control and service ordinal a spec works) was fixed in `46cc439`, `91488b8` and `057c687`, the 10 MiB serial echo green before it (a press now counts for the smallest control under it; Files' Rename, Settings' dialog Cancel, Welcome's Back and Check file, and an update cut short are now worked). The 24-hour soak runs from that commit.

**Only you can:**
1. ☑ **done (2026-12-05 night, K5 2026-12-06): K1–K5** (*THE KEY CEREMONY* below): two USB drives, the network off, a passphrase; then I tag v0.8.0 and build the release with it. First answer the question at the top of *WAITING ON YOU* (how release images are tested here once the key exists).
2. ☐ **needs you (a look):** the four new films in `Desktop\Havoc Software\Freally OS - specimens\videos\`: `brain-swap.mp4` (the clock changes from 12-hour to 24-hour with no restart), `screensaver.mp4` (Warp), `accounts.mp4` (Welcome to the desktop), `calculator.mp4`. Say OK, or what to change, before any goes on the site.
3. ☐ **needs you (your hands): B2**, the Brain demo yourself: `cargo xtask run --flavour dev`, register `brain-bridge` in Claude Code (the line in `CLAUDE.md`), and ask it to change the clock.
4. ☐ **needs you (a VM): V1–V3** (*THE VM MATRIX*): the tester image in QEMU, VirtualBox and VMware, following `docs/TESTER-GUIDE.md`. **VirtualBox (V2) reaches Welcome here now** (2026-11-24: three faults fixed, TASK-113): only its mouse is left for you; the guide now asks for *Paravirtualization: Minimal* and 1 CPU when Hyper-V is on. On QEMU a new machine's very first start can come up with no disk (TASK-092B): close QEMU and start it again.
5. ☐ **needs you (the laptop): THE LAPTOP MATRIX** rows (Phase 4: the native display, the keyboard, boot time on the OMEN) with the probe image on the FREALLYBOOT stick.
6. ☐ **needs you (two people): T1–T2**, the tester cold run, once the image is signed.

---

## ⏳ WAITING ON YOU — four decisions for the v0.8.0 closeout (2026-11-19, unattended run)

- ☑ **decided (2026-11-24): the release key and this machine's release tests: the passphrase, typed at `release-local`.** `@boot.release` stays on staging until the ceremony; no test-only bootloader.
- ☑ **decided (2026-11-24): booting the AI-built peers: skip for now.** The scorecard's boot axis stays unproved, a question in Phase 8's planning. ☐ **needs you (a read):** `docs/research/ai-os-field.md`.
- ☑ **decided (2026-11-24): the Calculator keeps the name *Calculator*.**
- ☑ **decided (2026-12-05): the update index on freallyproducts.com, checked automatically (a setting, off by default) or by hand (TASK-182A); where the packages live is on hold (no installer or image ever on GitHub).** Was: ☐ **needs you (a decision, before Phase 8's first online update ships): the update host.** You said freallyproducts.com, maybe GitHub as well, or GitHub through freallyproducts.com: not decided yet. Phase 8 builds the updater so any host works: the bytes are trusted only if your release key signed them, and the connection is checked against the roots of the host you pick.
- ☐ **needs you (your word, and an address): the tester sign-up** (TASK-119). The fleet's backend (Freally Bugs) takes bug reports only; a sign-up needs its own endpoint there, the address it writes from, and your *go live*.
- ☑ **decided (2026-12-05, "Later, its own task"): VT-d is TASK-122A, in Phase 9 before USB Ethernet; `SECURITY.md` says what DMA without an IOMMU means until then.** Was: ☐ **needs you (a decision): DMA without an IOMMU** (found 2026-11-24 by `ci`'s no-writes audit on `phase-8`). Phase 8's network drivers hold the DMA grant; devmgr hands each its own card's registers only, so no command of theirs reaches a disk, and the audit now names them (`247f9b5`). But without an IOMMU (Intel VT-d) a card's DMA can still reach any RAM: a buggy network driver could aim its card at drv-nvme's queues. Is VT-d a phase you want before the network reaches release images (Phase 8's closeout), or after?
- ☑ **decided (2026-12-05, "A now, B later"): TASK-182B, the system remembers the newest list it has seen and refuses an older one; expiring lists wait for a signing pipeline.** Was: ☐ **needs you (a decision, before online updates ship): an old update list passed off as new** (found 2026-11-25, the network's security read). The update list says when it was issued, but nothing checks that date: a host (or anyone in the way) serving an older list, validly signed, makes Settings say *up to date* while a newer fix exists (a freeze). **Choices:** (A) the system remembers the newest list it has seen and refuses an older one (nothing for you to do); (B) as A, and each list also expires: you sign a fresh one with the release key every N days, or systems stop trusting it. **My recommendation:** A now; B once the release pipeline signs lists on a schedule.
- ☑ **found and fixed (2026-11-25, `phase-8` `ae8604e`): the crash test's "quiet COM1" was a kernel bug** (six stalls in fourteen runs). Reading a message off a channel could, at the wrong instant, erase the signal that another message had just arrived, so a program waiting for messages slept on with one waiting, until the next came. At boot the logger, taking a burst of new connections, could miss them that way, and every line those programs wrote waited unread (93 s in the last one) until something new reached it. Fixed, with a test that reproduces the exact timing every time (red before, green after), and confirmed: five crash tests after it, 5,000 boots, not one stall (it had been about one in 1,800). It is in `main` too (v0.8.0): see the carry-over decision below.
- ☒ ~~**the soak (`main` `057c687`) ended 2026-11-25 11:47: 130 rounds in 24.2 h, 9,620 specs, 64 red, 0 kernel panics. Not passed: `main` has two real faults, both fixed on `phase-8`.** Every red read from the round's kept output: 32 the drv-nvme torn read (below: `@bench.copy` reading its source back as `Io` or `Integrity`, copies failing part-way, an account's disk record then unreadable for three rounds' `accounts create`); 20 in round 43, the keyboard and mouse dead until the VM restarted (**new: drv-i8042 lost an interrupt when a key or move landed just before it re-armed; fixed on `phase-8` `6c1d547`**); 5 a test's own bug (`@desktop.still` counted the clock's redraw at the minute: fixed and proven red-then-green); 6 `@settings.accounts`'s dialog slow twice, round 51 leaving mike's password changed for the specs after (the restore fixed; the slowness itself not yet seen with its log, the spec now keeps COM1's last lines); 1 a cancelled copy that left its file (below). **For the tag:** carry the fixes to `main` and soak again (the decision below).~~ **⛔ Taken off the list by the owner, 2026-12-03** (*"just to not start the 24-hour soak for Freally OS"*; *"you can take that off my task list if it is there right now"*). No session starts a 24-hour soak; the rows below are kept as the record of the two soaks that ran.
- ☑ **decided (2026-12-05, "Carry them to main"): the five fixes (drv-nvme's torn read and 30 s patience, drv-i8042's lost interrupt, the two channel READABLE races) go onto `main` before `v0.8.0` is tagged, and `main`'s ci and CDP leg run again; no soak (off your list since 2026-12-03).** Was: ☐ **needs you (a decision): a drv-nvme bug in the v0.8.0 candidate** (found 2026-11-24). The soak's three red rounds and two of today's CDP runs had a disk read that "never completed" and a copy or install that failed with it. It wasn't a slow disk: drv-nvme read each finished command's 16-byte entry with a plain copy and could catch QEMU half-way through writing it, so it skipped its own command's completion and then waited for it in vain. Fixed on `phase-8` (`190dc6b`: the entry's last dword, which holds the command id and the phase, read in one go first; 0 of 4 stalls after, 2 of 4 before), with drv-nvme's patience raised to 30 s (`5fd13cf`, `@nvme.slow`). **My recommendation:** carry both onto `main` before the v0.8.0 tag (a tester would otherwise lose a copy now and then), with **`ae8604e` (the kernel's channels: a message could sit unnoticed, found 2026-11-25 by the crash test) and `6c1d547` (drv-i8042, found by the same soak: one keystroke or mouse move at the wrong instant left the keyboard and mouse dead until a restart; on a loaded PC it happened once in 130 rounds)**, then a fresh soak from that commit. Your call, since it changes the soaked candidate. (Checked on a throwaway copy of `main`, 2026-11-25: `ae8604e`, `2caf972` (an interrupt with no handler left its CPU deaf to its timer: also a kernel fix) and `6c1d547` apply cleanly; the drv-nvme pair is a short port by hand: `5fd13cf` also carries `phase-8`-only test and netstack changes, and `190dc6b`'s drv-nvme part applies after it. About an hour with the specs, then the soak's 24 hours.) **Add `39bbbf2` to the carry** (found 2026-11-25 night reviewing `ae8604e`: a write sets READABLE after it lets go of the queue, so it could land on a queue a reader had just emptied, and a read that found nothing left it there; fstd's `recv` would then spin its CPU until the channel's next message, for good on a quiet one). It edits `ae8604e`'s lines: `ae8604e` then `39bbbf2` apply cleanly on `main` (checked on a throwaway copy). (`6a8131e`, a network spec's wait, isn't carried: `main` has no network specs.)
- ☐ **needs you (a decision): what a copy's window says when Cancel can't remove the half-made file** (found 2026-11-25, the soak's round 34). Cancel removes the file part-way through, but if that removal itself fails (a disk error), vfs still says *cancelled* and the half file stays (`@files.copy.pause` found it in `Out2`). **My recommendation:** the copy doesn't call itself cancelled then; its window says *Couldn't remove the half-copied file* with the path, and offers Cancel again (another try at removing it) and Close (keep it). Not changed until you say.
- ☐ **needs you (a decision): 59 commits on `phase-8` have no author email** (found 2026-11-25). Every commit made on the branch so far (from WSL, where git doesn't read your Windows git config) is signed `Mike Weaver <>`, pushed that way; GitHub links them to no one. `main`'s commits are fine, and new ones carry your email from here on. **Choices:** (A) rewrite the branch with your email and force-push `phase-8` (nothing else is built on it; its commit ids all change); (B) leave them, and they reach `main` that way at Phase 8's merge. **My recommendation:** A, before the merge. Not done without your word, since it rewrites a pushed branch.
- ⓘ **for you to know (2026-11-24): your PC's clock and Freally OS.** Windows keeps the PC's hardware clock on local time; Freally OS read it as UTC until Settings ▸ Time and language (Phase 8, TASK-180A). On the OMEN choose your zone and *Local time* there; daylight saving is yours to set by choosing the offset (UTC−06:00 in winter, UTC−05:00 in summer) until zones with rules come.
- ⓘ **for you to know (2026-11-24): AES on the update host.** A 204 MB update came at 0.9 MB/s over AES-GCM and 30 MB/s over ChaCha20 (AES runs in constant-time software until the AES-NI paths, TASK-178). Whichever host you pick, Phase 8 does AES-NI before it ships, or the host should allow ChaCha20 first.
- ⓘ **for you to know:** on QEMU, a new VM's very first start can leave the NVMe disk unanswering (about 1 cold start in 4 the firmware gets through; TASK-092B). Freally OS then runs as a guest and the Rack says *Nothing you make here is kept*; closing QEMU and starting it again clears it. The tester guide says so.

---

## ▶▶▶ TEST THESE FIRST — v0.4.0 (2026-11-18)

**Installed:** `Freally-OS-v0.4.0` (release flavour, signed with the staging key) on the **FREALLYBOOT stick (D:)** and in `%USERPROFILE%\Freally OS VMs\Freally-OS-v0.4.0\`. `SYSTEM_A.FSI` SHA-256 `3bdc5c951c6fd0cb5806d415793f1c24707724adcf88166dff0d5a9ac6ecc38a`.

**What it brought:** the whole of Phases 0–3: the verified boot, Freally Core on every CPU core, the services and drivers, and the desktop: the Rack, the launcher (Super), Terminal and Shell (Super+T), Monitor (Super+M), light and dark. Boot to the desktop: median 539 ms in QEMU.

**What CDP already proved:** 41 specs (35 OS + 6 site), every control worked (the inventory), the guard clean; 344 kernel tests on each of 8 CPUs; `ci` 28 of 28 and `ci-linux` green with reproducible builds. The Done block under TASK-067 has every number.

**Only you can:**
1. ☐ **needs you (a look):** watch the three films in `Desktop\Havoc Software\Freally OS - specimens\videos\` (the boot stopwatch, the Monitor walk, the Terminal) and say OK, or what to change, before any goes on the site.
2. ☐ **needs you (a look):** the OS's own renders (the row below, *the OS's own renders*): the Studio wall, the Rack, the strips, the icons, in both themes.
3. ☐ **needs you (optional, the start of Phase 4):** boot the OMEN from the FREALLYBOOT stick (Secure Boot off, F9 boot menu) and tell me what you see: the title, the desktop, or the refusal screen's words. Nothing is written to the laptop's own drive: Freally OS has no disk driver.
4. ☐ **needs you (a look, in a VM):** `cargo xtask run` (or the VM folder) and try the desktop by hand: Super for the launcher, Super+T, Super+M, the theme.
5. ☑ **done (2026-11-18, your "Yes, edit and publish"): the docs site is live at freallyproducts.com/freally-os/**, with your green-F icon and the new Together rung, in all 18 languages.
6. ☑ **done (2026-11-18): you picked "2. Studio wall + F"**: it is the desktop now, dark and light (the other three wait for the background chooser).

---

## ⏳ WAITING ON YOU — a look, and Blender (2026-11-18, overnight, before the v0.4.0 closeout)

These need you; everything else so far is proved by CI and CDP (`HANDOFF.md` lists the runs).

- ☐ **needs you (a look): the Noto Sans specimen** (TASK-053). Open `Desktop\Havoc Software\Freally OS - specimens\noto-sans.png`: Noto Sans 400, 500 and 600, drawn by the OS's own run-time text path on both of the UI kit's grounds. Every character of FR-026's set draws; Noto Sans has no `← → ↑ ↓ ✓`, so the arrows come from Noto Sans Mono and the ✓ from Noto Sans Symbols 2 (same Noto project, OFL). Words are blended in linear light: light on dark keeps its weight; dark on light comes out a shade lighter. Beside it, `noto-mono.png`: Noto Sans Mono on the Terminal's cell grid (TASK-054; whole-pixel cells, every printable character the same width). Say *OK*, or what to change (heavier dark-on-light, other arrows).
- ☐ **needs you (a look): the controls specimen** (TASK-056). Open `Desktop\Havoc Software\Freally OS - specimens\controls.png`: the OS's controls drawn from the playbook's hardware set at 2x, dark above and light below. Left to right: the switch off and on; the fleet's knob at 0, half and full, with its green arc and pointer; three keys (at rest with a focus ring, under the pointer, pressed) and a toggle key; two faders; two meters at −18 and −2 dBFS; the four lamps. The art is the set's, never retouched; the OS only lights and moves it. Say *OK*, or what to change.
- ☐ **needs you (a look): the windows** (TASK-057). Open `Desktop\Havoc Software\Freally OS - specimens\stage.png`: two windows as stage composes them, dark above and light below. The one behind has the plain strip and a muted title; the focused one in front has the raised strip, and its long title is cut with "…". Corners are rounded at 10 px, with a 1 px border; the × closes. The flat strip is drawn from the kit's tokens until the title-strip render lands (TASK-052, Blender). There's no drop shadow yet; say if you want one before the render. In the VM, `@stage.windows` drives the same windows with the real mouse and keyboard.
- ☐ **needs you (a look): the desktop** (TASK-058, TASK-059). Open `Desktop\Havoc Software\Freally OS - specimens\desktop.png` and `launcher.png`: screenshots from the VM's real screen, taken by `@desktop.rack` and `@desktop.launcher`.
  - The fleet cursor (ring and dot) sits at the centre from the first frame.
  - The Rack is 56 px along the foot. Its keys are the hardware set's: the launcher, then Terminal and Monitor, in the picture both at 40 % because the image then carried neither (Terminal is in it now, its LED green while it runs; Monitor comes next). An LED sits under each key. The 12-hour clock is green in its well.
  - The launcher is 560 px wide, 30 % down, with "No app called 'xyz'.".
  - Until TASK-052's renders land (Blender): the key legends are drawn, the faceplate and well come from the kit's tokens, and stage's ground stands in for the wallpaper.
  - The VM's clock reads the RTC on local time (`-rtc base=localtime`), as the OMEN's Windows keeps it; time zones come with Settings.
  Say *OK*, or what to change.
- ☐ **needs you (a look): the Terminal** (TASK-060, TASK-061). Open `Desktop\Havoc Software\Freally OS - specimens\terminal.png` and `shell.png`, from the VM's screen:
  - a recorded session drawn in Noto Sans Mono 14 px: colours (16, 256, truecolor), bold, dim, struck, the block cursor, the title in the window's strip;
  - the Shell after a mistyped command.
  The Rack's Terminal key is lit and its LED green while it runs. `@terminal.vt` compares the screen pixel for pixel with the same bytes drawn on the host. Not yet: `reboot` (it says "not yet"; restarting from inside needs a reset path in the kernel), and the system clipboard (copy and paste work within the Terminal).
- ☐ **needs you (a look): Monitor** (TASK-062). Open `Desktop\Havoc Software\Freally OS - specimens\monitor.png`, from the VM's screen after `@monitor.tabs` walked every tab:
  - Processes: every process with what it does (cut with an ellipsis where it's long), its state, memory, CPU % (from the kernel's own clock of each thread) and restarts; conductor (PID 1) is in the list; a header click sorts, again the other way (the arrow says which);
  - the tabs along the top, the one shown underlined in Freally green; Boot, Faults and Log behind them (Ctrl+Tab steps them);
  - the Rack stays over every window, and new windows open above it.
  Say *OK*, or what to change.
- ☐ **needs you (a look): both themes** (TASK-064). Open `Desktop\Havoc Software\Freally OS - specimens	heme-light.png`, `theme-light-launcher.png`, `theme-dark.png` and `theme-dark-launcher.png`: the ground, the Rack, the launcher, Monitor and Terminal in light and in dark, each title strip following the theme (the focused one lit). `@theme.both` checks every one of those colours; this row is for how it looks. Say *OK*, or what to change.
- ☐ **needs the hardware set's session (not the OS): the fader cap's shadow is cut at its edges.** In `Freally/renders/hardware/{dark,light}/fader_cap_shadow.png` the shadow's alpha is still 12–32 at the image's edges (it should be 0), so on the light ground a gray box shows round the cap (see `controls.png`, bottom right; Flipcopy draws it the same way). The fix belongs in `Freally/blender/` (render the shadow with more room); every app takes it with `cargo xtask sync-hardware` or its own sync. The switch's and knob's shadows are 4–8 at their edges, which barely shows.
- ☐ **needs you (a look): the three showcase films** (TASK-066), filmed from the real OS by `cargo xtask showcase`: `Freally OS - specimens\videos\boot-stopwatch.mp4` (13.5 s: power on to the desktop with a stopwatch, then Monitor → Boot with every stage; the first devlog clip, GTM § 7 *The boot counter*), `monitor-walk.mp4` (19.5 s: Monitor's four tabs from the keyboard) and `terminal.mp4` (19 s: Super+T, then `help`, `ps`, `boot`, `uptime` typed live). Stills beside them. Say *OK* to put them in the site's media folder, or what to change (a tour is `showcase/tours/*.ron`).
- ☐ **needs you (a look): the OS's own renders** (TASK-052). Rendered on this PC by `Freally/blender/os.py` (Blender 4.5 LTS from the Store, headless through `blender-launcher.exe`), in `Desktop\Havoc Software\Freally\renders\os\{dark,light}\`: the Studio wall (`wallpaper.png`: dark, a graphite acoustic-panel wall lit from above with the faint green glow low at the centre; light, the same wall in daylight), the Rack's `rack_faceplate.png`, the window strips (`title_strip.png`, `title_strip_focused.png`), the clock's `display_well.png`, and the `icon_terminal.png` / `icon_monitor.png` keys. On the desktop: `Freally OS - specimens\theme-dark.png`, `theme-light.png`, `theme-dark-launcher.png`, `theme-light-launcher.png`, `desktop.png`. Say *OK* to each, or what to change (any re-render is `os.py`, then `cargo xtask sync-os`).

---

## ▶▶▶ BEFORE PHASE 0 — your one-time setup (2026-11-17)

Nothing is built yet. The plan is in `docs/` (`product-vision.md`, `prd.md`, `product-roadmap.md`, `gtm.md`, `build-prompts-guide.md`) and `vision.json`.

⛔ **Your word, when you have time:**
1. **Answer TASK-001's questions** (the roadmap, Phase 0): the GitHub repo's name (public, Apache-2.0), where the dev and staging keys live (default `~/.freally-keys/` in WSL), which USB stick becomes `FREALLYBOOT`, and whether `xtask` may read `Freally Bugs` and the playbook folder.
2. **Create the public GitHub repo** (empty), and say its name.
3. **Check WSL2 and KVM:** in Ubuntu under WSL2, run `ls -l /dev/kvm`. If it says *No such file*, add `nestedVirtualization=true` under `[wsl2]` in `C:\Users\miken\.wslconfig`, run `wsl --shutdown`, and check again. Say what you see.
4. ✅ **Pick a USB stick** (done 2026-11-18: a Lexar 28.9 GB, formatted by `scripts/install-release.ps1 -Format -Drive D`, now `FREALLYBOOT` with its marker).

---

## THE LAPTOP MATRIX — the OMEN Transcend 16 (Phase 4 onward)

⛔ L1–L4 come **before** Freally OS ever boots on the laptop.

| # | ☐ | Who | Where | Do this | Expect | Phase |
|---|---|---|---|---|---|---|
| L1 | ☐ | ⛔ YOU | Windows | Make a full backup of the laptop, including `Desktop\Havoc Software` | A backup you've checked opens | 4 |
| L2 | ☐ | ⛔ YOU | account.microsoft.com/devices/recoverykey | Find your BitLocker recovery key and keep it somewhere that isn't this laptop | The 48-digit key in hand (changing Secure Boot can make Windows ask for it) | 4 |
| L3 | ☐ | ⛔ YOU | F10 at power-on (HP setup) | Turn Secure Boot off; save | The laptop restarts into Windows normally (or asks for the BitLocker key: enter it) | 4 |
| L4 | ☐ | ⛔ YOU | F9 at power-on (boot menu) | Plug in `FREALLYBOOT` and open the boot menu | The stick is listed | 4 |
| L5 | ☐ | ⛔ YOU | Windows | After every Freally OS session, boot Windows | Windows starts as before, every file where it was | 4 → always |
| L6 | ☐ | ⛔ YOU | Freally OS on the OMEN | Type every key, including Fn combinations | Each key types what it's labelled | 4 |
| L7 | ☐ | ⛔ YOU | Monitor → Boot | Photograph it | *Firmware (HP) x s · Freally OS y s* shown separately | 4 |
| L8 | ☐ | ⛔ YOU | Monitor → Devices | Photograph it | Every device listed, with the drivers that bound | 4 |
| L9 | ☐ | ⛔ YOU | Power off → on, three times | Photograph Monitor → Boot each time | Freally OS's part ≤ 3,000 ms (target ≤ 1,500 ms) | 4 |
| L10 | ☐ | ⛔ YOU | The `v0.5.0` stick | Boot it from the F9 menu | The desktop on the laptop's own screen and keyboard: **the 90-day goal** | 4 |
| L11 | ☐ | ⛔ YOU | The probe build (TASK-069): `target/freally/probe/` onto the stick (or ask: it needs only the ESP files swapped) | Boot it from F9 and photograph every page (they turn every 15 s; no keyboard needed) | The photos attached here; the i8042 decision written under them (the Keyboard section says it) | 4 |
| L12 | ☐ | ⛔ YOU | Freally OS on the OMEN | Open Monitor → Devices (Super+M, then Ctrl+Tab four times) and photograph it | 24 CPUs: 8 performance and 16 efficiency cores, x2APIC; every device with its driver | 4 |
| L13 | ☐ | ⛔ YOU | A dev stick with `log=screen` in `\FREALLY\CMDLINE.TXT` (ask for one) | Boot it; the log scrolls on the screen until the desktop; then open Monitor → Faults | The log readable on the laptop's own screen; Faults says "Nothing has crashed" (a forced panic and warm reboot need an e2e stick: ask) | 4 |
| L14 | ☐ | ⛔ YOU (needs you watching) | The OMEN, booted from the stick | Leave it untouched for 10 minutes (or ask for a stick that starts the saver after a few seconds); try each saver as Settings offers them (Phase 6), and Reduce Motion | Each saver smooth at the panel's 2560×1600 (the VM measured 39 frames a second; Monitor's log shows *desktop: the screensaver: …, N frames a second*); a key ends it and does nothing else | 4 |

## THE SECOND LAPTOP — when you have one (Phase 7 onward; blocks nothing)

You said yes to a second, cheap laptop (GTM § 10), once you have the money together (2026-11-18: *"that could be a while"*). These rows wait for it; nothing in any closeout waits on them.

| # | ☐ | Who | Where | Do this | Expect | Phase |
|---|---|---|---|---|---|---|
| S1 | ☐ | ⛔ YOU | The second laptop | Note its make, model, CPU and how its keyboard and touchpad connect (from its spec sheet) | Written here | 7 → |
| S2 | ☐ | ⛔ YOU | Its firmware setup | Secure Boot off; its boot menu lists `FREALLYBOOT` | The stick is listed | 7 → |
| S3 | ☐ | ⛔ YOU | The probe build (TASK-069) | Boot it and photograph every screen | The photos attached here | 7 → |
| S4 | ☐ | ⛔ YOU | The current stick | Boot it; type every key; photograph Monitor → Boot and → Devices | The desktop on its own screen; *Firmware · Freally OS* shown separately | 7 → |

## THE RENDER SIGN-OFFS — the OS's own Blender renders (Phase 3)

| # | ☐ | Who | Where | Do this | Expect | Phase |
|---|---|---|---|---|---|---|
| R1 | ☐ | ⛔ YOU | The playbook | Look at the Rack faceplate, title strip and display well renders, dark and light | They belong with the Freally hardware set; say what to change | 3 |
| R2 | ☐ | ⛔ YOU | The playbook | Look at the wallpapers, dark and light | Keep, or change | 3 |
| R3 | ☐ | ⛔ YOU | The specimen sheet (TASK-053) | Read Noto Sans and Noto Sans Mono at every size | Keep the look, or say what to change | 3 |
| R4 | ☐ | ⛔ YOU | The playbook | Approve the raw RGBA export added to `fader.py` | Every Freally app's renders unchanged; the raws appear beside the WebPs | 3 |

## THE BRAIN (Phase 5)

| # | ☐ | Who | Where | Do this | Expect | Phase |
|---|---|---|---|---|---|---|
| B1 | ☐ | ⛔ YOU (needs your own Claude Code) | Windows, a terminal in the repo | Once: `claude mcp add freally-brain -- wsl.exe -e bash -lc "cd '/mnt/c/Users/miken/Desktop/Havoc Software/Freally OS' && cargo xtask brain-bridge"`. Then in WSL `cargo xtask run --flavour dev`, and ask Claude Code for the system status | Claude Code answers from inside the VM: version, build, slot, boot time. *The session proved this path headless on 2026-11-18 (Claude Code 2.1.328 → wsl.exe → the bridge → the VM); this row is you seeing it in yours.* | 5 |
| B2 | ☐ | ⛔ YOU (needs you watching) | Claude Code + the dev VM | Ask Claude Code to change the Rack clock's format (it edits the clock and runs `cargo xtask brain-swap desktop --send`) | The clock changes on screen without a reboot: the swap itself under half a second (16–29 ms measured), though the build's upload over the serial line takes about 20 s first; *undo it* (`rollback_service`) puts it back. *The session ran this through Claude Code on 2026-11-18: 9:10 PM became 21:10, live.* | 5 |

## THE ACCOUNT MOVE (Phase 6, VM-only until USB in Phase 9)

| # | ☐ | Who | Where | Do this | Expect | Phase |
|---|---|---|---|---|---|---|
| A1 | ☐ | ⛔ YOU | Two VMs | Make an account on VM A, add files, export it, import it on VM B | Same account, same files, same settings; a wrong password opens nothing | 6 |

## THE KEY CEREMONY — the release key (Phase 7)

**Done on 2026-12-05, your hands** (offline; every other session paused first). ⛔ Which drives hold the key, what they're called and where they are is **never written in this public repository**: the owner's private note is in `freally-private-docs` (his choice, 2026-12-05).
- **K2: the release public key is `bc688fe09c5484d4de235917ce7672ec06bc8b3d98b1483cdc506ebd8f0a50ba`.** It is public by design: every release bootloader carries it, so anyone can check a signature; it can't sign anything.
- **K3:** the sealed key copied to the second drive, identical byte for byte, and **the passphrase check passed on it** (2026-12-05, `cargo xtask keygen --release --check --from <the drive's folder>`: "RIGHT: your passphrase opens this key", its public key the one above; nothing written, nothing signed).
- **K4 (yours):** the two drives kept apart.
- **K5:** at the signing sitting (`release-local` for v0.8.0 and v0.9.0), `boot/src/keys.rs` gets the key above; you compare it with this line, and it's committed. Until then today's runs of release images, signed with the staging key, still boot.
- **The passphrase** is yours alone and stored nowhere; you type it at every signing. The sealed key is useless without it.

⛔ This key signs everything that leaves your machine. Losing it means no update can ever ship; leaking it means anyone can sign "Freally OS".

| # | ☐ | Who | Where | Do this | Expect | Phase |
|---|---|---|---|---|---|---|
| K1 | ☑ 2026-12-05 | ⛔ YOU | Two drives | Label them *Freally release key 1* and *2* | — | 7 |
| K2 | ☑ 2026-12-05 19:44 | ⛔ YOU | The laptop, Wi-Fi off | Run `cargo xtask keygen --release` to drive 1, with a passphrase you'll remember | The key is written only to the drive; the public key is printed | 7 |
| K3 | ☑ 2026-12-05 | ⛔ YOU | Drive 2 | Copy the encrypted key to drive 2 | Both drives open with the passphrase | 7 |
| K4 | ☐ | ⛔ YOU | Two different places | Store the drives apart (not both in the laptop bag) | — | 7 |
| K5 | ☐ | ⛔ YOU | The repo | Confirm the printed public key matches the one committed in `boot/src/keys.rs` | Identical | 7 |

## THE VM MATRIX (Phase 7)

| # | ☐ | Who | Where | Do this | Expect | Phase |
|---|---|---|---|---|---|---|
| V1 | ☐ | ⛔ YOU | QEMU (the tester guide's command) | Boot the tester image | The Welcome screen | 7 |
| V2 | ◐ | ⛔ YOU (the mouse) | VirtualBox (EFI on, NVMe controller, *Paravirtualization: Minimal*; 1 CPU when Hyper-V is on) | Boot the tester image | The Welcome screen; keyboard and mouse work. **2026-11-24, `028a9fa`, VirtualBox 7.2.22 here (on Hyper-V): Welcome reached and the keyboard types into it** (three faults fixed on the way: TASK-113). Left for you: move the mouse over Welcome and click a field | 7 |
| V3 | ☐ | ⛔ YOU | VMware Workstation Player (UEFI, NVMe) | Boot the tester image | The Welcome screen; keyboard and mouse work | 7 |

## THE TESTER COLD RUN (Phase 7)

| # | ☐ | Who | Where | Do this | Expect | Phase |
|---|---|---|---|---|---|---|
| T1 | ☐ | A Freally Discord member | Their own machine | Follow `TESTER-GUIDE.md` with no help | They reach the desktop; every place they got stuck is written here | 7 |
| T2 | ☐ | A second member | A different host OS | The same | The same | 7 |

## THE COPY RACE — against Freally File Manager (Phase 9)

| # | ☐ | Who | Where | Do this | Expect | Phase |
|---|---|---|---|---|---|---|
| C1 | ☐ | ⛔ YOU | The OMEN, the same NVMe and USB drive | Copy the large-file test set with Freally File Manager on Windows, then with Freally OS | Freally OS matches or beats it (both numbers written here) | 9 |
| C2 | ☐ | ⛔ YOU | Same | The many-small-files set | Same | 9 |
| C3 | ☐ | ⛔ YOU | Same | The mixed folder, then a name already taken | Same; the conflict choice (*Put this one in its place*, *Leave the one there*, *Choose file by file*) does what it says | 9 |
