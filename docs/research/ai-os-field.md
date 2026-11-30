# THE 10X BAR: the AI-built OS field, first scorecard (v0.8.0)

Private. Written 2026-11-19 (TASK-117) for Mike to read. Every peer row has its source and date; Freally's rows are measured on this machine. ⛔ The bar is internal: public copy says "10x" only for an axis this page proves (GTM § 11).

**How to read it.** For each of the seven axes: the best AI-built OS on that axis (never cherry-picked), Freally OS's own number, and a verdict: **10x** (proved), **ahead** (better, not proved 10x), **level**, or **behind**. An axis not at 10x becomes a question in Phase 8's planning.

## The field (as of November 2026)

| OS | What it is | Built how | Source (date) |
|---|---|---|---|
| **Antigravity 2.0's OS** (Google) | A barebones kernel with process and memory management, a filesystem, video and keyboard drivers; ran FreeDoom. A demo, not a product | 93 parallel Gemini 3.5 Flash agents, about 12 hours, 2.6 B tokens, about $917 of API time; the "single prompt" was thousands of lines | [Google's post](https://antigravity.google/assets/blog-posts/google-antigravity-built-an-os.md); [the 93-agent breakdown](https://mcp.directory/blog/antigravity-os-demo-93-agents-breakdown); [TechStories India](https://techstoriesindia.com/google-antigravity-2-ai-agents-built-os-gemini-flash/) (I/O, May 2026) |
| **Ginux** (Gregory Kurtzer) | A Rust x86-64 kernel that runs an unmodified Linux userspace (Rocky Linux 10's systemd to multi-user.target), one UEFI image. QEMU only: no real-hardware profile, no GPU or NVMe, no security audit; 82 Linux syscalls whole, 245 partly | An AI agent, 11 days; closed to new pull requests on 4 Nov 2026, "a research prototype" | [It's FOSS](https://itsfoss.com/news/ginux/); [Linuxiac](https://linuxiac.com/?p=221887); [TechSpot](https://techspot.com/news/114422-rocky-linux-creator-built-new-not-linux-kernel.html) (2 Nov 2026) |
| **NULLos** | Its own UEFI bootloader, kernel, and a self-hosting-capable C compiler; closed source "for security"; no independent testing found | One developer with AI | [Phoronix](https://www.phoronix.com/news/NULLos) (30 Oct 2026) |
| **PromptOS** (offbyone1) | x86-64, 115,000+ lines of C: a kernel with SMP and memory management, a VFS, a networking stack, a windowed GUI. QEMU and Hyper-V; no independent check | "100% AI", about six weeks of prompting | [its repository (mirror)](https://gh.r-mj.com/offbyone1/PromptOS) (2026) |
| **vibix** (dburkart) | A Rust x86-64 kernel; early (repository from April 2026, 56 open issues) | Autonomous Claude and Cursor agents planning, coding, reviewing and merging | [its listing](https://awesome.ecosyste.ms/projects/github.com%2Fdburkart%2Fvibix) (2026) |
| **VibeOS** (kaansenol5) | aarch64: boots QEMU and a **Raspberry Pi Zero 2 W** (SD card, USB keyboard); claims a browser, DOOM, a C compiler and Python | 64 Claude Code sessions | [Wikipedia](https://en.wikipedia.org/wiki/VibeOS); [the author's post](https://kaanse-com.pages.dev/blog/vibeos) (Jan 2026) |
| Vib-OS | A macOS-style desktop that reviewers found mostly missing (no file delete, no network) | AI-generated | [Hackaday](https://hackaday.com/2026/03/04/trying-a-vibe-coded-operating-system); [Tom's Hardware](https://www.tomshardware.com/software/operating-systems/ai-vibe-coded-operating-system-is-so-bad-it-cant-even-run-doom-vib-os-cant-connect-to-the-internet-browser-app-is-an-image-viewer) (Mar 2026) |

## The seven axes

### 1. Runs on real hardware

- **Best peer:** VibeOS, on a Raspberry Pi Zero 2 W (the author's claim, and Wikipedia's "successfully tested"). Antigravity's, Ginux, PromptOS, vibix: virtual machines only.
- **Freally OS:** built for the owner's HP OMEN (x2APIC and hybrid cores, its i8042, its EDID, NVMe), but **not yet proved on it**: the laptop rows (L1–L11) wait for the owner's restart. Every test today is QEMU/KVM.
- **Verdict: behind** until the OMEN boots. *Question for Phase 8:* which machines beyond the OMEN, and how many, make 10x here (VibeOS has one board)?

### 2. Proof it works

- **Best peer:** none publishes a test suite that a reader can run and count. Ginux shows systemd reaching multi-user.target; Antigravity's showed FreeDoom on stage after a live fix.
- **Freally OS (measured):** 524 host tests; 46 kernel tests run on every CPU (360 runs, all pass); 85 end-to-end specs driving the real OS over CDP (every control swept, every error guarded); a crash test of 1,000 random power cuts with ffsck clean after each; 500 calculator sums checked against an independent reference; every new gate watched failing before it's trusted.
- **Verdict: ahead**, by a margin no peer can be measured against (they publish no counts). Not called 10x: a ratio needs a peer number. *Question:* is "the peer publishes nothing" enough to claim it, or do we count a peer's own tests from its repository (Ginux, PromptOS)?

### 3. Boot speed

- **Best peer:** no peer publishes a boot time. Ginux's own write-up describes a QEMU boot to systemd's multi-user target with no time.
- **Freally OS (measured, QEMU/KVM, 2 CPUs, this machine):** the desktop's first frame (S4) at **0.78 s** from power-on (a CDP boot, 2026-11-19 ~10:40, once each wallpaper look became a file of its own: before, every look was checked and copied at start-up and S4 was at **1.16 s**, the kernel's start (K0) at 0.39 s, the hardware report's boot timeline; a first boot with more to start took 2.73 s). The five-boot median comes with `boot-check` at the closeout (120.4).
- **Peers in the same QEMU:** **not yet booted here.** Ginux, PromptOS and vibix are open source and can be: that's the comparison this axis needs, and it isn't done.
- **Verdict: unproved.** *Question:* boot Ginux, PromptOS and vibix in this QEMU before v0.9.0 (they're downloads of code we didn't write: run in a throwaway VM, nothing else)?

### 4. Security

- **Best peer:** NULLos claims security by being closed source; Ginux states it has no security audit. None signs its images or verifies them at boot.
- **Freally OS:** every image Ed25519-signed and verified whole by the bootloader (a Merkle tree over every block), refused otherwise; A/B slots with three tries and automatic fallback; encrypted homes (Argon2id → XChaCha20-Poly1305, the key wiped from all of RAM after logout, proved by scanning guest memory); a write interlock that refuses any block outside Freally's own partitions; updates refused unless signed by a key the bootloader trusts; every line in-house (a gate fails on any outside crate); a release key made offline onto USB drives only.
- **Verdict: ahead** on every point a peer documents; not "10x" (no shared measure). *Question:* adopt a countable measure (for example, the CWE classes ruled out by construction, or an outside review) so this axis can be scored?

### 5. Completeness

- **Best peer:** PromptOS claims networking and a windowed GUI; VibeOS claims a browser, DOOM, a C compiler and Python; Antigravity's ran FreeDoom. None is checked by a third party except Vib-OS, which reviewers found mostly missing.
- **Freally OS:** a desktop with the launcher; Terminal and Freally Shell; Monitor; Settings (look, accounts, update, hardware report, about); Files with a copy engine (reflinks, verify, conflicts, pause); Calculator; accounts with encrypted homes, export and import; FreallyFS with snapshots and crash safety; offline updates with switch-back. **No network, sound, USB or browser yet.**
- **Verdict: behind** on breadth (no network, browser or compiler), **ahead** on depth (every feature specified, tested end to end). *Question:* which of network, a browser or a compiler should move earlier, given the peers claim them?

### 6. Self-hosting

- **Best peer:** NULLos (a self-hosting-capable C compiler, its maker's claim); VibeOS (a C compiler and Python on the device).
- **Freally OS:** none yet: it's built on a Linux host. The Freally language (FR-064) and self-hosting are far on the ladder.
- **Verdict: behind.** *Question:* bring a minimal on-device toolchain forward, or accept being behind on this axis until the language phases?

### 7. Longevity

- **Best peer:** none is maintained as a product: Ginux closed to pull requests on 4 Nov 2026; Antigravity's was a one-day demo; vibix and PromptOS are early hobby repositories.
- **Freally OS:** a published road to 1.0 and beyond, 81 commits since its first on 17 November 2026, A/B updates that can always be undone, a closeout per phase that runs every gate, and a plan whose every step has a test.
- **Verdict: ahead**; 10x isn't measurable against projects that have stopped. *Question:* define longevity as something countable (years of signed updates? releases a year?).

## Summary

| Axis | Best peer | Freally OS | Verdict |
|---|---|---|---|
| Real hardware | VibeOS (a Pi Zero 2 W) | not yet on the OMEN | behind |
| Proof it works | none published | 524 + 46 + 85 + 1,000 + 500 | ahead (unmeasured ratio) |
| Boot speed | none published | desktop at 1.16 s (QEMU/KVM) | unproved: peers not yet booted here (none publishes a ready image; booting one means building it with its own scripts on this machine, which waits for Mike's word: 2026-11-19, PromptOS's README builds with `scripts/make-iso.sh`, and no Ginux image was found) |
| Security | none signs or verifies | signed, verified, encrypted, interlocked | ahead (no shared measure) |
| Completeness | PromptOS, VibeOS (claims) | desktop + six apps, no network | behind on breadth |
| Self-hosting | NULLos, VibeOS | none | behind |
| Longevity | none maintained | road to 1.0, updates, closeouts | ahead |

**No axis is proved at 10x today.** Three are ahead without a ratio, three are behind, one is unmeasured. Each becomes one of Phase 8's planning questions (above).

*Not done in this scorecard:* booting the open-source peers in this QEMU (axis 3). Their source wasn't downloaded or run here.
