# FreallyFS v1 — the on-disk format (private)

TASK-093, written before any FreallyFS code (PRD § 3, FR-044, FR-046). This
document is the format: the code follows it, and a change to the format
changes this first. All integers are little-endian. Offsets are in bytes.

## 1. Principles

- **Copy-on-write, always.** A block the last committed generation can reach
  is never written in place. A change writes new blocks, then a new
  superblock names them.
- **Every pointer checks what it points to.** A block pointer carries the
  pointee's generation and a checksum (CRC32C for plain trees, the Poly1305
  tag for encrypted ones), so a lost, torn, stale or misdirected write is
  caught at read time, never trusted.
- **Two superblocks, alternating.** A crash at any point leaves at least one
  whole, consistent generation; mount takes the newest valid one.
- ⛔ **Never an in-place update of committed data by snapshot age** (TASK-LEGAL1, 2026-12-05): a block a committed generation can reach is never overwritten, whatever its age against the newest snapshot. Apple's US 8,849,876 (in force to 2031-07-07) claims updating a leaf node in place when its timestamp shows no snapshot shares it; FreallyFS's only in-place edit is of a block written in the running, uncommitted transaction (`docs/legal-review.md`).
- **A freed block waits two generations** before it can be written again, so
  the generation before the newest is still whole while the newest commits.
- **Encrypted subvolumes encrypt everything inside them:** nodes (so file
  names, sizes and the tree's shape) and data. The superblock, the root tree,
  the free-space tree and the reference tree are plain: they say which
  blocks are in use, nothing about what's in them.

## 2. The volume

- The `FREALLY_DATA` GPT partition (PRD § 3), in **4,096-byte blocks**
  numbered from 0 at the partition's start. Block numbers are u64 (v1 is
  limited to 2^32 blocks: 16 TiB).
- Blocks 0 and 1: the two superblock slots. Blocks 2–15: reserved (zero).
  Everything else is allocated from the free-space tree.

## 3. Checksums and pointers

- **CRC32C** (Castagnoli, polynomial 0x1EDC6F41 reflected as 0x82F63B78,
  initial and final XOR 0xFFFFFFFF).
- **`BlockPtr`** (32 bytes):

  | Offset | Size | Field |
  |---|---|---|
  | 0 | 8 | `block`: where the pointee is |
  | 8 | 8 | `generation`: the generation that wrote it |
  | 16 | 16 | `check`: plain: CRC32C of the 4,096 bytes in bytes 0–3, the rest zero; encrypted: the Poly1305 tag |

  A read compares all three: the block's own header must name the same block
  number and generation (plain nodes; for encrypted nodes, the nonce does),
  and the checksum must match. Any difference is `Integrity`.

## 4. The superblock (one 4,096-byte block, slots 0 and 1)

| Offset | Size | Field |
|---|---|---|
| 0 | 8 | magic `FRLYFS01` |
| 8 | 2 | `version` = 1 |
| 10 | 2 | `flags`: bit 0 *clean* (set by an unmount's last commit, cleared by the first commit after mount) |
| 12 | 4 | reserved, 0 |
| 16 | 8 | `generation` (≥ 1) |
| 24 | 8 | `block_count` |
| 32 | 16 | `uuid` (random at format) |
| 48 | 32 | `root_tree`: `BlockPtr` of the root tree (§ 7) |
| 80 | 32 | `free_tree`: `BlockPtr` of the free-space tree (§ 8) |
| 112 | 32 | `ref_tree`: `BlockPtr` of the reference tree (§ 9) |
| 144 | 8 | `used_blocks` |
| 152 | 8 | `next_subvol`: the next subvolume id to give |
| 160 | 3,932 | reserved, 0 |
| 4,092 | 4 | CRC32C of bytes 0–4,091 |

Generation `g` is written to slot `g % 2`.

**Mount:** read both slots; a slot is *valid* if its magic, version and CRC
are right and `block_count` fits the partition. Take the valid slot with the
higher generation. No valid slot: not a FreallyFS volume (`NotFound`; the
welcome screen formats an empty partition, nothing else does).

## 5. Nodes (one 4,096-byte block)

Every tree is a B+tree of nodes. Leaves hold items; internal nodes hold keys
and pointers.

**Header** (64 bytes):

| Offset | Size | Field |
|---|---|---|
| 0 | 4 | magic `FFSN` |
| 4 | 1 | `level`: 0 a leaf, otherwise its height above the leaves |
| 5 | 1 | `flags`: 0 |
| 6 | 2 | `count`: items (leaf) or children (internal) |
| 8 | 8 | `tree`: the id of the tree that wrote it (§ 6); a subvolume's node may be shared by its snapshots, so a subvolume tree reads any subvolume's id here, a plain tree only its own |
| 16 | 8 | `generation`: the generation that wrote it |
| 24 | 8 | `block`: this node's own block number |
| 32 | 32 | reserved, 0 |

**Keys** (17 bytes, compared field by field in this order):

| Offset | Size | Field |
|---|---|---|
| 0 | 8 | `object` |
| 8 | 1 | `kind` (§ 10) |
| 9 | 8 | `offset` |

**Internal node:** after the header, `count` entries of `(key 17, BlockPtr 32)`
= 49 bytes, sorted by key; entry *i*'s key is the smallest key below child
*i*. At most 82 children ((4,096 − 64) / 49).

**Leaf:** after the header, `count` item headers of `(key 17, value_offset u16,
value_len u16)` = 21 bytes, sorted by key; the values are packed from the end
of the block downwards. A value is at most 3,000 bytes. Free space is the
gap between the last item header and the lowest value.

**Balance:** a node splits when an insert doesn't fit, in half by bytes; a
node under a quarter full after a delete merges with or borrows from a
neighbour. The root may be anywhere from one item to full. The maximum height
is 8.

**Copy-on-write:** a node the committed generation can reach is copied to a
new block before it changes (and the parent's pointer with it, up to the
root). A node already written in the running transaction (its generation is
the running one) changes in place in memory; nothing reaches the disk until
the commit.

## 6. Trees

| Id | Tree | Keys | Encrypted |
|---|---|---|---|
| 1 | the root tree (§ 7) | subvolume ids | no |
| 2 | the free-space tree (§ 8) | free extents | no |
| 3 | the reference tree (§ 9) | shared blocks | no |
| ≥ 256 | a subvolume's tree (§ 11) | its inodes, entries, extents | if the subvolume is |

## 7. The root tree: subvolumes

One item per subvolume, key `(id, SUBVOL, 0)`, value `SubvolRecord` (200 bytes):

| Offset | Size | Field |
|---|---|---|
| 0 | 32 | `root`: `BlockPtr` of its tree |
| 32 | 1 | `kind`: 0 plain, 1 encrypted |
| 33 | 1 | `flags`: bit 0 read-only (a snapshot) |
| 34 | 6 | reserved, 0 |
| 40 | 8 | `next_inode` |
| 48 | 8 | `snapshot_of`: the first subvolume of its line (a snapshot's source, or its source's own `snapshot_of`; 0: none). It names the line's nonces (§ 12) |
| 56 | 8 | `created_unix` |
| 64 | 16 | `owner`: the account id (zero: the system) |
| 80 | 48 | `key_check`: encrypted subvolumes: 32 zero bytes sealed under the subvolume's key (nonce § 12 with block 0, generation 0) and its tag; zero for plain |
| 128 | 1 | `name_len` |
| 129 | 64 | `name` (UTF-8) |
| 193 | 7 | reserved, 0 |

Subvolume 256 is **system**, plain: the account records
(`/system/accounts/<id>.rec`, PRD § 3) and nothing else. Each account's home
is an encrypted subvolume; its snapshots are read-only subvolumes of the
same key. A subvolume's root directory is inode 256.

## 8. The free-space tree

One item per free extent, key `(start_block, FREE, 0)`, value (16 bytes):
`len` u64 (blocks), `freed_generation` u64 (the generation whose commit freed
it; 0 at format). Extents never overlap; adjacent extents with the same
`freed_generation` are merged.

**Allocation rule:** in the transaction that will commit generation `g`, a
block may be allocated only from an extent whose `freed_generation + 2 ≤ g`.
So nothing generation `g − 1` can reach is overwritten while generation `g`
commits, and the older superblock stays a whole volume until the newer one
is durable. Within a transaction, blocks are taken lowest first from the
first extent that fits (a 256-block run for data where it can).

**Its own nodes:** the free-space tree is updated at commit, after every
other tree. Changing it may allocate blocks for its own copied nodes; those
allocations are applied too, again, until a pass changes nothing (each pass
copies fewer nodes, because a node copied in this transaction changes in
place).

## 9. The reference tree: shared blocks

A block is shared when more than one tree (or file) points to it: after a
snapshot, or a reflink copy. Key `(block, REF, 0)`, value `count` u32. A
block with no item has one reference. An item never holds 1 (it's deleted
instead) and never 0.

- **Copying a shared node** (Rodeh's scheme): the new copy's children each
  gain a reference (an item is added or incremented), and the old node loses
  one. A shared leaf's extents gain a reference each the same way.
- **Freeing:** a block loses a reference; at one reference it's freed (into
  the free-space tree, `freed_generation` = this generation). Freeing a node
  frees its children the same way.
- **Data blocks** are counted one by one (changed 2026-11-18, before the
  code: extents are rebuilt and re-split as files change, so a count per
  extent by its first block would lose track): a leaf's copy gives every
  data block its extents name a reference; an overwrite of a shared block
  copies that block and keeps the rest shared.
- **Only subvolume trees share.** The root, free-space and reference
  trees are never snapshotted; their nodes always hold one reference.
- **A shared root that steps down, or shared siblings that would merge,
  stay as they are** (the tree stays valid, one level taller at most).

## 10. Item kinds

| Kind | Value | Key `(object, kind, offset)` | Value |
|---|---|---|---|
| `INODE` | 1 | `(inode, 1, 0)` | `Inode` (§ 11) |
| `DIR` | 2 | `(parent inode, 2, name hash)` | one or more `DirEntry` |
| `EXTENT` | 3 | `(inode, 3, file offset)` | `Extent` |
| `SUBVOL` | 16 | `(id, 16, 0)` | `SubvolRecord` |
| `FREE` | 17 | `(start, 17, 0)` | `len`, `freed_generation` |
| `REF` | 18 | `(block, 18, 0)` | `count` |

## 11. A subvolume's tree

**`Inode`** (64 bytes):

| Offset | Size | Field |
|---|---|---|
| 0 | 1 | `kind`: 1 file, 2 directory |
| 1 | 1 | `flags`: bit 0 read-only |
| 2 | 2 | reserved |
| 4 | 4 | `nlink` |
| 8 | 8 | `size` (files: bytes; directories: entries) |
| 16 | 8 | `parent` (directories: the directory above; the root: itself) |
| 24 | 8 | `created_ns` (Unix time) |
| 32 | 8 | `modified_ns` |
| 40 | 8 | `changed_ns` |
| 48 | 16 | reserved |

**`DirEntry`** (variable; a `DIR` item's value is one or more, for names
whose hashes collide): `child` u64, `kind` u8, `name_len` u16, `name`
(UTF-8, 1–255 bytes, no `/` or NUL). The **name hash** is FNV-1a 64 of the
name's bytes; a lookup reads the item and compares each name.

**`Extent`** (variable): `block` u64 (the first), `count` u32 (1–64 blocks),
`len` u32 (the bytes of the last block in use: 1–4,096), then one 24-byte
entry per block: its check (16: plain, CRC32C in the first 4 bytes;
encrypted, the Poly1305 tag) and the generation that wrote it (8: an
encrypted block's nonce needs it, § 12; changed 2026-11-18, before the
code). A file's extents don't overlap; a hole reads as zeros.

## 12. Encryption (encrypted subvolumes)

- **The key** is the account's master key (32 bytes), unwrapped by
  `accounts` at login (PRD § 3) and handed to `ffs` for that subvolume only;
  zeroed at logout.
- **Every node and data block** of the subvolume is sealed with
  XChaCha20-Poly1305: the 4,096 bytes encrypted in place (the same size), the
  16-byte tag in the pointer that names it (`BlockPtr.check` for nodes, the
  extent's per-block check for data). No associated data.
- **The nonce** (24 bytes): `block` u64 ‖ `generation` u64 ‖ `line` u64, where
  `line` is the subvolume's `snapshot_of`, or its own id when that's 0 (a
  snapshot reads the nodes its source sealed, so they share the line).
  Copy-on-write writes a block once per generation, so a nonce is never
  reused under one key; the code enforces it (a block is written once per
  transaction, at commit).
- **Reading** opens with the pointer's tag; any change to the block, the
  pointer or the nonce's inputs is `Integrity`.
- **`key_check`** (§ 7) tells a wrong key from a damaged tree.

## 13. Transactions and the commit (the write order)

A transaction gathers every change; `fsync`, unmount, a timer (5 s after the
first change) or 4,096 dirty blocks commits it as generation `g = old + 1`:

1. **Data first:** every dirty data block, to its new block (sealed if
   encrypted).
2. **Every subvolume tree's** dirty nodes, leaves up, each sealed or
   checksummed into its parent's pointer; each subvolume's new root goes into
   its `SubvolRecord`.
3. **The root tree's** dirty nodes, then the **reference tree's**.
4. **The free-space tree**, applying this transaction's allocations and frees
   until a pass changes nothing (§ 8); then its nodes.
5. **Flush** (NVMe Flush; `fsync` on the host's file-backed disk).
6. **The superblock** for `g`, into slot `g % 2`.
7. **Flush.**

A crash before step 7 completes leaves slot `(g − 1) % 2` holding `g − 1`,
whole: nothing it reaches was written (§ 8's rule). A torn superblock fails
its CRC and is ignored. After step 7, `g` is the volume.

## 14. Mount, unclean mounts and `ffsck`

- **Mount** reads the newest valid superblock (§ 4). If its *clean* flag is
  off, the last session didn't unmount: `ffsck` runs before the volume is
  used (the crash test requires it to find nothing).
- **`ffsck`** (a host tool, and in `ffs` at an unclean mount) checks:
  1. both superblocks (the older may be invalid; the newer must not be);
  2. every pointer of the plain trees: block in range, header matches,
     checksum right, child generation ≤ parent generation;
  3. keys sorted within and across nodes; node fill and height in bounds;
  4. the free-space tree: extents in range, never overlapping, never
     covering a reachable block, and every unreachable block covered;
  5. the reference tree: each count equals the references found by walking
     every tree;
  6. encrypted subvolumes: their nodes' tags with the key when it's given;
     without it, everything in 2–5 that doesn't need to read inside;
  7. directories: each entry's child exists; each inode's `nlink` equals its
     entries; each directory's `parent` names a directory that lists it.
  It reports each finding by its block and key, and repairs nothing in v1.

## 15. Format (a new volume)

`ffs` formats only an empty `FREALLY_DATA` partition (the welcome screen):
blocks 0–15 zeroed; generation 1 written as a single commit holding the root
tree (system subvolume 256), its tree (inode 256, the root directory, and
`/system/accounts`), the reference tree (empty: one leaf with no items), and
the free-space tree (everything from block 16 on, minus the blocks those
trees use), then superblock slot 1, flushed. Slot 0 stays zeroed until
generation 2.

## 16. Limits (v1)

| | |
|---|---|
| Block size | 4,096 bytes |
| Volume | 2^32 blocks (16 TiB) |
| File | 2^44 bytes |
| Name | 255 bytes of UTF-8 |
| Tree height | 8 |
| Extent | 64 blocks (256 KiB) |
| Item value | 3,000 bytes |
| Subvolumes | 2^32 |
