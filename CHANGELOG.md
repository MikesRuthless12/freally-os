# Changelog

Every bug fix, with what broke, why and how it was fixed: [`docs/bug-fixes.md`](docs/bug-fixes.md).

All notable changes to Freally OS. Versions follow the ladder: `vX.Y.Z`, `-beta.N`, `-rc.N`.


## [Unreleased]

### Phase 8: the network and online updates (rung `v0.9.0`, tagged after `v0.8.0`)

- **Network cards, Freally's own drivers:** virtio-net, and Intel's e1000 and e1000e.
- **The network stack, every line its own:** Ethernet, ARP, IPv4, ICMP, UDP and DHCP; IPv6 with neighbour
  discovery, SLAAC and RDNSS; a DNS resolver (A, AAAA, CNAME chains, TCP when an answer is too big); TCP (RFC 9293)
  with NewReno. Every parser of network input is fuzzed in `ci --slow`.
- **TLS 1.3, its own client:** X25519 and P-256, AES-GCM and ChaCha20-Poly1305, certificate chains checked with
  Freally's own X.509 reader; RFC 8448's example handshake reproduced byte for byte. The clock now knows its time
  zone (Settings ▸ Date & time), so a certificate's dates are judged right.
- **HTTP over TLS** (`lib/fhttp`), and the shell's `fetch` in developer and test images.
- **Online updates, only when you ask:** the updater fetches a signed list of updates only when asked; Settings ▸
  Update shows each one's size and installs only on yes; a list older than the newest one already seen is refused,
  so a host replaying an old list can't hide a newer fix.
- **Settings ▸ Network:** every interface, and every connection the OS can make, each with why and when.
- **Monitor's Network tab:** packets and bytes in and out, drawn only while it's on screen.
- **Testing:** the CDP leg reaches the test VM over its network; `cargo xtask cdp --film` films a test's whole run,
  in VP9; GitHub's free runners run the gates on every push, on Linux, macOS and Windows, the image gates signed
  with throwaway keys made on the runner for that run alone; the local runners stay for the day GitHub is down.
- **Fixed on the way** (each in [`docs/bug-fixes.md`](docs/bug-fixes.md)): a message that arrived as the last one
  was read could sit unannounced, and a read that found nothing could leave a waiter spinning; an unexpected
  interrupt held off a processor's timer for good; the disk driver could read a completion half-written, and gave
  up on a slow disk too soon; the storage waits now each outlast the one below; a program ending while one of its
  threads still ran could see that thread's handles vanish; the logger no longer allocates on every read.

## [0.8.0] — 2026-12-06 — The tester build

Phases 4 to 7, closed together: `v0.5.0` to `v0.7.0` were reached on the way and are recorded here, and `v0.8.0` is the second tag, the first signed with the release key. Nothing is downloadable: people build it from the source.

### Phases 4–7: the laptop, the Brain, your own files and the tester build (rungs `v0.5.0` to `v0.8.0`)

- **On its laptop:** the desktop starts from a USB stick on its own screen and keyboard; Monitor tells Freally's
  start-up time apart from the firmware's; nothing ever writes to the laptop's own drive.
- **The Brain, in developer builds only:** Claude Code reads the running system, sees its screen and swaps a running
  service live, with rollback. Release images carry none of it, and a check proves it on every build.
- **FreallyFS, its own file system:** copy-on-write, a checksum on every block, snapshots, and each home encrypted
  with its own key. Cut off mid-write 1,000 times in tests, it came back whole every time.
- **Accounts that stay yours:** Welcome makes the owner's account on the first start and Login opens it; an account
  moves to another computer as one sealed file.
- **Settings and Files:** your look, accounts, updates and a hardware report you read before you send it; Files with
  a bin, dragging between windows, and copies you can pause.
- **Calculator:** exact decimals, standard and scientific, typed or pressed, with a history.
- **Updates from a file:** a signed update goes onto the half of the system that isn't running and starts on trial;
  if it doesn't start, the computer goes back to the version before.
- **The tester image:** one private image for virtual machines, with a guide for testers.
- **The release key:** made offline on 2026-12-05 and kept offline on two drives; `v0.8.0` is the first release
  signed with it, and a release bootloader now trusts it alone.
- **Fixed at the signing** (each in [`docs/bug-fixes.md`](docs/bug-fixes.md)): a build names the staging key in its
  header, so the release key's signature would have been refused, and the release is now re-keyed before it is
  signed; `cargo xtask verify` knows the release key; the films are kept through a clean of the build folders.

### Legal review (2026-12-05)

- **The owner's choices on the plan's live patents** (`docs/legal/decisions-2026-12-05.md` § 4): the arm64
  translator ahead-of-time plus an interpreter, no JIT; the Windows and macOS layers as a sidecar outside the app's
  sandbox; the JavaScript engine an interpreter first; Together's guests one-session seats with raw input, one share
  at a time, never a relay; AV1/VP9/Opus kept with their pools disclosed; extensions from their makers' own sources;
  backups as compressed archives of whole files; no adopters agreement signed; no short-range wireless stack of its own for now; .NET to full ECMA-335
  first; exFAT first after its patent ends, FAT32/FreallyFS split files second; his own designs instead of holds
  (a clean stop with a green edge line, gestures on the trackpad, results into a picked range, a Split/Join/Pattern
  tool, grayscale GPU text, a display switch); the showcase films in AV1/VP9.
- **Wireless headphones, keyboards and mice, two ways** (§ 8): now, through a USB wireless audio transmitter (a USB
  sound card to the OS) and keyboards and mice with their own USB receiver; about 2028, a wireless stack of Freally's
  own for the standard's oldest versions, once their patents have ended. Every workaround is now weighed against
  what it replaces and offered with how close it comes, measured.
- **Found by the copyright check and fixed** (§ 5): a deflate decoder translated from zlib-licensed `puff.c`
  (rewritten from RFC 1951 alone, with identical output on all 142 of the repository's PNGs and 994 damaged copies); the
  licence texts now on every image (`/system/licenses`, refused by `validate` without them); the denylist reading
  every program's own strings, and knowing more marks and Explorer's phrases; Freally Terminal's own 16 colours in
  place of Tailwind CSS's (each reads at 4.5:1 or better); people's names and handles in the research doc (out of the files and the history); the
  copy dialog's Windows phrases (Freally's own words); credits for Unicode's data and curve25519-donna's layout; the
  PRD's lawyer lines; "-style" names out of the plan; the clean-room rule widened to every layer.
- **A real producer's name scrubbed from the public history** (29 commit ids changed, tips unchanged).
- **`docs/FreallyOSPaidOptions.md`**: every paid option, for later, if money allows.
- **The legal check before downloads:** before `v1.0.0`'s, again at `v2.0.0`, and at every release after.

- **The register** (`docs/legal-review.md`): every feature of Phases 0–8 cleared, changed or flagged, with the patents
  searched and their status; **the gate** (`cargo xtask legal`; `release-local`, `site-build` and `ci` run it):
  nothing flagged is released.
- **The owner's choices:** a task list starts only after the whole plan is checked (a background agent lists what's
  built and planned, another checks the patents in force, he okays and chooses); patents licensed royalty-free to
  every implementer are allowed, credited, and nothing needing a paid licence; FreallyFS kept as it is against
  Apple's US 8,849,876 (it never overwrites committed data, and has no leaf step).
- **Argon2 cleared** (2026-12-06): no IPR disclosed on RFC 9106 or its draft (the IETF's own search), so nothing in the
  register is flagged and the legal gate lets releases and the site through.
- **Credited:** the published test vectors (IETF RFCs, NIST, C2SP Wycheproof under Apache-2.0, its text in
  `licenses/Apache-2.0.txt`).

### Licence

- **AGPL-3.0-only from 2026-12-04, with a closed-source commercial licence on request**
  (freallyproducts@gmail.com). It stays free for everyone, forever. Versions published before
  this keep the licence they were published with.
- **The system interface exception** (2026-12-05, `SYSTEM-INTERFACE-EXCEPTION.md`): programs that
  run on Freally OS, Windows, macOS and Linux programs through its layers included, may be under any
  licence their makers choose. Freally OS itself stays AGPL-3.0-only.

## `v0.4.0`: First Light, the desktop (2026-11-18)

The first four rungs, closed together: `v0.1.0` to `v0.3.0` were reached on the way and are recorded here, and `v0.4.0` is the first tag. Nothing is downloadable, and nothing will be before `v1.0.0`.

### `v0.1.0`: the foundation

- Freally OS's own UEFI bootloader, `freally-boot`: it reads the signed system image, checks its Ed25519 signature, every block through a Merkle tree and every file's hash, and says on screen why it refused one that fails. Its text is drawn in Noto Sans by its own TrueType rasteriser.
- The image format, `fsi` (`lib/fsi`), and `cargo xtask pack`, `keygen` and `sign`.
- Every crate is in this repository: a gate refuses any crate from outside it. Others refuse AI code, the denylist's words, a missing SPDX line, and the private planning documents.
- `cargo xtask ci` (every gate, logged), `ci-linux` (the same in a Docker container, with reproducible builds), the release path, and `showcase` (films of the real OS).
- The CDP leg: specs drive the real VM over the Chrome DevTools Protocol, one per feature in `e2e/os/coverage.json`.

### `v0.2.0`: Freally Core, the kernel

- The handoff from UEFI, the kernel's own page tables and a direct map of physical memory, a heap, and its test harness (every test run inside the kernel).
- Interrupts and time: the local APIC (xAPIC and x2APIC), the I/O APIC, HPET and the TSC-deadline timer.
- Objects and handles with rights, address spaces with PCIDs, W^X everywhere, SMEP and SMAP; threads, a scheduler with four classes, system calls, channels with handoff, events and waits.
- Conductor, process 1, started from the signed image; fault reports for crashed programs, and a last-panic page read on the next boot.
- The docs site, in 18 languages, tested over CDP in headless Chrome.

### `v0.3.0`: services, drivers and the seal

- Every processor core: the other cores started through a trampoline, a scheduler per core with work stealing, TLB shootdowns, and K3 when every core is online.
- Manifests for every service, conductor's ELF loader, grants, a directory, and restarts with backoff.
- The logger, devmgr (ACPI and PCIe), and drivers for the firmware's screen, the PS/2 keyboard and mouse, and the serial ports.
- A/B slots with trial boots: an update that doesn't start falls back to the last good one on its own.
- `xtask validate`: conductor re-checks each file it maps; each flavour proven to hold only what it should.

### `v0.4.0`: First Light, the desktop

- Tokens from the fleet's UI kit, the hardware set's renders and the OS's own (the Studio wall, the Rack, window strips, icons), and Noto Sans and Noto Sans Mono throughout.
- Freally UI: the widget tree, layout, text, themes, scale, and an accessibility tree for every window.
- Stage, the compositor: windows, damage, focus, shortcuts, light and dark, and the fleet cursor (a ring and its dot).
- The desktop: the Rack with its app keys and clock, and the launcher (Super).
- Freally Terminal and Freally Shell, with `help`, `ps`, `boot`, `log`, `mem`, `uptime` and more.
- Monitor (Super+M): every process with what it's for, the boot stage by stage, faults and the log.
- `cdpd`, the test door's other half: the DOM and accessibility trees, the guard (any error or fault fails a spec), and the inventory (every control worked by a spec).
- The boot gate, `cargo xtask boot-check`: five boots to the desktop, median 539 ms (the gate is 3,000), 9 processes, each described, 37 MiB in use.
