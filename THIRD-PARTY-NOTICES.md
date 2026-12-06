# Third-party notices

Every line of Freally OS's own code is written in-house. The only outside code compiled into it is the Rust toolchain's own libraries, listed below, until Freally's own language replaces them. Outside **data** (fonts now; device firmware later) may be MIT, Apache-2.0, CC-BY-4.0 or, for fonts, OFL-1.1, and is always 100% free.

| Component | Where it's used | Licence | Source |
|---|---|---|---|
| Rust `core` | every crate | MIT OR Apache-2.0 | <https://github.com/rust-lang/rust> (`library/core`) |
| Rust `alloc` | crates that allocate | MIT OR Apache-2.0 | <https://github.com/rust-lang/rust> (`library/alloc`) |
| Rust `compiler_builtins` | every target (memcpy, 128-bit arithmetic, …) | MIT OR Apache-2.0 | <https://github.com/rust-lang/compiler-builtins> |

Rust's `core` carries tables generated from **the Unicode Character Database** (Unicode, Inc., under the Unicode License v3, its text at <https://www.unicode.org/license.txt>), which Freally OS uses through `core::char`.

**Credited for a layout, not code (2026-12-05):** `lib/fcrypto/src/ed25519.rs`'s radix-2^51 field load and canonical encoding follow the layout of **curve25519-donna** (Google Inc., BSD-3-Clause, <https://github.com/agl/curve25519-donna>); the steps are largely fixed by the mathematics, and the code is Freally's own.

The host tools (`xtask`, `cdp-host`, `cdp-runner`) also use Rust's `std` (MIT OR Apache-2.0). They run on the build machine and are never part of a Freally OS image.

**On every image, `/system/licenses`** (2026-12-05, the owner's choice): `AGPL-3.0.txt` (Freally OS's own code), `OFL-1.1.txt` (the Noto fonts, below), `Apache-2.0.txt` (Rust's `core`, `alloc` and `compiler_builtins`, used under the Apache-2.0 side of their MIT OR Apache-2.0 licence) and this file. The `validate` gate refuses an image without them.

## Fonts, loaded as data (owner, 2026-11-17)

Freally OS is set in **Noto**, everywhere from the boot screen on. The fonts are data, never code: every line that reads and draws them is Freally's own (`lib/ffont`).

| Font | Where it's used | Licence | Source |
|---|---|---|---|
| Noto Sans 2.015 (Regular, Medium, SemiBold; unhinted) | the interface, the boot and integrity screens | SIL Open Font License 1.1 | <https://github.com/notofonts/latin-greek-cyrillic> |
| Noto Sans Symbols 2 2.008 (Regular; unhinted) | the interface's ✓ (Noto Sans has none) | SIL Open Font License 1.1 | <https://github.com/notofonts/symbols> |
| Noto Sans Mono (Regular) | Freally Terminal, code, and the interface's arrows (Noto Sans has none) | SIL Open Font License 1.1 | <https://github.com/notofonts/latin-greek-cyrillic> |
| `assets/fonts/noto/boot-atlas.fatl` | the boot screen's glyphs, pre-rendered from Noto Sans by `cargo xtask atlas` | SIL Open Font License 1.1 (as the fonts it comes from) | this repository |

The licence is in [`assets/fonts/noto/OFL.txt`](assets/fonts/noto/OFL.txt), copyright 2022 The Noto Project Authors.

## Test data, never in an image (credited 2026-12-05, TASK-LEGAL1)

The host tests check Freally's own code against published test vectors. They are compiled into tests only, never into a Freally OS image.

| Data | Where it's used | Licence or terms | Source |
|---|---|---|---|
| Test vectors from IETF RFCs 5869 (HKDF), 7748 (X25519), 8032 (Ed25519), 8439 (ChaCha20-Poly1305), 8448 (TLS 1.3 example handshakes) and 9106 (Argon2) | `lib/fcrypto/tests/`, `lib/ftls/tests/` | the IETF Trust's Legal Provisions Relating to IETF Documents (the RFCs © the IETF Trust and their authors) | <https://www.rfc-editor.org/> |
| The examples of FIPS 180-4 (SHA-2) and FIPS 197 (AES), and SP 800-38D's GCM test cases | `lib/fcrypto/tests/` | works of the U.S. government (NIST), not subject to copyright in the United States | <https://csrc.nist.gov/> |
| C2SP Wycheproof's test vectors (AES-GCM, ChaCha20-Poly1305, X25519, P-256 ECDH, RSA, ECDSA), converted to compact lines by `gen_wycheproof.py` (from Phase 8) | `lib/fcrypto/tests/wycheproof.txt`, `lib/fx509/tests/wycheproof_ecdsa.txt` | Apache License 2.0 (Copyright Google LLC and the Wycheproof authors); the licence's text is [`licenses/Apache-2.0.txt`](licenses/Apache-2.0.txt). Changed: only the lines' form (the values are as published) | <https://github.com/C2SP/wycheproof> |

The test cases made by Freally's own scripts (`gen_*.py`) are written with Python's `cryptography` library as a host tool; none of its code is in the repository or an image.

**Device firmware** (from Wi-Fi and the GPU phase) will be loaded onto devices as data and listed here, each with its licence and source. None is used yet.

**In the repository, never in an image:** the `security-audit` skill by Cloudflare, Inc. (`.claude/skills/security-audit-skill-main/`, guidance for Claude Code's security reviews; never compiled, never in a Freally OS image), under the MIT License, its text and copyright notice beside it in [`LICENSE`](.claude/skills/security-audit-skill-main/LICENSE). Source: <https://github.com/cloudflare/security-audit-skill>.

**In the repository, never in an image:** `.claude/CLAUDE.md` (behaviour guidelines for Claude Code; never compiled, never in a Freally OS image) is the `CLAUDE.md` of *andrej-karpathy-skills* by forrestchang, word for word, under the MIT License as that project states it (its README's *License* section and its `.claude-plugin/plugin.json`; the project has no `LICENSE` file and gives no copyright line). Source: <https://github.com/multica-ai/andrej-karpathy-skills> (formerly `forrestchang/andrej-karpathy-skills`). The MIT License's text, as it applies to that file:

> Permission is hereby granted, free of charge, to any person obtaining a copy of this software and associated
> documentation files (the "Software"), to deal in the Software without restriction, including without limitation
> the rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, and to
> permit persons to whom the Software is furnished to do so, subject to the following conditions:
>
> The above copyright notice and this permission notice shall be included in all copies or substantial portions of
> the Software.
>
> THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE
> WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR
> COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR
> OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.

**Tools, never linked in:** QEMU, OVMF, Docker, Google Chrome, Node.js, ffmpeg, Blender, OpenSSL's command-line tool and Python (with its `cryptography` library, for generating test cases) run on the build machine only.

The no-third-party gate (`cargo xtask ci`) fails if `Cargo.lock` ever lists a package from outside this workspace.
