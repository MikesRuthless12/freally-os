# Bug fixes: Freally OS

Every bug fixed in Freally OS, newest first: what broke, why, and how it was fixed, in the
words of the commit that fixed it, with its hash and date. Part of the changelog.

Gathered from the history by Freally Bugs' `fixes/harvest.py` (the owner, 2026-12-03:
*"i need all my repos/apps bug fixes to be somewhere and how i fixed them, like the
cause and everything as a part of my changelogs"*). It is run again after each fix;
a fix's commit says what broke, why, and how it was fixed.

28 fixes, the newest on 2026-12-06.

## 2026-12

### Fix: on AMD processors the first interrupt in a user program faulted (#GP(0x18) at iretq): STAR's SYSRET base carries RPL 3 now

`f5f22cf`, 2026-12-06

What broke: on GitHub's Linux runner (an AMD processor) every full boot
stopped right after the conductor started: "A general protection fault
(#GP) in Freally Core at 0xffffffff80005b3b. Error code 0x18", the iretq of
the common interrupt return (brain-test and boot-check red; the ktests, which
don't take that path, green). This PC is Intel and never saw it.

Cause: STAR's SYSRET base was 0x10. SYSRET loads CS from it + 16 and SS from
it + 8; Intel forces RPL 3 onto both, AMD takes SS's selector as it is. So on
AMD a program came back from its first system call with SS = 0x18 (RPL 0) at
CPL 3, and the first interrupt there returned with a frame iretq refuses:
#GP(SS selector 0x18).

Fix: the base is 0x10 | 3 (as Linux's carries RPL 3), so both vendors load
SS 0x1b and CS 0x23. A compile-time check pins it: STAR's base + 8 and + 16,
with no bits forced, must be exactly the GDT's USER_DS and USER_CS (watched
red on 0x10). Locally (Intel): clippy on every kernel flavour, brain-test 20
of 20, boot-check 822 ms median. GitHub's AMD runner proves the fix itself.

### CHANGELOG: v0.8.0's heading in the form the site reads as a release ([0.8.0] — date — title)

`313ef7c`, 2026-12-06

version in backticks, and the site kit counts a section only when its heading
reads as a release ([x.y.z] or a bare x.y.z); v0.4.0's heading has the same
backticks, so the published site has never shown that section either (left as
it is, noted in HANDOFF). Fix: [0.8.0] — 2026-12-06 — The tester build; the
site then built current, 38 blocks in 18 languages (Freally OS Site 6218b41).

### v0.8.0 closed on paper (120.6-120.11): the CHANGELOG's v0.8.0 section, bug-fixes harvested, the roadmap ticked, HANDOFF, Live-To-Do's TEST THESE FIRST

`d6316b3`, 2026-12-06

- CHANGELOG: Phases 4-7 out of Unreleased into `v0.8.0`: The tester build
  (2026-12-06), with the release key and the fixes at the signing; the CI
  line says GitHub's runners on Linux, macOS and Windows, the image gates
  signed with throwaway keys.
- docs/bug-fixes.md harvested again: 25 fixes.
- Roadmap: 120.6-120.11 ticked with what was done and its proofs.
- Live-To-Do: TEST THESE FIRST - v0.8.0, signed (the stick, the VM folder,
  the tester image with their SHA-256; what only he can do next); the
  v0.9.0 block's items 1, 5, 6 done, 2 and 8 half.
- HANDOFF: the midday block.
Content gates green (denylist, SPDX, private-docs, legal, ladder).

### Fix (recorded): cargo xtask verify refused the release it had just signed (fixed in 0ddbc11)

`6efe210`, 2026-12-06

Cause: it trusted only the dev and staging keys this PC holds (~/.freally-keys), never the
release key boot/src/keys.rs commits.
Fix (0ddbc11, 2026-12-06): verify knows every key boot/src/keys.rs commits, the release key included
(verify_keys; its test watched red). On v0.8.0: "Freally OS 0.8.0 (release), signed by the
release key, 73 files". This commit only records it: the fixing commit's Bug-fix line was
written as a list item, which the harvest doesn't read.

### Fix (recorded): signing a release with the release key would have been refused (fixed in a5a08b4)

`de6b7ec`, 2026-12-06

Cause: a release build's header names the staging key (its key_id), and fsi::sign refuses a seed
the header doesn't name; release-local also signed and checked with the staging key only, so
once K5 committed the release key its five boots would have been refused.
Fix (a5a08b4, 2026-12-06): fsi::rekey names the signing key in the header before the signature;
release-local opens the release key from its drive, re-keys, signs, checks against the release
key alone, and boots those exact bytes. Tests: fsi's rekey and sign_for_release, both watched red.
This commit only records it: a5a08b4's message described the fix but carried no Bug-fix line.

### The films are kept: showcase writes them to target/films/, which target-clean keeps whole

`be7cdae`, 2026-12-06

WSL build cache (target/showcase/), and target-clean removes that cache
whole, so the first films went with the 2026-11-26 clean and had to be made
again (TASK-187's re-film). The four v0.8.0 films and Phase 8's three
network films were about to go the same way at v0.8.0's clean.

Fix: films go to the repository's target/films/ (the Windows disk, outside
the cache; ignored by git, never on GitHub), and target-clean keeps that
folder whole (kept_in_target; its test watched red on a stub). The seven
films made so far were copied there first, each SHA-256 checked.

### TASK-CI2: on a red, the image job prints the VMs' serial logs; the CDP leg runs even after a red gate

`1b100e2`, 2026-12-06

GitHub's first image run: ktests 392/392, flavours, bench ipc and validate
green; brain-test and boot-check red ("no S4 on COM1 within 60 s"). The
logs show where the boot stops; they are text in the job's log, nothing kept.

### Phase 7: The tester build (120.7): K5, the release key committed; a release bootloader trusts it alone

`b524e1e`, 2026-12-06

The key ceremony's K5: boot/src/keys.rs's RELEASE is the release public key
made offline on 2026-12-05, bc688fe09c5484d4de235917ce7672ec06bc8b3d98b1483cdc506ebd8f0a50ba
(K2's record; `cargo xtask keygen` regenerates exactly this file from this
PC's release.pub). From this commit a release bootloader trusts that key
alone: the staging-signed build is refused, and only release-local's image,
signed from the key's drive with the owner's passphrase, boots.

so every keygen (the throwaway one on GitHub's runner first) built with a
warning the committed file didn't have. The template carries it now.

Proven on main (ci-local-only-20261206-1108-k5, cdp-os-only-…-k5):
clippy boot/release, flavours, validate ("the bootloader embeds one key,
release"), @boot.release (the build refused: UnknownKey), @boot.seal.

### Fix: a worktree (phase-8, in WSL) didn't find the site's clone, so its site leg and site gates skipped

`1deb03f`, 2026-12-06

Cause: site_dir looked only beside the checkout; the site's clone sits
beside main's checkout on C:, and phase-8 is a worktree in WSL's own
filesystem.

Fix: site_dir_in also looks beside the main checkout git names for a
worktree (its common folder's parent); its test watched red first. From
phase-8 the site, ladder and private-docs gates now read the real site
(154 files clean, 34 changelog entries).

(cherry picked from commit b95691520512067870e0f6fd60c905e443bb48a6)

### Fix: the boot record kept an old version for a slot whose image was newer, so Settings offered a version that wasnt

`51be461`, 2026-12-06

(cherry picked from commit 2e6ad2f94bba718cff13efb734487b460eb0eb7a)

### Fix: the site leg served the site repository's own Markdown, which publish.py never publishes, so @site.no_private failed on CONTRIBUTING.md

`0f387ae`, 2026-12-06

Cause: since 7c83de3 the leg serves `Freally OS Site`, whose repository
keeps its README, CONTRIBUTING, TRADEMARKS and docs/; the test server
served every file, and the spec refused any Markdown in the folder.

Fix: the test server serves what publish.py publishes (no Markdown:
site::published, its test watched red on a serve-everything stub), and the
spec refuses a planning document anywhere and any Markdown served.

main's proof (Task 5, the five fixes carried for v0.8.0): the full leg
cdp-os-full-20261206-0150-main 94 of 95 green in 25.3 min (spec time 11.8
min, 11.1 last; the rest a cold build), its one red this; the site leg
again, 7 of 7 in 0.5 min.

### Fix: the SHA-256 assembly's label didn't link on macOS (Mach-O spells a C symbol with a leading underscore)

`f75233a`, 2026-12-05

Cause: the global_asm! label was written bare, as ELF spells it; Mach-O's
linker looks for the C symbol with an underscore before it.

Fix: the label by platform (an underscore on Apple targets), the code
untouched; on Linux the object is the same. fcrypto's tests green here;
the proof is this push's hosted macOS run (TASK-CI1's second run, 21 of 23
there: host tests and legal red).

### Fix: the legal gate named a flagged row by its verdict when the verdict came first, and passed a verdict that was half one thing and half another

`ce507fe`, 2026-12-05

Cause: open_flags opened a row only on a verdict of exactly "flagged" and
named it by its first cell, which is the verdict itself when the Verdict
column comes first; its test pinned that ("Flagged").

Fix: a verdict must be exactly cleared, changed or flagged; anything else
is open, named with its verdict ("USB route (verdict: cleared (now);
flagged until searched)"); a row is named by its first cell that isn't the
verdict. Both tests watched red first. Found by 188.2's review of xtask
(slice 4). The real register: still the one open flag (Argon2).

### Copyright fixes, the rest (decisions-2026-12-05 § 5.4): the licence texts on every image, the denylist reading every program's own strings, Freally Terminal's own colours, "every line of its own code"

`336b716`, 2026-12-05

- /system/licenses on every image: AGPL-3.0, OFL-1.1 (the Noto fonts),
  Apache-2.0 (Rust's core, alloc and compiler_builtins) and the
  third-party notices (pack.rs LICENCES); `validate` refuses an image
  without any of them; a host test pins the list and each text (red on an
  empty list first).
- The denylist reads every string literal of apps/, services/, lib/ and
  drivers/ (260 files) besides the catalogs and the site, and knows
  "Bluetooth" and Windows File Explorer's dialog phrases (test red first).
- Freally Terminal's 16 colours: the theme's named colours, and blue,
  magenta and the bright set by one rule of Freally's (the kit green's
  saturation at 215° and 295°, lightness walked to 4.6:1 on the ground;
  brights 40% of the way to the text's end), in place of Tailwind CSS's
  values (MIT, uncredited). A test refuses every Tailwind value and checks
  4.5:1 in both themes (red on the old palette: "Dark colour 4 is
  Tailwind's 60A5FA"). The 256-colour cube stays xterm's, the standard.
- "every line of its own code" in Settings ▸ About (with where the other
  licences are), the README and the third-party notices.
- Found for the owner, not changed here: the fleet UI …

(the rest: `git show 336b716`)

### Copyright fixes on main: the deflate decoder written again from RFC 1951 alone, and the copy dialog in Freally's own words (the owner's choices, decisions-2026-12-05 § 5.1 and § 5.3)

`4b1ad43`, 2026-12-05

The decoder (lib/fimage/src/inflate.rs, host tools only, never in an image)
was a translation of zlib-licensed puff.c without its notice. Now: each
Huffman code one flat table indexed by the stream's next bits, the length
and distance bases worked out from RFC 1951 § 3.2.5's rule, the zlib wrapper
from RFC 1950. Proven: fimage's tests and three new ones; and the old and
new decoders side by side on all 142 PNGs in the repository (169 MB
inflated) and 994 cut and damaged copies: the same bytes, or both refuse.

The copy dialog: no phrase of Windows File Explorer's left ("A file called
… is already there.", "Put this one in its place", "Leave the one there",
"Choose file by file", "Same for the rest", "Tick the ones to keep:", "Show
the speed", "Working out the time…"); the behaviour and every test id the
same; the plan, the PRD and Live-To-Do's C3 follow, the dated Done notes
keep what was built then. Files' 16 host tests green.

The register, the decisions record and the changelog say both are done.

### Fix: the site gates read a leftover folder since the 2026-11-26 recovery; they read the site's own clone now. The UI kit synced (the retired wordmark's colours out, its accessibility layer in)

`7c83de3`, 2026-12-05

Cause: the recovery moved the docs site into its own clone beside this
checkout (`Freally OS Site`, which Freally Bugs' publish.py publishes from),
and every reader in xtask still joined "site" onto this repository.

Fix: util::site_dir() (the clone beside the checkout when it has site.json,
else site/), used by the site gate and build, the ladder and private-docs
gates, the denylist's site walk and the CDP site leg; its test watched red
on the old behaviour. The private-docs gate now follows publish.py's rule:
the site repository's own Markdown (README, its legal register) is never
published and passes, a planning doc is refused anywhere, and every
published file is read for task ids and planning names (test watched red
first). Reading the real site found "(TASK-116)" in a published page
source, taken out there (freally-os-site c03408c).

The UI kit: `cargo xtask sync-kit` to Freally Bugs' 6bf4a73d2da4: the
turning wordmark's tokens are gone (the fleet's rule; nothing in the OS used
them), and its new accessibility files are for the web apps (the OS takes
theme.css only).

(the rest: `git show 7c83de3`)

### The waits outlast each other: ffs and the updater 35 s for drv-nvme, vfs 40 s for ffs, programs 45 s for vfs, carried from phase-8 for v0.8.0 (the owner, 2026-12-05)

`6e923fb`, 2026-12-05

Cause: ffs and the updater waited 10 s for drv-nvme, vfs 10 s for ffs and
programs 15 s for vfs, each shorter than the layer below it.
Fix: 35, 35, 40 and 45 s, each outlasting the one below it; vfs's and
fstd's pinned by tests (red on main before, compile errors on the missing
constants, green now). From phase-8's 1182a70 (ffs, updater) and c47fcf8
(vfs, fstd).

### kernel: a channel read looks again after clearing READABLE: a message written as the last was read sat unsignalled (the crash test's quiet COM1)

`028d367`, 2026-12-05

ipc::read took the last message, dropped the queue's lock, and then
cleared READABLE on the empty queue it had seen. A write on another CPU
landing in between pushed its message and set READABLE, and the clear
then took that READABLE too: the message sat in the queue with nothing
saying so, and a reader waiting on READABLE slept until another message
came.

(the rest: `git show 028d367`)

### drv-nvme: a completion is read whole or not at all (a torn read lost commands), and an I/O command may take 30 s: carried from phase-8 for v0.8.0 (the owner, 2026-12-05)

`0ba2ec7`, 2026-12-05

Cause: drv-nvme read a completion's 16-byte entry with a plain copy and could
catch the controller half-way through writing it: the new phase bit with the
slot's old command id, so the ring stepped past its own command's completion
and waited for it in vain. Separately, a VM's disk can stall for seconds
behind its host's writes, and drv-nvme gave up an I/O command at 5 s.

Fix: the entry's last dword (command id and phase together) is read first,
then the other three (`completion_at`); an I/O command may take 30 s
(`IO_WAIT`, Linux's io_timeout), a slow one said in the log, never failed.
drv-nvme is phase-8's file whole: it differs from main's by these two fixes
alone (phase-8 fbb6634 and the drv-nvme part of 1182a70). The phase-8 commit's
@settings.time change is not carried (that spec is Phase 8's).

The owner, 2026-12-05: "Carry them to main", so a v0.8.0 tester never loses
a copy to it.

(cherry picked from commit fbb6634)

### Oscillate is now Freally Wavelyne: every mention renamed (owner, 2026-12-01; the shared kits re-synced from Freally Bugs)

`1de053c`, 2026-12-01

## 2026-11

### The soak's nine red, fixed: one file a wallpaper look (boot to the desktop 1,176 → 781 ms), the Rack sampled above a guest's notice, accounts says its count once registered, input.keys closes the launcher it opened

`ab63ea0`, 2026-11-19

The soak's first round failed the same nine specs both times it ran, so
they were the code, not the load:

(the rest: `git show ab63ea0`)

### v0.8.0 in Cargo.toml; SECURITY.md for the tester build; the showcase films the Brain's swap; the soak skips the planted panic

`e391659`, 2026-11-19

- cargo xtask version v0.8.0.
- SECURITY.md: the release key, people's data, updates and disks.
- Showcase tours: Swap(service, feature) swaps a service's other build in
  through the Brain mid-film; gpt: true gives the VM Freally OS's own disk.
  New tours: brain_swap (the clock from 12-hour to 24-hour, live, through
  the desktop's swap-demo-24h build), screensaver, accounts.
- brain_swap::arguments takes the build feature (swap-crash-test,
  swap-demo-24h) instead of a crash flag.
- The soak no longer counts the e2e door's planted test panic (test watched
  red).
- Calculator: two host tests (a third typed; a sum typed after a result).

### TASK-110, 111, 116, 092A done; the review's first findings fixed: account records private, the clipboard per session, device registers by plain moves

`26eaa11`, 2026-11-19

- Offline updates (TASK-110): the .fup format (PRD 3), fsi::fup, cargo xtask fup,
  the updater service (streams into the slot not running, first block last,
  checked against the signed hash and read back; conductor's BOOT_TRIAL and
  BOOT_SWITCH are the updater's alone), Settings > Update. drv-nvme gives each
  client only its partitions. @update.bad-signature, install, switch-back and
  fallback green.
- Settings > Hardware report (TASK-111): Copy through stage's clipboard, Save to
  Home > Exports.
- About names the licence, the brand terms and the third-party notices;
  Welcome says there's nothing to accept; the site gains a Documentation page
  (privacy, the network, checking an official image) in 18 languages (TASK-116).
- drv-nvme (TASK-092A): I/O completions on MSI-X entry 1; entry 0 masked and
  the admin queue polled (QEMU kept it ringing across a reset and its firmware
  missed the disk on 4 of 12 warm resets; 0 of 60 after). Every device
  register, configuration-space and MSI-X access in drv-nvme and devmgr goes
  through fstd::mmio: KVM's emulator refuses the AVX store the compiler chose
  for one and raised an invalid instruction.
- The review (120.2), first …

(the rest: `git show 26eaa11`)

### TASK-099, TASK-104, TASK-105: the crash test green; Settings; Files v0; the account dialogs

`53f7cd7`, 2026-11-19

- TASK-099: cargo xtask crash-test, 1,000 of 1,000 unclean resets whole,
  ffsck clean every time (load at version 6059, 45.6 min); a planted
  ordering bug is red at reset 3.
- TASK-104: apps/settings in two panes with Restore Defaults, OK, Cancel
  and Apply. Personalisation (theme and background live; scale with
  Automatic, Reduce Motion, 12/24-hour clock, screensaver and idle time at
  Apply), Accounts (change password, export; the Owner adds, imports,
  removes), About. A person's look lives in their account record and is
  shown after login and after a save. Stage: LOOK, SET_WALLPAPER (four
  looks, three newly rendered), SET_CLOCK -> EV_CLOCK, scale 0 = the
  screen's own. ffs RETIRE for a removed account's home.
- TASK-105: apps/files, Super+E: Home and Bin, rename, new folder, delete
  to <home>/.bin with restore and empty, list and grid, Ctrl+N windows,
  drag onto a folder or onto another window (stage CARRY / EV_DROP).
- TASK-103 so far: Welcome's import dialog; Settings' export and import.
- lib/fapp: the session screens' drawing as a library; windows fit the
  work area, open again at a new scale, more than one per program.
- Fixed: stale replies taken by the next …

(the rest: `git show 53f7cd7`)

### TASK-102, TASK-099 and TASK-103 so far: the session screens, the crash test, the account bundle; the heap frees large blocks

`0225e1f`, 2026-11-19

TASK-102: Welcome and Login, their own programs (apps/session), drawn
over a new stage window kind, Lock, that covers the Rack; the desktop
locked until accounts reports a session; Shut down (UEFI ResetSystem)
and Restart through conductor's POWER after ffs commits clean. Specs:
@welcome.form, @login.form (both themes), @login.restart,
@login.shutdown, @accounts.login (343 ms, budget 1 s).

TASK-099: cargo xtask crash-test: ffs runs a checkable load (load.rs)
and QMP resets it at random 1,000 times; each mount is ffsck'd with the
key and must be one whole transaction. A planted data-after-superblock
bug goes red at reset 3. Harness answers to QEMU 10.2's NVMe after OVMF
(misses at cold start; a filling variable store): fresh variables past
half full, a cold restart on a miss, counted and said.

TASK-103 so far: the .facct and FPK layouts in the PRD first; facct.rs
(tamper, truncation, wrong password; a swapped-chunk plant watched
red); export and import in accounts through ffs; @accounts.export,
@accounts.import.

(the rest: `git show 0225e1f`)

### Phase 4 (WIP): real-hardware time, log=screen, the last panic in Monitor → Faults

`3265882`, 2026-11-18

TASK-073: the kernel says where the TSC's frequency came from; BootInfo v3
carries the firmware's vendor; Monitor → Boot reads Firmware (HP) x s ·
Freally OS y s, and the clock's source under it.
TASK-074: \FREALLY\CMDLINE.TXT (dev and e2e bootloaders only) into BootInfo's
cmdline; log=screen (dev only): the logger draws the log until stage begins;
the last boot's panic marked in Monitor → Faults; syscall 38 test_panic (e2e
kernels only) for @monitor.last_panic. The guard now fails on an error
logged before the logger was up; e2e-no-stage leaves out what starts after
stage (conductor had been refusing its manifests unseen).

### Closeout review: what the slices found, fixed

`27d9d72`, 2026-11-18

The /simplify, /code-review and /security-review of Phases 0-3, in slices
(the boot chain; the kernel's user boundary; its scheduler and SMP; the rest
of the kernel; conductor; devmgr, logger and drivers; stage and the UI;
apps and cdpd; xtask and the host tools). Each fix with a test watched
failing first:
- vm_map did more than the VMO's handle allowed: a MAP-only handle mapped
  readable or runnable. Readable now needs READ, executable EXECUTE or READ.
- ioport_grant's range check wrapped and a 65,536-port count shrank to
  none: checked and refused.
- A mapping that failed part-way left its first pages mapped with nothing
  recorded, so a process kept frames its VMO had freed. Rolled back now
  (a ktest-only failure point in paging::map shows it).
- Conductor read requests into a fixed 1 KiB buffer: a larger message
  stayed at the channel's head and conductor woke for it forever. The
  logger had the same hole at 4 KiB. Both read whole now, through one
  fstd::ipc::read_whole that try_recv shares too.
- fsi's rechecks took the header's word for where the TOC was: they hold it
  where verify does, through one path.
- Monitor and Terminal use the protocol's list of boot stages.

### Phase 1 (WIP): GDT/TSS/IDT, the panic screen, frames, paging, heap, ktests

`aa8a309`, 2026-11-17

TASK-019: the GDT (selectors laid out for SYSCALL/SYSRET) and TSS with IST
stacks for #DF, NMI and #MC; the IDT with every exception and the APIC vectors
through one assembly stub; the panic screen (fscreen::panic, Noto): what
stopped, RIP, CR2 for page faults, the machine state; K0 stamped. An exception
table (.extable) turns a listed instruction's fault into an error (probes now,
user copies in TASK-025). @kernel.panic_screen: a deliberate ud2 stops on a
panic screen drawn exactly as the kernel logs it.
TASK-020: one bit per frame over every usable region; the kernel's own page
tables (direct map in 1 GiB pages, sections W^X, global); the identity map
gone; K1 stamped.
TASK-021: slab classes 16 B-2 KiB, whole frames above; #[global_allocator].
TASK-022: ktest!(name, { ... }) in .ktests; results on COM1; isa-debug-exit
33/35; cargo xtask test; a ktests gate and a clippy kernel/ktest gate in ci.
8 ktests pass: a million frame alloc/free pairs, ten million random heap
operations with no leak, text read-only (a write faults), data NX, W+X
refused, the identity map gone. A planted failing ktest turns it red.
Fresh VMs: a writable virtual FAT disk on AHCI stalled OVMF's first …

(the rest: `git show aa8a309`)
