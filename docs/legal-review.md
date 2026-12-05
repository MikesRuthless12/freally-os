# Legal review — Freally OS

Kept under the owner's rule *Always legal, always disclosed* (2026-11-30). Claude is not a lawyer: this records
what was checked, against which licence or rule, and what was done. The full register (every feature's
verdict and the project's whole history) is TASK-LEGAL1, still to write; this file starts with the licence.

## The history audit (2026-12-05, report only)

Every pushed commit on every branch (`main`, `phase-8`; 175 commits), and the releases, read on 2026-12-05 by the fleet's audit (`audit_repo.py --pushed`). Report only: nothing in the history was changed then (the addresses were rewritten later the same day: see the end of this section).

- **No secret or key** (15 patterns; no key file was ever committed); the scan's "password" hits are the login and account code and its interface strings. **No media file** in any commit; the five fonts are OFL-licensed with their texts. **No paid-plan wording** at the tip. **No real person's name** (the 2,352 names of MIDI Master's former roster, exact case: the matches are ordinary words, "Flavour", "Problem", "Next"); **no sample-pack name**.
- **Releases:** none on GitHub. **Actions artifacts:** none live.
- **Outside text in the repository, found 2026-12-05:** `.claude/skills/security-audit-skill-main/` is Cloudflare's security-audit skill under the MIT License, its licence beside it; it was not listed, and now is in `THIRD-PARTY-NOTICES.md`. `.claude/CLAUDE.md` is a word-for-word copy of the `CLAUDE.md` of a public GitHub project that carries **no licence** (so, by default, all rights reserved): **flagged**, for the owner's decision (replace it with the project's own words, take it out, or both, with the history), since taking it out is a deletion.
  - **Corrected and cleared later the same day (2026-12-05):** that project *does* carry a licence: **MIT**, stated in its README's *License* section and in its `.claude-plugin/plugin.json` (author forrestchang). The scan above looked only for a `LICENSE` file, which the project lacks, and read that as no licence: that was wrong. The file is the project's, byte for byte (the same SHA-256, `694a2d72…`). The owner's account: he chose it and read it over himself until it said what he wanted, for each project (*"the claude.md file was written by me using ai, but i read it over and over myself to ensure it was what i wanted"*). Choosing and reading it makes it his choice, not his text; under MIT it may stay, credited. So it **stays**, nothing taken out and no history rewritten, and it is credited in `THIRD-PARTY-NOTICES.md` with the MIT text. **Cleared.**
- **Authors:** every commit is the owner's or Claude's at his direction; no outside contribution was ever merged. Two things about the addresses, both already public, for the owner to decide on (changing them means rewriting the public history, which he has not asked for):
  - **59 commits** (around 2026-11-25) carry an **empty author and committer address** (only the name, Mike Weaver). Most likely the rewrite of 2026-12-01 that took a personal address out of the fleet's histories left them empty here; nothing is exposed by it.
  - **4 commits** of 2026-11-24 (then `c377e86`, `759b3a8`, `b837243`, `3f32fa0`) had the **committer `root@(this PC's name).localdomain`**: a Linux machine's default address, made from the computer's name, which is the owner's public handle. No private address is in it.
- **Rewritten on 2026-12-05, at the owner's word** (*"let's go ahead and do the scrub for all my apps that are public ONLY right now for my personal email addresses"*; his rule of that morning: only freallyproducts@gmail.com appears in any repository). Every pushed branch and tag (`main`, `phase-8`, `v0.4.0`):
  - **the author, committer and tagger addresses** that were his GitHub account's personal address (238 entries, the `v0.4.0` tagger among them) and the PC-name address above are now **freallyproducts@gmail.com**. The four commits are now `5b6d15a`, `7b4bf25`, `0d734f7` and `cedb077`;
  - **the files of every commit are unchanged**, except this register's own line above, where the PC-name address is now described rather than written out;
  - **the 59 empty addresses stay empty:** nothing is exposed by them;
  - **every commit id changed.** The old history is kept as a verified bundle on the owner's PC (`_rewrite-backups\2026-12-05\address-scrub\`), never published, with a map from old ids to new. GitHub may keep the old commits reachable by their exact id for a while; nothing links to them, and there are no forks.

## Planned, not built yet: the Windows, macOS and Linux layers, the Freally apps, and a sale (2026-12-05)

The owner asked (2026-12-05) whether the layers that run other systems' programs (Phase 13 Linux, Phases 28–29 Windows, 29A–29C macOS) can stay dual-licensed, and what a sale would mean (*"if they buy me out for the OS … would i have to include all my apps, and could i charge more because all my apps would be inside of it?"*). None of it is built, so these are the rules each phase is held to; each phase writes its own verdicts here at its planning.

- **The dual licence holds, if every line is his.** A commercial licence, or a sale, can only cover code he holds the copyright of. The layers are written clean-room, from public documentation and black-box tests (the charter; the roadmap's Phases 28–29C): no Wine (LGPL-2.1-or-later), no ReactOS (GPL), no Darwin or XNU (APSL), no Linux kernel code (GPL-2.0), no Microsoft or Apple file. Code under those licences could never go into a closed edition, so it stays out, and each layer is then as dual-licensable as the rest of the OS.
- **What the licence doesn't settle there:**
  - *Reimplementing an interface:* the U.S. Supreme Court held Google's reuse of Java's API declarations a fair use (*Google LLC v. Oracle America*, 2021), one case on its facts in one country. What answers a complaint is the clean-room record: who wrote what, from which public document.
  - *Patents:* the interfaces are names and behaviours, but what sits behind them (file formats, codecs, compression) can be patented. Each technique is searched before it is built (the fleet's rule since 2026-12-05: no live patent).
  - *Trademarks:* plain factual words only ("runs Windows programs"), never another's logo or name as Freally's own.
  - *The programs people run* are bound by their own licences, which bind the person running them, not the OS. ⚠ To check at Phase 29A: Apple's standard licence for App Store apps allows their use on Apple-branded products, so the macOS layer may serve mainly apps sold outside the App Store under their own terms; read the current text then.
  - *Linux programs:* the kernel's own licence note says programs that use it through normal system calls are not its derived works; likewise a Linux layer of Freally's own does not become GPL by running a GPL program. A GPL program shipped *with* the OS would keep its own licence; the charter keeps outside programs out of the image.
- **The owner asked to know now, before going on** (*"i need to know that it will be the case right now before moving on with "Freally OS""*): yes, as planned the layers keep Freally OS AGPL-3.0-only and dual-licensed. His plain-language guide is `Havoc Software\AGPL-3.0.md` › *Freally OS* (on his PC).
- **Recommended, his decision before Phase 13 or the first outside app: a system-interface note.** An AGPL § 7 additional permission, like Linux's `Linux-syscall-note`, saying that programs which run on Freally OS or use its system interfaces (the Windows, macOS and Linux layers included) are not covered by its AGPL. The OS itself stays AGPL-3.0-only (`AGPL-3.0-only WITH` the note), nobody can close the OS without his commercial licence, and app makers, closed ones included, know their apps stay theirs. Not added: it changes the licence's wording, so it waits for his word.
- **The roadmap's "IP-lawyer check is scheduled" (Phases 28 and 29A, PRD § 15 Q12 and Q17)** is answered by the owner's rule of 2026-12-01 (clean by construction, no lawyer): the clean-room record and a patent search per technique, the verdicts here.
- **The Freally apps on Freally OS** (Phase 30) are separate signed packages, installed by choice, never in the system image. Each app is its own work under its own dual licence, and its outside parts (crates, the downloaded ffmpeg, fonts) keep their licences.
- **A sale (a buyout): his decision and his price.**
  - *What can be sold:* his own copyright, all or part, by an exclusive licence or an assignment; the Freally names (`TRADEMARKS.md`; not registered, and the USPTO search is still his to run); his future work only if he agrees to it. Never anyone else's parts.
  - *What a sale can't undo:* every version already published under the AGPL (and the earlier GPL and Apache versions) stays under that licence for everyone, forever. A buyer gets the right to make closed versions and to license them, never the power to take the open ones back.
  - *The apps don't have to go with it:* they are separate works and separate packages. The OS can be sold alone, with some apps or with all; an app he keeps can be licensed to the buyer instead of sold. If an app has to come out of an OS that is sold, something new of his takes its place (his words), only if it must.
  - *Including the apps puts more on offer:* more code, more years of work, more products, all dated and documented by the commits and the roadmaps. What that is worth is whatever a buyer agrees to.
  - *What a buyer will check:* that he holds the copyright (no outside contribution without a contributor agreement, as now); the AI-authorship question (*The licence*, below: purely AI-generated material has no copyright in the US, so what a sale transfers with certainty is his own authorship, selection and arrangement); every outside part's licence (`THIRD-PARTY-NOTICES.md`); and these registers.
  - *If he sells the copyright, it is no longer his:* he could go on working on it only as the contract allows (the AGPL versions stay open to him as to anyone, unless he agrees otherwise). A sale is a contract that the buyer's lawyers write. Claude is not a lawyer, and a sale is the one moment where paying for his own adviser out of the price is normal; free help comes first (the Software Freedom Conservancy, the Software Freedom Law Center).

## The licence: AGPL-3.0-only, with a commercial licence on request (2026-12-04)

- **What changed.** From 2026-12-04 the project's own code is under the GNU Affero General Public License,
  version 3 only (`LICENSE`, the text as gnu.org serves it). Versions published from 2026-12-01 until then stay GPL-3.0-only, and those before 2026-12-01 Apache-2.0, as they were published. The author also offers a closed-source
  commercial licence on request (freallyproducts@gmail.com), for anyone who wants to keep their changes
  closed; the operating system itself stays free for everyone. The owner's words: *"i want to ensure that anyone can
  modify it, but if they do they have to share their code"*; *"if they want my version then they have to
  contact me and buy a license from me"*; *"i am never planning on selling it"*; and for every repository,
  public and private: *"i want all my repos, public and private to adopt this dual-licensing"*.
- **Who can relicense.** Only the copyright holder. Every commit in this repository's history is the owner's
  (under his two author names) or written by Claude at his direction; no outside contribution has been merged.
  Checked 2026-12-04: all 173 commits on every branch are authored by Mike Weaver; the only co-author is Claude.
- **Outside contributions.** None accepted without a contributor licence agreement, since the commercial
  licence needs the author to hold the copyright of all of the code (`CONTRIBUTING.md`, said in the README).
  There is no CLA yet, so pull requests are closed unmerged and the change is asked for as an issue.
- **AI-written code (an open question, disclosed).** Much of the code was written by Claude (an AI) at the
  owner's direction. The US Copyright Office's report of 29 January 2025 (*Copyright and Artificial
  Intelligence, Part 2: Copyrightability*) says copyright needs human authorship: purely AI-generated
  material is not protected, prompts alone generally don't make one its author, and a human's creative
  selection, arrangement and changes can be (upheld in *Thaler v. Perlmutter*, D.C. Cir., March 2025). How
  far the owner's own authorship reaches in this repository is unsettled. It bears on how far the AGPL (or
  a commercial licence) can be enforced, not on anyone's right to use the code. So a commercial licence is
  offered *as is*, says the code was written with AI assistance under his direction, and promises no more
  than he holds; his direction and decisions are recorded in the roadmaps, handoffs and commits.
- **Third-party parts** keep their own licences (`THIRD-PARTY-NOTICES.md`: Rust's `core`, `alloc` and `compiler_builtins`, MIT OR Apache-2.0; the Noto fonts, OFL-1.1); a commercial licence covers the author's own code
  only, and never the Freally names or icons (`TRADEMARKS.md`, AGPL-3.0 § 7(e)). Every dependency's licence
  is one the AGPL-3.0 can include (GPL-3.0 code may be combined with it under § 13 of both). The no-third-party gate allows no crate from outside the workspace. The brand (the Freally name, logo, wordmark and the product and app icons) is not licensed; the UI kit, the hardware set's renders and Freally OS's own renders and wallpapers are AGPL-3.0 like the code since 2026-12-04 (`assets/LICENSE-BRAND.md`, the owner's choice that day).
- **Where it is said:** `LICENSE`, the manifests (`AGPL-3.0-only`), the README's top line and its *Licence*
  section, `CONTRIBUTING.md`, `TRADEMARKS.md`, `NOTICE`, `assets/LICENSE-BRAND.md`, the 485 source files' SPDX lines (the SPDX gate requires `AGPL-3.0-only`), Settings ▸ About and the welcome screen (with their e2e specs), and the site's footer and features page in all 18 languages, and the changelog.
