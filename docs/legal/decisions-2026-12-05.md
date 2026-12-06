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

**Ours:** Freally OS's roadmap (`docs/product-roadmap.md`, TASK-123, the Freally intro). The words came from the fleet's old intro standard of 2026-11-17; they entered the public repository on 2026-11-30 (`4909c32`) and left the tip on 2026-12-01 (`eaae49a`: "a dark trap beat"). On 2026-12-05 night every commit that still carried them was rewritten to "dark trap beat"; no file at either branch's tip changed. Backup and id map: `_rewrite-backups6-12-05really-os-producer-name\` on the owner's PC. The intro itself is now silent (the fleet rule of 2026-12-04): no beat at all.

**The owner's decision, his words, 2026-12-05:** *"scrub the history for that name"*.

---

## Held (not released, tasks in the roadmap)

- ~~**FreallyFS against EMC's US 8,200,632**~~ **Cleared 2026-12-05 night (TASK-LEGAL1A):** its independent claims 1, 10 and 14, read from the USPTO's own scanned patent, each need determining whether to use copy-on-write or a point-in-time copy (by whether the request deletes or overwrites the whole file, and whether its blocks were already copied); FreallyFS has one write method, a new block always, and makes no such choice. *Theirs:* *Systems and methods for adaptive copy on write*, US 8,200,632 B2, EMC Corporation, priority 2007-08-21, granted 2012-06-12, in force until 2027-08-21. *Ours:* Freally OS, FreallyFS v1, `services/ffs/src/btree.rs` `cow()` and `services/ffs/src/extent.rs` (copy-on-write always). Guard until 2027-08-21: no adaptive choice between copying old data aside and redirecting the write.
- **Argon2 (RFC 9106) and its IETF IPR statement.** Held because the IETF datatracker refuses automated reading; the statement's discloser, patents and terms are unknown. Argon2's designers released it to the public domain. **Why held:** a verdict needs the statement. Task: TASK-LEGAL1B.
