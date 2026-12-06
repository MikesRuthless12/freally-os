# Freally OS

**A fast, private operating system where every line of code is written in-house.**

Press power and the desktop is up before you've sat down. Nothing runs that you didn't start, nothing phones home, and nothing updates without asking. No online account, no ads, no telemetry, and no AI inside.

Freally OS is written from the first instruction by Mike, the maker of the Freally music software. That covers its own UEFI bootloader, its own microkernel (Freally Core), its own drivers, its own compositor and toolkit, and every app. It's written in Rust, with Blender-rendered visuals in the Freally studio-hardware style.

> **Status: `v0.4.0`, First Light: the desktop, on the road to `v1.0.0`.** Nothing is downloadable yet, and nothing will be before `v1.0.0`. This repository is where the work happens in the open.


**Licence: [AGPL-3.0-only](LICENSE), with the [system interface exception](SYSTEM-INTERFACE-EXCEPTION.md), dual-licensed.** Free for everyone, forever; programs that run on it, Windows, macOS and Linux ones included, stay their makers'. A closed-source commercial licence is available on request: freallyproducts@gmail.com ([Licence](#licence)).
## What makes it different

- **Every line of its own code is written in-house.** The only outside code compiled in is the Rust toolchain's own `core`, `alloc` and `compiler_builtins` ([`THIRD-PARTY-NOTICES.md`](THIRD-PARTY-NOTICES.md)). A CI gate fails the build if anything else appears.
- **Sealed and signed.** Every system image carries an Ed25519 signature and a SHA-256 Merkle root, and Freally's own bootloader verifies both before anything runs ([`SECURITY.md`](SECURITY.md)).
- **Fast is a number.** Boot time, process count and memory are CI gates, not goals.
- **Reproducible.** Two clean builds of the same commit produce the same image hash, so anyone can check that an official image came from this source.

## Building

You need Ubuntu under WSL2 (or Linux) with KVM, QEMU and OVMF, and `rustup`. The repository pins its own Rust nightly in `rust-toolchain.toml`.

```sh
sudo apt install qemu-system-x86 ovmf build-essential
cargo xtask doctor            # checks KVM, QEMU, OVMF and the toolchain
cargo xtask keygen --dev      # a dev signing key in ~/.freally-keys/ (never in the repo)
cargo xtask run --flavour dev # builds, signs and boots it in QEMU
cargo xtask ci                # every gate, reported one by one
```

Always build through `cargo xtask`: the bootloader, the kernel and user space each need their own target and flags.

## Licence

The code and its art are licensed under the [GNU Affero General Public License, version 3 only](LICENSE): whoever shares a changed version, or lets people use one over a network, offers them its source under the same licence. Versions published from 2026-12-01 until 2026-12-04 remain available under the GNU General Public License, version 3 only, and those before 2026-12-01 under the Apache License 2.0 they were released under.

**The system interface exception** ([`SYSTEM-INTERFACE-EXCEPTION.md`](SYSTEM-INTERFACE-EXCEPTION.md), since 2026-12-05): a program that runs on Freally OS and uses it only through its system interfaces (its system calls, the interfaces its services, libraries and toolkit offer to programs, and its Windows, macOS and Linux layers) may be under any licence its maker chooses, closed ones included. Freally OS itself, and every changed version of it, stays under the AGPL.

**Dual licensing.** For anyone who wants to build it into a closed-source product without the AGPL's obligations, a commercial licence is available on request from freallyproducts@gmail.com. It covers the author's own code and art only, and never the brand. Freally OS itself stays free for everyone, forever.

**The brand** (the Freally name, logo and wordmark, and the product and app icons) is not licensed ([`TRADEMARKS.md`](TRADEMARKS.md), [`assets/LICENSE-BRAND.md`](assets/LICENSE-BRAND.md)). A fork is welcome under another name, with its own icons and its own signing key.

## Contributing

Issues, hardware reports and security reports are welcome. Pull requests aren't merged: only Mike changes Freally OS ([`CONTRIBUTING.md`](CONTRIBUTING.md) says why: the dual licence also needs him to hold the copyright of all of it, so outside code would first need a contributor licence agreement).

Freally OS is built openly with Claude Code as Mike's coding agent. The OS itself contains no AI.

Contact: freallyproducts@gmail.com
