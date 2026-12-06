# Bug fixes: Freally OS

Every bug fixed in Freally OS, newest first: what broke, why, and how it was fixed, in the
words of the commit that fixed it, with its hash and date. Part of the changelog.

Gathered from the history by Freally Bugs' `fixes/harvest.py` (the owner, 2026-12-03:
*"i need all my repos/apps bug fixes to be somewhere and how i fixed them, like the
cause and everything as a part of my changelogs"*). It is run again after each fix;
a fix's commit says what broke, why, and how it was fixed.

9 fixes, the newest on 2026-12-01.

## 2026-12

### Oscillate is now Freally Wavelyne: every mention renamed (owner, 2026-12-01; the shared kits re-synced from Freally Bugs)

`af1559d`, 2026-12-01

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
