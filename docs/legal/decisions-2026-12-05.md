# Freally OS — legal decisions of 2026-12-05

Kept for good, committed and pushed (the owner's rule of 2026-12-05 night: *"ensure that the last new fix patent item is in my documents as task as the recorded decision and why we are holding it in case i ever get a subpoena or something"*; *"i need recorded reasons for my workarounds, what my code will do, does do and how it is different and not the same as any copyright, trademark, or patent"*). Each record gives **theirs** first, then **ours** on its own lines. Linked from `docs/legal-review.md`. Claude is not a lawyer: these record what was read, how Freally OS differs, and the owner's decision.

---

## 1. FreallyFS against Apple's "birth time" patent — decided: kept as it is

**Theirs**
- **Type:** United States patent (utility).
- **Title:** *Methods and apparatuses to optimize updates in a file system based on birth time.*
- **Number:** US 8,849,876 B2 (application 12/648,273; published as US 2011/0161381 A1 on 2011-06-30).
- **Owner:** Apple Inc.
- **Dates:** priority and filing 2009-12-28; granted 2014-09-30; **in force until 2031-07-07** (the adjusted expiry Google Patents shows).
- **Status on 2026-12-05:** active. Its continuation US 9,575,976 B2 (filed 2014-09-17) has expired (fee related).
- **The claim that came near:** claim 1 (and independent claims 6 and 7, the same steps as a storage medium and as an apparatus). Its steps: snapshots, with a "birth time" updated as each snapshot is created; each tree node with a creation timestamp and a count of the snapshots that reference it; on an update request, finding the node; **determining whether the node is a leaf**; for a leaf, comparing the current birth time with the node's timestamp to judge whether more than one snapshot references it; if not, updating the data **in place without first reading the reference counts**; otherwise reading the count and copying (copy-on-write).
- **Source read:** <https://patents.google.com/patent/US8849876B2/en> (its header, its claims at the end of the page), 2026-12-05.

**Ours**
- **App and brand:** Freally OS (Freally), its file system **FreallyFS v1** (`docs/ffs-format.md`).
- **What the code does, and will do:** copy-on-write, always. A block that any committed generation can reach is never overwritten: a change to it is written to a new block, the old one freed by that generation (or kept, if a snapshot or another tree shares it). The **only** in-place edit is of a node written earlier **in the same, still-uncommitted transaction**: it belongs to the running generation **and** it is in the transaction's in-memory set of nodes not yet written to disk.
- **What it uses:** a generation number that counts **commits** (not snapshots), stored in each node's header; an in-memory dirty set; reference counts (REF items) for blocks that snapshots or reflinks share. All of it Freally's own code; nothing taken from another file system.
- **The code behind it:** `services/ffs/src/btree.rs`, `cow()` (the condition `p.generation == self.generation && self.dirty.contains_key(&p.block)`) and `discard()`; the rule written in `docs/ffs-format.md` § 1 and § 5. Written on 2026-11-18 (`c392375`, TASK-094), long before this reading.
- **How it is different:** (1) FreallyFS has **no leaf step**: the same rule applies to every node, and the claim can't be met without it; (2) it never updates committed data in place, while the claim's in-place update is of data a snapshot could have reached, judged by snapshot age; (3) its generation counts commits, not snapshots, and its decision is membership of the in-memory set of unwritten nodes, not a comparison with a snapshot's birth time. The same-transaction rule is the one Btrfs has used since 2007, before Apple's filing. So no claim reads on it, word for word or by an equivalent.
- **The guard kept:** `docs/ffs-format.md` § 1: never an in-place update of committed data by snapshot age while this patent is in force (to 2031-07-07).
- **The owner's decision, his words, 2026-12-05:** *"Keep FreallyFS as it is"* (offered: keep it, recommended; or change it anyway, strict).

---

## 2. Patents licensed free to everyone — decided: allowed

**Theirs:** standards whose patents are in force but licensed **royalty-free, irrevocably, to every implementer**: AOMedia's AV1 (the AOMedia Patent License 1.0); VP8 and VP9 (Google's patent licence); Opus (its contributors' royalty-free licences); WebP and AVIF; the W3C's Royalty-Free Patent Policy for web standards; Microsoft's Open Specification Promise for ECMA-376 (`.docx`, `.xlsx`, `.pptx`); Adobe's public patent licence for PDF (ISO 32000); Wi-Fi's patents through the chip maker's licence.

**Ours:** Freally OS may use these, each written in `docs/legal-review.md` with its licence when the phase that uses it is built (Pictures, the browser, Office, Media, Together). **Anything needing a paid or negotiated licence stays out:** H.264, HEVC, AAC, HEIC, RAR and the like.

**The owner's decision, his words, 2026-12-05:** *"Allowed if free to all"* (asked through this session; he made it fleet-wide).

---

## 3. A real producer's name in the public history — decided: scrubbed

**Theirs:** a real person's professional (stage) name, a music producer's, used as a style label ("<name>-type trap beat") in the roadmap's intro task. No licence or permission; the owner's rule allows no real person's name or likeness in a product, a site or a public repository, not even *"in the style of"*.

**Ours:** Freally OS's roadmap (`docs/product-roadmap.md`, TASK-123, the Freally intro). The words came from the fleet's old intro standard of 2026-11-17; they entered the public repository on 2026-11-30 (`b6e4f85`) and left the tip on 2026-12-01 (`3ccc4de`: "a dark trap beat"). On 2026-12-05 night every commit that still carried them was rewritten to "dark trap beat"; no file at either branch's tip changed. Backup and id map: `_rewrite-backups6-12-05really-os-producer-name\` on the owner's PC. The intro itself is now silent (the fleet rule of 2026-12-04): no beat at all.

**The owner's decision, his words, 2026-12-05:** *"scrub the history for that name"*.

---

## 4. The plan's live patents and terms — decided 2026-12-05 night, the owner's choices

Found by the two background agents of the owner's process (one listing what Freally OS has built and will build, one reading the patents in force against it), brought to him together, each with workarounds, the recommended first. Status and expiry as Google Patents showed them on 2026-12-05 (its own estimates). For each: **theirs**, then **ours**, then **his words**. None of these features is built yet; "the code behind it" is the roadmap phase that will build it, where the choice is written under its Goal. **Before any download is ever posted, the whole check runs again** and any code a live claim then reads on is changed first.

**4.1 The arm64 translator (Phase 29C).** *Theirs:* US 12,271,718 B2, *Systems and methods for performing binary translation*, Apple Inc., priority 2020-06-22, granted 2025-04-08, in force to 2041-06-09; and its pending continuation US 2025/0265061 A1 (filed 2025-02-24). Every independent claim recites just-in-time translation with a translation cache. *Ours:* Freally OS's macOS layer, stage 3: ahead-of-time translation at install plus an interpreter, **no JIT anywhere**, so the element every claim shares is absent. *His words:* *"i will take your recommendation"*, keeping the right to drop the phase (*"i want to ensure that i can do 3 if you think it's the best choice"*): dropping stays allowed at its planning.

**4.2 The Windows and macOS layers (Phases 28–29B).** *Theirs:* US 9,891,939 B2, *Application compatibility with library operating systems*, Microsoft, priority 2011-03-03, in force to 2031-12-08: binding an app at run time to a library OS of application services in an isolation container that talks to the host OS. *Ours:* **his sidecar design**: the foreign APIs run in a sidecar process outside the app's sandbox; the app holds only stubs; chatty calls batched, drawing through shared memory. The claim's library OS inside the app's container is absent; the finished design is read against the claim again before anything is published before 2031-12-09. *His words:* *"can i have the app in a sidecar inside of the OS or alongside the actual OS somehow so that it calls a sidecar with the api as it would be separated"*, then *"Sidecar, read again before ship"*.

**4.3 The JavaScript engine (Phase 20).** *Theirs:* Apple's US 9,256,410 (failure-rate recompiling, to 2033-09-07), US 9,251,071 (concurrent inline caches, to 2034-04-08), US 9,003,384 (poisoned-pointer type checks, to 2033-02-04). *Ours:* an **interpreter first**, techniques published before about 2006; each optimisation searched before it is built. *His words:* *"Interpreter first"*.

**4.4 Together (Phase 10.5).** *Theirs:* US 9,667,676 B1, Dropbox, priority 2016-01-29, to 2036-01-29 (claim 8: a native app streamed to a webpage tied to a second user account, changes from it applied as commands); US 11,330,026 B1, Zoom, priority 2021-07-31, to 2041-07-31 (several participants' shares at once, placed on separate displays); US 9,265,079 B2, Microsoft, to 2034-07-03 (pairing by a scanned code through a remote system). *Ours:* guests are **seats for one session, never accounts**, their input **raw at the desktop**; **one share at a time**; **no relay**, the link carrying the offer and the data always direct. *His words:* *"No accounts, raw input"*, *"One share at a time"*.

**4.5 Codecs with third-party pools (Phases 10.5, 17, 26).** *Theirs:* AV1, VP9 and Opus are licensed royalty-free to all (AOMedia, Google, Opus's contributors), but pools claim patents on them too: Sisvel (AV1, VP9), Vectis (Opus: Dolby, Fraunhofer, NTT; licensing hardware devices, not stand-alone software), Nokia (HEIF, AVIF's container). *Ours:* kept, **each pool disclosed in the register**, its terms read again at each phase that uses it, and before any download. *His words:* *"Keep, with disclosure"*.

**4.6 Extensions (Phase 21).** *Theirs:* the Chrome Web Store's Terms of Service (updated 2025-01-27), § 3.3 (no access except through Google's own interface, no automated access) and § 1.2 (items for use with Google Chrome). *Ours:* WebExtensions installed **from their makers' own sources**, never fetched from the store. *His words:* *"From developers' own sources"*.

**4.7 Backups (Phase 38).** *Theirs:* US 11,989,095 B2, Apple, priority 2017, granted 2024-05-21 (backing up files in a clone relationship and recording it at the destination). *Ours:* **compressed archives of whole files, in the format the person picks** (ZIP/deflate, 7z/LZMA, `.tar.xz`, `.tar.gz`; `.tar.zst` after its own check; never RAR); nothing records shared blocks. *His words:* *"can we do them in compressed archives to save space and they can pick their format?"*, then *"Yes, those formats"*.

**4.8 Adopters agreements (UEFI Forum for UEFI and ACPI; Intel's xHCI; USB-IF).** *Theirs:* royalty-free licences under necessary claims, given only to those who sign, with reciprocal licences back. *Ours:* **signed none**: nothing found reads on Freally's UEFI or ACPI code; each re-checked at its phase (xHCI at Phase 9); a signed agreement would travel with any sale. *His words:* *"i am a solo developer and want agpl-3.0 with dual-licensing with my patent/copyright/trademarks/always free for me and end users always in place, what is your recommendation?"*, then *"Sign nothing"*.

**4.9 Bluetooth (Phase 39).** *Theirs:* the Bluetooth SIG's patent licence, only for members whose product is qualified (a paid declaration fee), and the "Bluetooth" mark. *Ours:* **no Bluetooth**, held, for later, if money allows (`docs/FreallyOSPaidOptions.md`). *His words:* *"Leave it out for now"*.

**4.10 .NET (Phase 36).** *Theirs:* Microsoft's Community Promise (ECMA-334/335, for full conformance to the required parts only); its .NET patent promise (Microsoft's own runtime code only). *Ours:* **full ECMA-335 conformance first**; newer APIs only after each is searched. *His words:* *"Full ECMA-335 first"*.

**4.11 exFAT (Phase 9).** *Theirs:* US 8,321,439, Microsoft, filename lookup by name hash, in force to 2027-03-09 (US 9,575,972, contiguous allocation, expired 2025-11-17). *Ours:* **exFAT first, his own workaround second** (FAT32 or FreallyFS sticks, large files split in parts); the exFAT task last in Phase 9, waiting if reached before 2027-03-10, or on his go; nothing released with it while the patent lives. *His words:* *"let's do that as a first option and my own workaround as the second, if i release a download sooner than 03-09-27 then i can worry about that then"*; then, told that making and using count too: *"i only have literally 3 months and 4 days until the patent expires, and i can wait until then to post any downloads, and just keep working on the project until then"*: **his go to build exFAT when Phase 9 reaches it; no download posted before 2027-03-10**, and the whole check runs again first (TASK-169A).

**4.12 His own-design workarounds, replacing holds.** *Theirs:* Apple's US 7,469,381 (rubber-band scrolling, to 2027-12-14) and US 7,844,915 (gestures on a touch-screen display, to 2028-08-12); Microsoft's US 10,545,953 (spreadsheet spill, to 2037-10-29) and US 8,972,930 (programs from examples, to 2032-09-24) and US 9,171,386 (sub-pixel coverage per colour channel, to 2034-06-17); NVIDIA's Optimus family (from a 2007 application, ending about late 2027). *Ours:* a **clean stop with a green edge line**; **trackpad gestures** (not a touch-screen display); results into **a range the person picks**; an explicit **Split / Join / Pattern** tool; **grayscale** GPU text in one channel; **a display switch** instead of a live GPU hand-off. *His words:* *"can you find any workarounds through free repos, other free ways (100% free for me and my end users), through coding myself, any other workarounds that could be 100% mine"*, then *"Take them all"*.

**4.13 The showcase films.** *Theirs:* H.264 (AVC): US 7,826,532, Fujitsu, in force to 2027-11-29 (and possibly US 9,356,620, to 2030); the Via LA pool. *Ours:* the films in **AV1 or VP9, in WebM**; the older H.264 clips stay, unused for anything new. *His words:* *"AV1/VP9 in WebM"*.

**4.14 Clean against built code, guards written** (no decision needed; recorded): Microsoft's US 9,424,092 (heterogeneous thread scheduling, to 2034-09-26) against TASK-070 (no periodic core parking); Apple's resumable-copy application US 2022/0365906 (allowed 2026-07-17) against TASK-105A (nothing stored on the destination); WalkMe's US 12,136,422 and 12,405,809 against the guided pass (steps written by hand, one id per control); Google's US 10,082,927 and VMware's US 10,623,500 against Together; NXP's US 12,730,895 against TASK-182B.

---

## 5. Copyright and trademarks — decided 2026-12-05 night

**5.1 The deflate decoder.** *Theirs:* `puff.c`, a small deflate decoder under the zlib licence (its notice must stay with any source copy). *Ours:* `lib/fimage/src/inflate.rs` (host tools only, never in an image) was a Rust translation of it without the notice: it is **rewritten from RFC 1951 alone**, with its own structure, and tested against the same files. *His words:* *"Rewrite it from RFC 1951"*. **Done (2026-12-05 night):** *Freally OS, by Freally*: `lib/fimage/src/inflate.rs` written again from RFC 1951 and RFC 1950 alone, without the earlier file's body open. **How it is different and not the same:** puff decodes a symbol by walking its canonical code a bit at a time, by counts per length and a sorted symbol list, and keeps the length and distance bases as copied tables; ours turns each code into one flat table indexed by the stream's next bits (its longest code's worth), so a symbol is one look-up, and works the bases out from the rule RFC 1951 § 3.2.5 states. Proven: fimage's tests (every block type, the zlib checks, round trips with Freally's own encoder) and three new ones (the bases are the RFC's, a stored block and the reserved type, an over-full code refused); and identical output to the decoder it replaces on all 142 PNGs in the repository (169 MB inflated) and on 994 cut and damaged copies of them (both refuse, or both give the same bytes). `phase-8` and `main` carry the same file.

**5.2 People's names in the research doc.** *Theirs:* a real person's name and three people's GitHub handles beside the projects they made (`docs/research/ai-os-field.md`; the recovered vision too). *Ours:* the people taken out, the projects and their public sources kept; the named copy only in the private `freally-private-docs`; and **the names scrubbed from the history**, as the producer's was. *His words:* *"Out of the files and history"*.

**5.3 The copy dialog's wording.** *Theirs:* Windows File Explorer's dialog text (Microsoft's): its phrases had been used word for word. *Ours:* Freally Files' copy dialog in **Freally's own words** ("A file called X is already there", "Put this one in its place", "Leave the one there", "Choose file by file", "Same for the rest"); the behaviour stays; specs, PRD and register follow. *His words:* *"Freally's own words"*. **Done (2026-12-05 night, `phase-8` 5aa7617 and `main`):** also "Tick the ones to keep:", "Show the speed" / "Hide the speed" and "Working out the time…" in place of Explorer's "More details" and "Calculating…"; no phrase of Explorer's is left in the code, the specs, the coverage list, the PRD or the roadmap's plan (the dated Done notes keep what was built then); Files' 16 host tests green, `@files.copy.conflict` and `@files.copy.pause` run in the OS with the next CDP leg.

**5.4 The smaller fixes.** Unicode's data credited; the licence texts carried on the system image (`/system/licenses`); "every line of its own code" instead of "every line is ours"; curve25519-donna's radix-2^51 layout credited (BSD-3-Clause) or noted as dictated by the math; "-style" names and Windows-captured test goldens out of the plan (CLDR instead); the clean-room rule widened to macOS and every layer; the PRD's lawyer lines replaced; the denylist gate scanning the apps' text and knowing "Bluetooth"; the scorecard's comparisons factual and dated; Freally's own terminal colours; the other notes of the copyright check. *His words:* *"Take them all"*.


## 6. Free workarounds for what couldn't be done — decided 2026-12-05 night

Asked by the owner (*"can you check if there are any workarounds for the one's that i said i couldn't do tonight or phases that we had to stop for some reason"*), each found free and his own, taken together (*"Take them all"*):
- **Bluetooth** (the SIG's licence needs a paid qualification): wireless devices with their own USB receiver, as USB HID and USB Audio devices (Phase 39).
- **H.264, HEVC, AAC** (paid pools): Freally ships and practises none; an open codec plug-in slot for packages others license (Phase 26).
- **Google Safe Browsing** (a key, a sign-up, non-commercial terms): openly licensed blocklists and the person's own (Phase 21).
- **Gmail and Outlook.com app registrations:** IMAP and SMTP with app passwords where allowed (Phase 27).
- **Microsoft's Secure Boot CA** (a paid certificate): Freally's own key enrolled by the person (Phase 32).
- **HDMI 2.1, HDCP, VESA's specs** (paid or members-only): the firmware's mode and Intel's public manuals (Phase 22).
- **The tester sign-up** (needed a server): an email or a GitHub issue form (TASK-119). **Tester images** (no installer anywhere): testers build their own (TASK-114).
- **The update packages' host** (on hold): peer to peer, checked by the index's hash, when he decides downloads exist (TASK-182A).
- **Patents of his own, trademark registrations** (paid): defensive publication; ™ with `TRADEMARKS.md` and the free search.
Each paid route stays listed in `docs/FreallyOSPaidOptions.md`.

## 7. Signing in to Gmail and Outlook.com — decided 2026-12-05 night

**Theirs:** Google's and Microsoft's developer terms for app registrations (each says it may change at any time); Google's verification of mail access for public apps (a yearly paid security assessment); Microsoft's end of app passwords for Outlook.com mail (2024-09-16: its modern sign-in required for every mail app).
**Ours:** Freally OS signs no registration. Websites (Gmail, Outlook.com) are signed in to in Freally's own browser with no registration at all; other apps' "Sign in with Google or Microsoft" uses their own registrations through the system browser. Freally Mail: Gmail by an app password, bring-your-own app ID, or the browser; Outlook.com by bring-your-own app ID or the browser; said up front, before anyone tries. Proven methods (IMAP app passwords; own-ID sign-in long used by open-source mail tools); tested end to end against the real providers before they're offered.
**His words:** *"we need to be upfront if we cannot sign in using gmail or outlook or both"*; *"i want to ensure of the terms and ensure that it is 100% free and that Microsoft cannot change/update or their terms that i sign to"*; *"nothing signed if i don't absolutely have to"*; *"the workarounds have to be completely 100% free to me and my end users and have to be proven workarounds, every new feature/workaround for patents/copyrights has to be battle tested fully"*.
---

## 8. Bluetooth, both workarounds — decided 2026-12-05 night

**Theirs.** The Bluetooth Core Specification and its profiles (A2DP, AVRCP, HID), the Bluetooth SIG's; the patents essential to them, many companies', licensed only to SIG members whose product is qualified (a declaration fee); "Bluetooth", the SIG's registered mark. The SIG publishes no list of the essential patents. Dates: Bluetooth 1.0 1999, 1.2 2003, 2.0 + EDR 2004, 2.1 + EDR (Simple Pairing) 2007; a US patent lasts 20 years from filing, so those versions' patents end through about 2019–2028, each to be read (estimated, not yet read one by one).

**Ours, now:** *Freally OS, by Freally.* No Bluetooth code at all. Wireless sound through a USB Bluetooth audio transmitter, which the OS sees as a USB Audio Class sound card (sold as driver-free: Avantree DG80, Creative BT-W5), and wireless keyboards and mice through their own USB receiver or a HID-proxy dongle, seen as USB HID. What the code does: Freally's own USB Audio and USB HID drivers (`drivers/usb-audio`, `drivers/usb-hid`), the Mixer, Settings ▸ Sound. **How it is different:** Freally OS practises no part of the Bluetooth specification; the radio, the pairing and the codecs run in the device, whose maker holds the SIG licence. **How close to theirs:** sound as good or better than a Freally stack would give (the transmitter's codecs, aptX Adaptive on the BT-W5); input lag as low or lower. Proven by TASK-547A on real devices. The person buys the dongle once (about $30–60) if they want Bluetooth headphones; nothing for him.

**Ours, about 2028 (held, TASK-BT1):** a host stack of Freally's own for Bluetooth 1.x–2.1's features only (classic audio in SBC, keyboards and mice, Simple Pairing), built only after each layer's patents are read as ended; never the mark as Freally's ("wireless keyboards, mice and headphones"). **How close to theirs:** SBC, not aptX or LC3; no Low Energy devices; measured against the transmitter and Windows' own stack before it is offered.

**His words:** *"is there anyway to workaround the "Bluetooth" patent, like through my own coding or another workaround that has never been thought of before to do the same task, like by thinking outside of the box"*; asked, *"Add both (Recommended)"*; and for every workaround, *"what i want is to find workarounds the keep the same efficiency/quality as current modern/patent/copyright claims with my workarounds"*, *"or close to"*.

## Held (not released, tasks in the roadmap)

- ~~**FreallyFS against EMC's US 8,200,632**~~ **Cleared 2026-12-05 night (TASK-LEGAL1A):** its independent claims 1, 10 and 14, read from the USPTO's own scanned patent, each need determining whether to use copy-on-write or a point-in-time copy (by whether the request deletes or overwrites the whole file, and whether its blocks were already copied); FreallyFS has one write method, a new block always, and makes no such choice. *Theirs:* *Systems and methods for adaptive copy on write*, US 8,200,632 B2, EMC Corporation, priority 2007-08-21, granted 2012-06-12, in force until 2027-08-21. *Ours:* Freally OS, FreallyFS v1, `services/ffs/src/btree.rs` `cow()` and `services/ffs/src/extent.rs` (copy-on-write always). Guard until 2027-08-21: no adaptive choice between copying old data aside and redirecting the write.
- **Argon2 (RFC 9106) and its IETF IPR statement.** Held because the IETF datatracker refuses automated reading; the statement's discloser, patents and terms are unknown. Argon2's designers released it to the public domain. **Why held:** a verdict needs the statement. Task: TASK-LEGAL1B.
