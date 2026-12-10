---
id: TA-2026-12-10-torrent-design
status: draft
date: 2026-12-10
author-role: ta
sources: docs/01-business-analysis/spec/torrent-download.md (sections 4, 7, 10); docs/06-governance/decisions/CD-012.md; docs/06-governance/decisions/CD-013.md (open); docs/01-business-analysis/reports/domain-expert/2026-12-10-torrent-handover.md; docs/02-architecture/ARCHITECTURE.md; docs/02-architecture/adr/ADR-003-torrent-engine.md; crates/library/src/unpack.rs; crates/library/Cargo.toml; crates/core/tests/architecture.rs; librqbit 9.1.0 and librqbit-core 9.1.0 source; zip 9.9.0 and sevenz-rust2 0.25.0 source; unrar_sys 0.5.8 licence file
links: docs/02-architecture/adr/ADR-003-torrent-engine.md, docs/01-business-analysis/spec/torrent-download.md, docs/04-wbs/backlog.md (TOR-39)
---
Role: ta

# TOR-39 torrent download: technical answers, slice outlines, ADR-003

Revision 2026-12-10 (large games): the user raised PC games of 30 to 50 GiB and more and confirmed the direction. Q-T2 and Q-T3 are amended in place and section 2a is new; the amended rows say so.

Evidence labels: **read** (I read the source or file in this session), **doc** (a web page or registry metadata I fetched), **opinion**. Nothing was compiled or run; no downloaded program was executed. The librqbit sources were unpacked into a scratch folder and only read.

## 0. The answer the BA and PM asked to see first

**Q-T1: yes, the engine can avoid uploading piece data while it downloads. CD-012 Q1 does not need the user for this reason.** librqbit 9.1.0 has a Cargo feature `disable-upload` and a session option `disable_upload` (read). With it on: no bitfield and no `have` messages are sent, a peer's `Request` for a piece makes the connection fail instead of being answered, and a finished torrent ignores new peers (read, `torrent_state/live/mod.rs` `on_download_request`, `should_send_bitfield`, `should_transmit_have`, `task_peer_adder`). Three things the BA and the Designer must carry into the wording:
1. It is a read of the code, not a run. The two-peer local swarm test of REQ-TOR-31 is what proves it, and it comes first in the engine slice (S1b).
2. The flag is fixed when the engine session is created. Turning the sharing switch on or off pauses everything, drops the session and creates a new one (seconds; our list is the master, nothing is lost). REQ-TOR-32 "stops within 5 seconds" is achievable by that restart.
3. The torrent's own description (the `info` dictionary, "metadata") is still given to peers that ask for it, for non-private torrents (read, `send_metadata_piece` is not gated). That is not file data, but "vuretro sends nothing" would be false. REQ-TOR-31's own wording already says "protocol messages are allowed; piece data is not"; the first-use notice and the note beside the sharing switch should say "file data" and say that the person's address is always visible to the swarm.

Everything else the user must know: ADR-003 is **Proposed** and the user accepts it. The recommended engine is librqbit (Apache-2.0).

## 1. ADR

`docs/02-architecture/adr/ADR-003-torrent-engine.md` (status Proposed) and its row in `docs/02-architecture/adr/README.md`. Summary:

| Option | Verdict |
|---|---|
| A librqbit 9.1.0, `disable-upload`, `rust-tls`, no default features | **Recommended.** Pure Rust, Apache-2.0 (read), released 2026-10-29, repo active 2026-11-03 (doc), can refuse upload itself, lazy session, `list_only` metadata, fake behind a port. Cost: large dependency tree (tokio, reqwest, DHT, uTP) never measured, one main maintainer, major version 9 (so pin `=9.1.0`). |
| B libtorrent-rasterbar by bindings | Not recommended: the Rust bindings on crates.io were last updated 2022 (doc); we would write a cxx bridge and a C++/Boost build on 3 platforms. |
| C external torrent program | Not recommended: ships or requires third-party software; breaks "no setup". |
| D own client | Not recommended. |
| E other Rust crates (`fx-torrent`, `irontide`) | Not read; much smaller use (doc). |

Archive readers: keep `zip` 9 (MIT) and `sevenz-rust2` 0.25 (Apache-2.0), already in `crates/library`. Both give per-entry data we can check (zip: `is_symlink`, `unix_mode`, `encrypted`, `size`, `compressed_size`, `enclosed_name`; 7z: `decompress_file_with_extract_fn` hands us each entry and a reader to copy ourselves; read). `sevenz-rust2` has no symlink code (read), so it would write a symlink entry as a regular file; our loop reads the entry's attributes and refuses.

`unrar` (Q-T8): the wrapper crates are `MIT OR Apache-2.0`, but `unrar_sys` vendors the C++ UnRAR source whose own licence file (read) says: free to use "to handle RAR archives without limitations free of charge", not to build a RAR-compatible archiver or re-create the RAR compression algorithm, unmodified distribution inside other software is allowed, modified source distribution must keep the licence paragraph, no warranty. My reading (opinion, not legal advice): decompression-only use in an MIT application is allowed, so CD-012 Q2 option C is licence-possible. What the licence asks of us is to ship its text; the repo has no notice for it today (grep of `*.md`, `*.txt`, `*.json`, read). The reason I still recommend keeping rar handed over as is (CD-012 Q2 B) is technical: it is memory-unsafe C++ on untrusted data, and its extraction call writes the file itself so we cannot count the bytes in flight. Suggested separate backlog item (the PM files it): "ship the UnRAR licence text in the third-party notices" (this is the BA's Q-02 option C). Q2 stays B, no change for the user.

## 2. Answers Q-T1 to Q-T11

**Q-T1** Yes to both, see section 0. (a) Idle: the app creates no engine session until the first item is added; the engine opens its sockets inside session creation (UDP tracker client, DHT, LSD, optional listener; read), so "idle" means "no session", and REQ-TOR-03's test is a fake-port spy (zero calls) plus an `lsof` check by the Tester. (b) No piece data with sharing off: yes, as above, not run.

**Q-T2 Numeric bounds** (all injected as one `Limits` struct, so tests lower them; none is measured on a real machine, all are my proposals):

| Bound | Value | Why / how measured |
|---|---|---|
| `.torrent` file size | **32 MiB** (amended 2026-12-10; was 10, BA suggested 5) | one number with the engine's own metadata cap (read). 10 MiB cut off a torrent of about 90,000 files (about 110 bytes per file entry, opinion) and, through the piece-hash list (20 bytes per piece), a 100 GiB torrent with pieces under 256 KiB. See 2a.5 |
| Metadata size (magnet) | **32 MiB**, the same figure; the engine refuses over 32 MiB and allocates the buffer at once (read) | fixture with a fake engine streaming metadata; memory bound = the engine cap |
| Piece length (new) | at least 16 KiB, at most 32 MiB; anything else is refused | bounds the memory of one in-flight piece; the figures are my opinion (see 2a.5) |
| Files per torrent / per archive | **250,000** (amended; was 100,000) | big modern games can have 100,000+ loose files (opinion); see 2a.5 for the file-handle limit |
| Path part / whole path | part 255 bytes; whole relative path 1,024 bytes; on Windows also the full path (data folder + item + path) must stay under what the OS accepts: refuse over 240 characters unless the long-path test on a real Windows machine passes | Windows not tried |
| Declared total | sum with checked add; refuse overflow, 0, or above 2^53 bytes (sizes cross to the UI as JS numbers). **No fixed upper cap.** The "does it fit" test is the whole-footprint check of 2a.3, not "declared vs free" | fixtures of REQ-TOR-11 |
| Magnet info time limit | 5 minutes | the app's own timer; the engine keeps trying forever (opinion), so the app deletes the item from the session at the limit |
| Reserve | **1 GiB fixed** (simple, predictable, one number in the message) | opinion |
| Archive total written | **no fixed cap (amended; the 50 GiB cap is removed).** Limit = free space at start minus the 1 GiB reserve, and the free space is re-read every 64 MiB written and before each entry, so other writers (a second download) are counted. Two more rules, both from counted bytes: before the first byte, the sum of the sizes the headers declare must be at most free minus reserve; while writing, the bytes written for one entry must not pass the size that entry declared (a header that lies is a bomb) | counted by our writer from the bytes it wrote, never the header |
| Archive ratio | 200 = bytes written / size of the archive file, evaluated only after 64 MiB have been written. So the effective cap is the larger of 64 MiB and 200 x archive size. Verdict on 200 in 2a.1 | |
| Archive depth / entries | 32 / **250,000** (amended) | |
| Archive time | **no total time limit (amended; the 30 minutes are removed).** A 60 s "no progress" watchdog (no byte written and no entry finished in 60 s) and a cancel token checked every buffer and between entries. 2a.2 | |
| Stop precision | extraction stops within one buffer of a limit it checks per buffer (ratio, declared size) and within 64 MiB plus one buffer of the free-space limit | test: bytes in the temp folder at stop <= limit + 64 MiB (REQ-TOR-39's own bound) |

**Q-T3 Free space.** Use the `fs4` crate's `available_space(path)` (MIT OR Apache-2.0, version 1.1.1, doc) on the nearest existing ancestor of the target folder. It uses the OS call for the volume (statvfs on macOS and Linux, `GetDiskFreeSpaceEx` on Windows; opinion from general knowledge, not read) and honours user quotas where the OS does. Alternative: `sysinfo` `Disks`, already a dependency but with the disk feature off (read in `crates/library/Cargo.toml`); I prefer `fs4`, which answers one path without listing all disks. It goes behind a `Disk` port (`free_bytes(path) -> Result<u64>`) so tests use a fake (full, error, shrinking). Network and removable drives: the OS may report a wrong or an unavailable number; any error is "not enough" (REQ-TOR-25); the message says "estimate" for a network path (detection by volume type is not simple on all three OSes, so say "estimate" whenever the target is not the data folder's own disk). Unpacked-size estimate (corrected 2026-12-10: before the download finishes the archive does not exist on disk, so its headers cannot be read): before the download, a factor times the archive size from the torrent's file list (2a.3); after the download, the exact sum the headers declare (zip central directory, 7z header; untrusted, so a bound for the "does it fit" check, never trusted for the limit of 2a.1). Always shown as "estimate" until exact. The disk can fill anyway during the download (the engine may not reserve the space; not verified), which is REQ-TOR-23: the adapter maps a write error `StorageFull` to our `DiskFull` state.

**Q-T4 Contacts with a hash-only magnet** (read in `SessionOptions` and the README, DHT/uTP/LSD/UPnP crates not read): DHT (UDP), trackers from the supplied link or file, peer exchange with already-connected peers, local service discovery (multicast, can be disabled), an inbound listener (optional, default none), UPnP port mapping (default off). Chosen configuration: DHT on (without it a hash-only magnet finds no peers), DHT state file inside our data folder or off (its default folder is OS-specific), LSD off (also avoids the macOS "local network" permission prompt; doc/opinion), no extra trackers, UPnP off, listener off while sharing is off and TCP on while sharing is on. First-use notice must say: the person's IP address is visible to peers, to the trackers named in the supplied link or file, and to DHT nodes; upload is off unless turned on; vuretro adds no tracker.

**Q-T5 Readers.** Licences: zip MIT, sevenz-rust2 Apache-2.0 (read). Behaviour:
| Topic | zip 9.9.0 | sevenz-rust2 0.25.0 |
|---|---|---|
| Absolute / `..` paths | `enclosed_name()` returns `None` (read; today's code uses it) | not handled by the default extractor; our extract-fn must check each name with our own rule (the existing `is_safe` is the model) |
| Symlinks | `is_symlink()`, `unix_mode()` available; today's code writes the link target text as a file (read, `unpack.rs:140`) | none in the crate (read); detect through `windows_attributes` (unix mode in the high 16 bits, reparse bit; to be proven by a fixture, opinion) |
| Encrypted | `encrypted()` (read); refuse with the "needs a password" message | `is_file_encrypted` (read); refuse |
| Declared vs real sizes | `size()` / `compressed_size()` are the header's claims; real bytes counted by our copy loop | entry `size()` is a claim; we copy from the `&mut dyn Read` ourselves and count |
| Counting while writing | yes, our loop owns the copy | yes with `decompress_file_with_extract_fn` |
Open risk (not verified): a 7z header can request a very large LZMA dictionary; whether the crate caps it is unread. S4 starts with a short spike on that, and limits the archive size (default: refuse a 7z whose declared dictionary is above 1 GiB, if the crate exposes it) or documents the gap.
**Important finding for the Engineer:** today's `unpack::extract` (used by the library import "Door A" and by `unpack_into_game`) has no limits (read, domain expert hazard 11 confirmed by the code). A zip handed "as is" to the library import because it holds a disc image is unpacked by that code. The limits and the symlink refusal therefore belong **inside `unpack::extract` itself** (default limits, same `Limits` struct), not only in a new function for downloads; otherwise a hostile zip from a torrent bypasses them through Door A. Rar through Door A keeps no byte limits (unrar writes the file itself); partial mitigation: check the entry count and declared sizes from the listing first. It stays a residual risk, to be written in the ADR's follow-up and the test report.

**Q-T6** Accept `btih` (40 hex or 32 base32) and torrents that carry a v1 hash (including hybrid). A magnet with only `btmh` gets "this torrent type is not supported yet". Reason: the engine parses `btmh` and hybrid (read), but I read no end-to-end v2-only download path. The app's own validator (REQ-TOR-07) runs before the engine sees the text (the engine accepts a bare 40-hex string and any URL with `xt` of btih or btmh; read), so each BA fixture is decided by our code, not by the library.

**Q-T7** Engine: ADR-003. Licence Apache-2.0 is compatible with MIT (read). Platforms: crate README offers binaries for macOS and Windows and builds Linux from source (doc); no build attempted by me. Size and build: not measured; the tree has 470 locked packages with all features (read), fewer with ours. Test seam: the `TorrentEngine` port (below) with a fake; a local swarm without internet by running two engine sessions on `127.0.0.1` with DHT and trackers off and `initial_peers` given (the option exists, read; the swarm test is not run).

**Q-T8** See section 1: decompression allowed by the licence text, notice missing, recommend a separate item.

**Q-T9 Doors B and C and the contract.** Doors stay as they are; they gain one entry and one flag.
- `install_game` (and the `inspect` path) get a `source: InstallSource` parameter: `Picked` (today) or `Download { item_id }`. With `Download`: the copy root is the item's content root (the folder after the one wrapper that REQ-TOR-45 found), not the exe's parent; the `I:` mapping is the exe's folder (inside the item folder, as today). Behaviour for `Picked` is byte-for-byte what it is now, covered by the existing tests.
- The warning is enforced in the backend, not only in the UI: a `Download` install is refused unless the app holds a one-shot, in-memory confirmation for that item, set by the command `confirm_download_install(item_id)` which the warning dialog calls (REQ-TOR-62, 65). The Tester's spy sits on the process-launcher port.
- Door C for a downloaded `.iso` or archive: copy into `roms/pc` as today, then verified by size before any deletion (REQ-TOR-67).
- Commands (UI to backend, all through `lib/api.js` and `mock.js`): `downloads_state()` (full list, plus settings used by the screen), `download_add_magnet(text)`, `download_add_file(path)`, `download_pause(id)`, `download_resume(id)`, `download_pause_all()`, `download_resume_all()`, `download_move(id, delta)`, `download_remove(id, delete_files)`, `download_handover_inspect(id)`, `download_handover_apply(id, choice)`, `confirm_download_install(id)`, `torrent_settings_set(...)`. Event: one `downloads-changed` event carrying only the changed items, coalesced to at most 4 per second per window (the BA's figure; the adapter keeps one stats poll per second, so the cap is rarely reached; opinion). Errors are codes (`NoSpace{need,have}`, `DiskFull`, `FolderMissing`, `BadMagnet`, ...) and the UI owns the words, so no raw text reaches the person (REQ-TOR-73).
- Stored contract: see Q-T10. Any later change of the item JSON needs an ADR and a version bump.

**Q-T10 Queue storage and crash.** One file `<data>/config/downloads.json`: `{"version":1,"items":[...]}`; item = `id` (`[a-z0-9-]+`, our own, never from the torrent), `info_hash`, display `name` (text only), `total_bytes`, `state`, `order`, `folder` (relative to the downloads root, or an absolute path for a chosen folder), `added_at`, `sharing` (bool), `error` (a code), `result` (the hand-over sentence code and numbers, so it survives restart, REQ-TOR-52), `torrent_file` (name of a stored copy). The `.torrent` bytes (or, for a magnet, the info dictionary once fetched) are kept in `<data>/config/downloads/<id>.torrent`, outside the item's content folder (so REQ-TOR-29 holds), so a resume does not need the network. Write: temp file, flush, rename over the old one (the repo already uses temp + rename in `roms.rs`; the Engineer reuses `JsonStore` if its write is atomic, otherwise adds that; not checked). A torn write therefore leaves the old file whole. A file that does not parse is renamed `downloads.json.corrupt`, the list starts empty, and the data on disk stays visible in Disk space. A newer `version` than the app knows: leave the file untouched and show the feature as "needs a newer vuretro" (never overwrite). Settings (additive fields with serde defaults, so old files load: `torrent_enabled=false`, `torrent_share=false`, `torrent_notice_seen=false`, `download_dir=None`) follow the existing Settings pattern; no version bump of Settings is needed because the fields are additive. State after restart: Downloading comes back Paused (H-04). The engine's own session persistence is off; fast-resume is off, so resume re-hashes the files (read; matches REQ-TOR-17, costs time on big torrents, shown as "Checking files").

**Q-T11 Real-OS differences** (opinion or doc unless marked; none tried):
- File names: apply one rule set on every OS, the strictest (Windows): reject `< > : " | ? *`, control characters, reserved device names (with or without extension), trailing dot or space; compare names after Unicode NFC normalisation and case folding to find collisions (APFS and NTFS are case-insensitive by default, ext4 is not). A torrent made on Linux that would collide on macOS is refused everywhere (REQ-TOR-40's "one rule, one test").
- Long paths: Rust's std switches to the `\\?\` form for long absolute paths on Windows (opinion); not verified for the engine, so the 240-character refusal stays until a real Windows run proves otherwise.
- Firewall and permissions: with sharing off there is no TCP listener, but DHT binds a UDP socket; an OS firewall may still ask once (Windows Defender Firewall, the macOS application firewall; doc/opinion). The notice cannot promise "no prompt". LSD off avoids the macOS Local Network prompt. Needs a real machine on each OS; listed as not verified.
- Free space on APFS: `statvfs` free space can include purgeable space (opinion); the 1 GiB reserve covers it roughly.
- Windows Door B refuses installers today; CD-013 Q-03 decides what the person sees; the design needs only `cfg!(windows)` in the hand-over decision (spy test with a fake flag).

## 2a. Amendment 2026-12-10: very large games (30 to 100+ GiB)

The user raised that PC games of 30 to 50 GiB and more would be blocked by the first version of Q-T2 and confirmed the direction. This section replaces the parts of Q-T2 and Q-T3 that it contradicts (they are edited above). Labels as before: read, doc, opinion. Nothing here was run; no real archive or torrent of that size was tried.

### 2a.1 Unpack limit and the ratio check

- **Limit** = free space of the target volume at start minus the 1 GiB reserve, re-read every 64 MiB written and before each entry (a statvfs-class call, cheap; opinion). Plus two header-honesty rules that cost nothing: the sum of declared sizes is checked against the same figure before the first byte is written, and no entry may write more bytes than it declared. A bomb must therefore lie in its headers (caught by the second rule) or be honestly huge (caught by the first). When the limit is hit: stop, remove the extraction folder, keep the download, item Error with the numbers (REQ-TOR-42).
- **Ratio 200** is kept, defined as bytes written / size of the archive file, checked once 64 MiB are written. Is 200 safe for real game repacks? **Opinion, not measured on any real archive.** Reasons: game data is mostly already compressed (video, audio, textures) or compresses 2x to 5x (executables, scripts, uncompressed audio), repacks that reach 3x to 5x are the high end (doc, general knowledge); ratio 200 needs more than 99.5% of the content to be zeros or one repeated pattern. Because the denominator is the whole archive, a game with one zero-padded file among real data does not reach it. Known false positives: a zipped or 7z'd raw disk image that is almost empty (a blank 4 GiB hard-disk image for DOS or Windows 9x games compresses by a factor of 1,000 or more, opinion) and a pre-allocated empty data file as most of the archive. Failure mode is a refusal with files kept, not data loss, and the number is one field of `Limits`, so it can be raised without a format change. For a big archive the ratio gives no real protection (10 GiB x 200 = 2 TiB, above any disk); the free-space limit and the header rules are what protect. For a small archive it is the guard that stops a 1 MB zip from filling the disk down to the reserve. Zlib's own maximum is about 1032:1 and LZMA can go far higher on zeros (doc, from memory); so 200 sits well below what a bomb reaches and well above what a game needs.
- **This also changes existing behaviour** (found while amending): the limits live inside `unpack::extract` (Q-T5 finding), so Door A imports and Door C first Play of existing users get the free-space limit and the ratio too. A ZIP of a near-empty disc or disk image would now be refused where it was imported before. The BA should record that in the spec, and S4 needs a regression test for the existing import paths.
- A crash or kill during extraction leaves a folder up to the full size. The extraction folder carries a marker file; the app removes marked folders, inside item folders only, at start (never outside, never a folder without the marker).

### 2a.2 No total time limit; watchdog and cancel

- Removed: the 30 minute limit. A 100 GiB unpack at 30 to 50 MB/s takes 35 to 55 minutes (opinion), which is legitimate.
- **Watchdog:** progress = at least one byte written or one entry finished in the last 60 s; a monitor thread reads an atomic "last progress" stamp (injected clock in tests). A decoder that produces no output for 60 s is a stall.
- **Cancel:** a `Cancel` token (already in the S4 signature `extract(archive, dest, &Limits, &Cancel)`) checked after every 64 KiB buffer and between entries, so a cancel acts within one buffer and the wait of the disk. Cancel removes the extraction folder and the item returns to "Ready to hand over" with the archive intact (as REQ-TOR-41). Deleting a 50 GiB folder takes time, so the state "Cleaning up" shows while it happens, in the background.
- **Limits of this design (honest):** a thread blocked inside a write or read call (a dead network drive) cannot be interrupted by either. The watchdog then marks the item as stalled, the screen unblocks, and the worker cleans up when the call returns. Whether `sevenz-rust2`'s extract function lets us stop in the middle of a solid block by returning an error was not read; I expect it (the callback owns the copy loop, read in Q-T5) but S4 must prove it with a fixture.
- Door A and Door C first Play use the same function. They pass a token that is never set until their screens get a Cancel (a separate item); the limits apply to them anyway.

### 2a.3 The disk check counts the whole footprint

Symbols: Dt = total download size from the torrent (the sum of file sizes, checked); Dr = bytes still to fetch (Dt minus verified bytes already on disk, so a Resume counts only what is missing); A = size of the archives in the torrent; U = unpacked size; L = the library copy; I = what an install or a folder copy adds; P0 = base size of a Windows prefix, **1 GiB** (the PC-INSTALL note puts one game at 1.1 GB for the prefix and files, domain expert section 3; opinion as a general figure); R = 1 GiB reserve.

**What is known when.** At add time and before the download starts only the torrent's file list exists (names and sizes). It gives D exactly and the kind of content roughly from the names (setup*.exe plus *.bin, *.iso, *.zip, *.7z, a game .exe). It cannot give U: the archive is not on disk, so its headers cannot be read (the earlier "if listable" text was wrong for this moment). So U is an estimate by factor (zip x2, 7z x3, rar x2; opinion, conservative; the domain expert puts repacks at 2 to 3x installed). The estimate becomes exact after the download, from the headers, before the unpack starts.

**Formula per payload kind** (the Doors are those of the domain expert report; names decide the kind before the download, the real classifier after):

| Payload kind | Door | What sits on disk at the peak | Required (before download) |
|---|---|---|---|
| Console ROM or disc files, no archive | A (copies) | download + library copy (L = Dt, upper bound) | Dr + Dt + R |
| Archive of ROMs or a disc | A (unpacks to its own temp, then moves) | download + unpacked temp (the move into the library is a rename on one volume, no extra) | Dr + U + R |
| Windows disc image `.iso` | C (copies into `roms/pc`) | download + library copy; and after the first Play a second copy as `game/` (read, domain expert section 3) | Dr + Dt + R now; plus Dt + P0 later (shown as a "needed later" line, REQ-TOR-68) |
| Windows content in an archive (REQ-TOR-53), installed-game folder | B (`copy_tree` into the prefix) | download + unpacked in the item folder + the copy into the prefix | Dr + U + U + P0 + R |
| same, holding an installer | B (installs) | download + unpacked + installed | Dr + U + I + P0 + R, I = 2 x payload (estimate until classified) |
| Windows installer files (exe/msi plus parts) | B | download + installed | Dr + I + P0 + R, I = 2 x Dt (repack default; over-estimates a plain GOG installer; opinion) |
| Installed or portable game folder | B preinstalled | download + copy | Dr + Dt + P0 + R |
| Nothing recognised | none | the download only (nothing is made) | Dr + R |
| A bundle (several kinds) | per kind | the sum of the kinds present; refined when the person picks entries | sum |

**Volumes.** Downloads may sit on another disk than the data folder (CD-012 Q3 C). The footprint is split per volume: the download volume holds Dr, the unpack folder (the item folder) and R; the data volume holds L, I, P0 and R. If both paths are on one volume the parts add up, otherwise each volume is checked on its own. The `Disk` port therefore needs `free_bytes(path)`, `volume_id(path)` (device id on Unix, volume serial on Windows; not tried) and `max_file_size(path)`. New check: a file over 4 GiB on a FAT32 volume is refused up front with its own message (large games have files that big; exFAT and NTFS are fine; reading the file system type was not tried on any OS, opinion).

**Committed space.** Two items may each fit alone and not together. The service subtracts, per volume, the remaining need (required minus bytes already written) of every other item that is Downloading, Unpacking, Copying or Installing before it compares with free space. Queued items are checked when they start (REQ-TOR-21), so deleted files of an earlier item help the next one.

**Which numbers block.** "Certain" = Dr + R on the download volume; "estimated" = everything else. Whole-footprint counting is what the user asked for. Whether a shortfall in the estimated part blocks the start is a decision of the user, because the estimates can be 2x off in either direction (opinion):

| Option | Meaning | Pros | Cons |
|---|---|---|---|
| A | Block on the whole footprint | simple, never fails late | refuses downloads that would have fitted when an estimate is high; a 40 GiB GOG installer is estimated at 80 GiB installed |
| B (recommended) | Block when the certain part does not fit; when only the estimated part does not fit, the screen shows the numbers and the person starts with one explicit confirm | no wrong refusal; the person sees the risk before spending a day | a person who confirms can still end at "needs space" after the download (non-destructive: the download stays, later stages re-check and pause) |

The spec as it stands (REQ-TOR-21) is A; I recommend B; the user decides (stakeholder matter, through the PM).

**Re-checks with exact numbers (REQ-TOR-24, 42, 49):** at each Resume (Dr and the rest), before unpacking (exact U from the headers), before the hand-over copy (real L) and before an install (I estimate, P0). A shortfall at these points pauses the item in "Needs space" with Resume; it never deletes anything.

**When the estimate is wrong in the middle of an extract:** the live free-space check of 2a.1 and an out-of-space error from the write both stop it: the extraction folder is removed, the download stays, the item says how much more is needed (the amount already written plus the rest the headers declare, minus free space). Cost: the time already spent unpacking is lost (up to the whole run on a huge archive). With exact header sizes before the unpack this happens only if another program fills the disk or the headers lie. During a Wine install the app cannot count what the installer writes; a failure removes the install folder (Door B does that today, read) and the download stays (REQ-TOR-51). Option for S5b (opinion, not tried): poll free space every 5 s during an install and cancel with the existing `wineserver -k` below half the reserve, instead of letting the disk fill.

**Effect of CD-013 Q-01 (delete downloads after import) on the peak:** none. The peak is reached before the import ends; deletion comes after the copy is verified (REQ-TOR-66, 67), so it never lowers the peak of that item. It changes what stays afterwards: with B (delete by default) the next item sees the space back; with A (offer) the space comes back only if the person agrees. With sharing on the files are never deleted (REQ-TOR-66), so the steady footprint stays Dt + the library copy. The only way Q-01 could lower a peak is deleting the archive right after a successful unpack, before the hand-over; I advise against it because REQ-TOR-51 wants the download kept for a retry.

### 2a.4 Could the pipeline avoid a copy? Options for the user (I do not decide)

| Option | Saves | How | Pros | Cons and risks |
|---|---|---|---|---|
| O1 Move instead of copy into the library (Door A, Door C) | L (about Dt) | Door A already has a `moving` mode for unpacked files (read); same volume = a rename (instant, no extra space); other volume = copy then delete | biggest saving for ROM, disc and iso payloads; instant | the torrent no longer has its files: cannot seed or re-verify, so only with sharing off, and the item must say "files moved"; on another volume a failed copy must never lose the only copy (REQ-TOR-67 check stays); the retry path of REQ-TOR-51 changes |
| O2 Extract in place: unpack directly onto the volume and folder of the destination (or into a temp folder on the destination volume, then rename), not into the item folder first | U in the "archive with Windows content, installed folder" case (the second U) | the unpack target is chosen after the listing and the person's choice (REQ-TOR-47) | halves that case's peak | classification reads executable headers, so the files must exist first; extract into a temp folder beside the destination, classify there, rename on success; if the person cancels, the folder is removed; mixes the download and the game folders if not careful (REQ-TOR-29) |
| O3 Copy-on-write clone where the file system has it (APFS clonefile on the primary platform; ReFS and btrfs elsewhere; ext4 and NTFS have none) | L on APFS only, when download and library are on one volume | a clone crate or the OS call, falling back to a normal copy (a crate such as `reflink-copy` exists, doc, not read) | safe: edits to one copy do not change the other; the user does nothing | helps one platform; behaviour differs per OS; the peak formula would have to know it (estimate stays conservative) |
| (not an option) hard links | | | | a program changing one name changes the other, and a Wine install can write to its source folder; I advise against |

My view (opinion): O3 as a free automatic win on macOS, then O1 and O2 offered as a user choice because they remove files the torrent still needs. Each needs a spec change and a Designer input; none is in the amended numbers above.

### 2a.5 The other numeric limits against very large torrents

| Limit | Problem at 30 to 100+ GiB | Verdict |
|---|---|---|
| `.torrent` and metadata 10 MiB | The piece-hash list is 20 bytes per piece. 100 GiB at 256 KiB pieces is 409,600 pieces = 8 MiB; at 128 KiB it is 16 MiB. A torrent of 90,000 files with typical paths is about 10 MiB. Typical game torrents use 2 to 16 MiB pieces (doc, general knowledge), so 10 MiB was enough for them, but not for many files or small pieces | Fixed: 32 MiB, the engine's own cap (read). The refusal message names the reason (too many pieces or files) |
| Files per torrent and per archive 100,000 | A big modern game can have more loose files (opinion) | Fixed: 250,000. Hash check, name collision test and validation are linear in the count; budget: validation of a 32 MiB torrent under 500 ms (opinion, measured in S1a) |
| File handles | **Flag, not verified.** If the engine keeps every file open, 100,000 files exceed the default per-process limit on macOS (256 soft limit for programs started by the system, doc/opinion) and on Linux (often 1,024). I did not read the librqbit storage code for this | The adapter raises the soft `RLIMIT_NOFILE` toward the hard limit at start on macOS and Linux (Windows has no comparable limit for this use); S1b test with a 100,000-file fixture on a real machine. If the engine holds handles open, report it before S1b closes |
| Piece length | A hostile torrent with a 1 GiB piece makes each in-flight piece a large buffer if the engine buffers whole pieces (not read: I did not read the piece-buffering code) | New bound 16 KiB to 32 MiB (opinion; real torrents are inside it). S1b measures peak RSS with a 16 MiB-piece fixture and several connections |
| Memory for hashing and piece storage | The piece hashes (up to 32 MiB), the have-bitfield (about 50 KB for 400,000 pieces) and the engine's in-flight pieces; hashing reads a file chunk by chunk (not read) | No change to numbers; measured in S1b (idle and during download, with the 100,000-file and the 16 MiB-piece fixtures) |
| Hash check time on resume (REQ-TOR-17) | Re-hashing 100 GiB takes about 1.5 to 3 minutes on a fast SSD and 8 to 10 minutes on a disk at 200 MB/s (opinion; SHA-1 speed on the machine not measured). Several large items after a crash would take long | One check at a time across all items; only items that are being resumed are checked, not Done or Paused ones; "Checking files" shows percent and can be paused or cancelled. If the real run shows it too slow, the engine's fast-resume option (exists, off by default, read) is the remedy, at the cost of trusting the files without re-hashing; user decision at that time |
| Magnet info time limit 5 min | Metadata of a large torrent is typically under 2 MB; 32 MiB at 100 KB/s takes 5.5 minutes | Keep 5 minutes, but as "no new metadata bytes for 5 minutes" if the engine exposes the progress; otherwise the total 5 minutes (not read which) |
| Path part and whole path; Windows 240 | Not size-related | Unchanged. Deep paths in big games plus the data folder and item folder can pass 240 on Windows: the refusal stays, tested on a real Windows machine |
| Reserve 1 GiB, unpack buffer, depth 32 | Not size-related | Unchanged |
| Copy steps (library copy, `copy_tree`) | A 50 GiB copy takes minutes. The existing copy functions (not read by me; the domain expert read them as copying) may have no progress and no cancel | S5b: the copy of the hand-over reports progress, can be cancelled, and removes a partial copy; the state "Copying" is shown. Size check after the copy stays (REQ-TOR-67) |
| 7z dictionary (R3) | Earlier text proposed refusing a dictionary over 1 GiB. 7-Zip's maximum is 1,536 MiB (doc, from memory), and large repacks may use big dictionaries, so that figure could refuse legitimate files | Replace by: refuse when the dictionary is above half of the machine's available RAM (if the crate exposes it); S4 spike confirms; otherwise document the gap |
| zip with sizes over 4 GiB (zip64) | Each game file over 4 GiB needs zip64 | `zip` 9 supports it (doc/opinion, not tested). S4 fixture: a zip written with the crate's forced-zip64 option |
| Sizes in IPC | JS numbers are exact up to 2^53 (8 PiB) | The 2^53 refusal in the table above |

### 2a.6 Input for the Designer (through the PM)

Before a download starts (at the add step, after the metadata is known) the screen shows three things, and keeps showing them on the item while it waits:
1. **Download size** (Dt, and Dr when resuming).
2. **Estimated unpacked size**, shown only when the torrent has archives, labelled "estimate" until the headers are read.
3. **Space needed** (the footprint of 2a.3, with the reserve), next to **space available**, and when the downloads folder and the data folder are on different disks, one pair per disk. A short breakdown line (download, unpacked, library copy, install) is useful for a person deciding what to delete; the Designer decides how much to show. A "needed later" line for Windows images and archives (REQ-TOR-68).
Also needed: the shortfall state with the numbers and the way out (free space, choose another folder), the explicit-confirm path if the user picks option B, a "Needs space" state at the later re-checks, the FAT32 message, the states "Unpacking" (progress in bytes against the estimate, a Cancel button, no time estimate that pretends to be exact), "Checking files" (percent, pause), "Copying" (progress, cancel) and "Cleaning up". Free space is read when the screen opens and when the add step is shown, not every frame (opinion on cost).

### 2a.7 What the BA must change in the spec (REQ ids and H-10)

| Where | Change |
|---|---|
| H-10 | Replace the numbers: `.torrent` and metadata 32 MiB (was 5 and 10); files 250,000 (was 100,000); archive total: free space minus reserve, no 50 GiB cap; ratio 200 whole-archive after 64 MiB (unchanged number, new definition); entries 250,000; depth 32; time: no total limit, 60 s no-progress watchdog; add piece length 16 KiB to 32 MiB and the 2^53 size bound; magnet time: 5 minutes without new metadata. Note that these are still proposals, not measurements |
| REQ-TOR-08 | Cap 32 MiB; add fixtures: valid torrent of 200,000 files accepted, 300,000 refused, piece length 8 KiB and 64 MiB refused, a 100 GiB torrent with 4 MiB pieces accepted; the refusal names "too many pieces or files" |
| REQ-TOR-11 | File limit 250,000; remove "declared size larger than free space" from here (it moves to REQ-TOR-21); add refusal of totals above 2^53, of piece length out of range, and of a file over 4 GiB on a FAT32 target |
| REQ-TOR-12 | Metadata limit 32 MiB; the 5 minute limit counts time without new metadata |
| REQ-TOR-13 | States "Checking files" and "Unpacking" show percent; "Unpacking" has Cancel; add "Copying" and "Cleaning up" |
| REQ-TOR-17 | Resume checks one item at a time and only the item being resumed; progress and pause during "Checking files" |
| REQ-TOR-21 | Rewrite to the whole footprint (2a.3): per volume, with the committed space of other active items, the three numbers of 2a.6 in the message, the blocking rule per the user's answer (A or B); example fixtures per payload kind in the table, with a fake `Disk` |
| REQ-TOR-22 | The estimate by kind and factor before the download, exact after; "needed later" for Windows images (links to REQ-TOR-68) |
| REQ-TOR-24 (and 49) | Re-check also before the hand-over copy and before an install, with exact numbers; a shortfall pauses ("Needs space"), never deletes |
| REQ-TOR-26 | The check is per volume; FAT32 and file over 4 GiB message |
| REQ-TOR-35 | Unpack target depends on the user's answer to the copy-avoidance question (2a.4); nothing changes until answered |
| REQ-TOR-39 | Remove "total size over 50 GiB" and "time over a limit"; unpack limit = free space minus reserve, live; per-entry declared size rule; ratio defined as in 2a.1; entries 250,000; add the 60 s watchdog, and a fixture list: 1 MB zip of zeros stops; headers declaring 1 KB with 1 GB inside stop; a fake disk with 1 GiB reserve left stops at free minus reserve; a 60 GiB honest archive on a fake disk with 200 GiB free is not refused; a fake reader silent for 61 s (injected clock) stops; a run lasting 2 simulated hours with steady progress is not stopped |
| New REQ (BA assigns the id, next to 39) | Unpacking is cancellable: Cancel returns the item to "Ready to hand over", removes the extraction folder, keeps the archive; orphan extraction folders (with the marker) are removed at app start |
| REQ-TOR-41 | Add: a stalled unpack (watchdog) gives its own plain message |
| REQ-TOR-42 | The message says how much more space is needed; live and write-error cases both covered |
| REQ-TOR-48 to 52, 66 to 68 | The hand-over copy shows progress, can be cancelled and removes a partial copy (new criterion in 51); REQ-TOR-66 states that deleting after import does not lower the peak and is never done while seeding; REQ-TOR-68 also states the space the first Play will need |
| REQ-TOR-54 | The free-space messages carry the three numbers; wording by the Designer |
| Section 9 (open questions, via the PM) | Two new questions for the user: Q-11 which rule blocks (2a.3 A or B), Q-12 may the pipeline avoid a copy (2a.4 O1, O2, O3) |
| Section 10 (answers Q-T2, Q-T3) | Copy the amended table and the correction that U cannot be listed before the download |

### 2a.8 Not verified in this amendment

- No real archive, repack or torrent over 1 GiB was looked at; the verdict on ratio 200, the factors (zip x2, 7z x3, installer x2, P0 1 GiB) and the hash-time figures are opinion from general knowledge.
- Whether librqbit keeps all files open, how it buffers pieces, and what its fast-resume does were not read; the handle, piece-length and memory rows are flags for the S1b spike.
- `sevenz-rust2` stopping mid-solid-block, its dictionary cap, and the zip64 path were not tested.
- `volume_id`, the file system type and free-space calls on the three OSes, FAT32 detection, APFS cloning, `RLIMIT_NOFILE` behaviour on macOS and Linux and Windows file-handle limits were not tried.
- The existing copy functions (Door A, `copy_tree`) were not read by me for progress or cancel.

## 3. Components and crates (for all slices)

```
ui (Svelte)  lib/api.js, mock.js, new lib/downloads.js (pure rules: states, sort, labels; tested), components
src-tauri    commands/downloads.rs (thin), wires adapters, owns the downloads-changed emitter
vuretro-core    NEW module downloads/: item model, state machine, queue rules, validators (magnet, torrent metadata, names, limits), ports TorrentEngine, Disk, DownloadStore; use cases in service.rs
vuretro-library NEW adapters: extract (limits, zip/7z), classify (content kinds), FsDisk (fs4), JsonDownloadStore; changes to wine_installer (InstallSource)
vuretro-torrent NEW crate: librqbit adapter of TorrentEngine; the only crate that knows tokio and librqbit; only src-tauri depends on it
```
`crates/core/tests/architecture.rs` gets: `vuretro-torrent` depends only on `vuretro-core`; `vuretro-library` and `vuretro-runner` must not depend on it (the runner stays small and fast to start); core still has no I/O dependency. The SAD (`ARCHITECTURE.md`) gets the new crate and the data folder entries (`downloads/`, `config/downloads.json`, `config/downloads/`) when ADR-003 is accepted; I do not edit the SAD before then.

The `TorrentEngine` port (sketch, no code): `start(settings)`/`stop()`, `list_only(source) -> metadata summary` (name, files with sizes and attributes, info hash, bytes length), `add(source, folder, paused)`, `pause(id)`, `resume(id)`, `remove(id, delete_files)`, `snapshot() -> per-item progress` (bytes done, rate, peers, state, uploaded bytes), `set_sharing(bool)` (implemented by session restart). A synchronous trait; the adapter owns a tokio runtime on its own threads, so core and Tauri commands stay synchronous.

Performance budget (proposals, to be confirmed in the S1b spike; measured with a fake peer swarm on one machine, then once on a real machine with a game running):
| Item | Budget | How measured |
|---|---|---|
| Feature switch off | 0 engine threads, 0 sockets, 0 extra RSS | `lsof`, thread count, RSS before and after |
| Session on, no active item | at most 0.5 % of one core, extra RSS at most 60 MB | idle sample for 60 s (the RSS figure is a guess; if exceeded, the spike reports it and the PM decides) |
| Downloading, one item at 10 MB/s | the app's UI thread under 5 ms per update, 60 fps scroll of a 20 item list | UI test with fake engine, ui-shots, Chrome timing |
| Progress events | at most 4 per second per window; payload only changed items | counter in the emitter test |
| Hash check on resume | one file check at a time; reads do not starve a running game (frame time of the runner unchanged within noise) | real machine, game running, `perf` figures the runner already prints |
| Add to list | new item visible in under 2 s (REQ-TOR-06) | fake engine test |
| Extraction | limit reached and stopped within 64 MiB of writing, memory flat (copy buffer 64 KiB); cancel acts within 1 s (one buffer, and the wait of the disk) | fixtures with lowered limits; peak RSS sampled; injected clock for the watchdog |
Open risk for the PM: a download hashing and writing next to an emulator can cost frame time on a weak machine (opinion, not measured). If the real-machine test shows it, an automatic default "pause downloads while a game runs" fits the project principle (automatic, no setting), but it is a behaviour the user should decide; not added now.

## 4. Slices: confirmation and outlines

**Order.** The BA's order works with two splits: S1 is more than about 5 days, and S5 is too. Proposed order: ADR accepted, then S1a, S4 and S5a in parallel (none needs the engine), S3 against the mock in parallel, S1b, S2, S5b, S6. S1a to S4 stay free of the open CD-013 questions except Q-02 and Q-06 for S4 and Q-08 and Q-09 for S3 (the PM's CD-013 already says so).

| Slice | Fits about 5 days? | Change |
|---|---|---|
| S1 | No | Split: **S1a** the port, the fake engine and all validators (REQ-TOR-07 to 12 first half: magnet, `.torrent` bytes, names, sizes, item folder id) in `vuretro-core`; **S1b** the librqbit adapter, the upload switch, the local swarm test, REQ-TOR-03, 31, 32, 34 (REQ-TOR-70, 71, 72 across both) |
| S2 | About 5 days, upper end | Keep. If the Disk space page row slips, move REQ-TOR-27 to S3 |
| S3 | About 5 days, depends on the Designer | Keep; built against the mock |
| S4 | About 5 days | Keep; start with the 7z dictionary spike; includes putting the limits into `unpack::extract` |
| S5 | No | Split: **S5a** classifier (pure, `classify` adapter over a folder listing and file headers; REQ-TOR-44 to 47, 53 classification part); **S5b** hand-over wiring (REQ-TOR-48 to 52, 66 to 69, `InstallSource`, Door B/C change) |
| S6 | Small, about 2 to 3 days | Keep |

### S1a Port, fake, validators
- Components: `vuretro-core::downloads` (model, validators, `TorrentEngine` port, fake engine for tests in `crates/core/tests`).
- Interfaces: `validate_magnet(&str) -> Result<MagnetInfo, AddError>`, `validate_torrent_bytes(&[u8], &Limits) -> Result<TorrentSummary, AddError>` (own bencode walk with depth limit, 10,000-deep fixture must not overflow the stack; the engine's parser is not trusted with the stack for this input, opinion), `validate_names(&TorrentSummary) -> Result<(), AddError>`, `item_id(...)`.
- Tests (fakes, no network): every fixture in REQ-TOR-07 to 12; names rules table-driven; deterministic, CI-able. Real machine: none.
- Budget: each validation under 100 ms for a 10 MiB input (opinion; measured in the test).

### S1b Engine adapter
- `vuretro-torrent`: lazy session, `disable_upload` and the configuration of Q-T4, `list_only` before `add`, folder per item, timers for the magnet limit, `StorageFull` mapping, `set_sharing` by session restart.
- Tests: adapter unit tests with `127.0.0.1` two-session swarm (REQ-TOR-31, 32); `architecture.rs` rules; no-listener check. Real machine: `lsof`, three-OS build, firewall prompts, memory and binary size. The swarm test needs no internet.
- Budget: the table above (idle, switch off).

### S2 Queue, pause, disk
- Components: queue rules and state machine in core (pure); `JsonDownloadStore`, `FsDisk` in library; use cases in `service.rs`; Disk space group via existing STO-01 usage code.
- Tests: fake engine and fake disk (full, unreadable, missing, shrinking), kill-and-reopen (store reload with a torn temp file), migration test for `version`; Disk space page test. Real machine: real full disk is not tested (fake only).
- Budget: state change to event under 250 ms; store write under 20 ms for 100 items.

### S3 Screen
- Designer's spec first. UI: `lib/downloads.js` pure rules, components, `mock.js` answers. Hidden-feature rule tested by DOM search with the switch off.
- Technical constraints for the Designer: progress arrives at most 4 times a second; names are text only; item errors come as codes with numbers; the list can hold about 100 items, so the screen should be a plain keyed list (virtualisation is not needed at that size, opinion); the same focus model as the rest of the app (keyboard, mouse, gamepad); no raw paths outside the item folder in any message.
- Tests: component tests, ui-shots with the switch off and on.

### S4 Extraction
- `vuretro-library::unpack`: one `extract(archive, dest, &Limits, &Cancel)` for all callers (Door A, Door C first Play, downloads), returning a typed error (`Unsafe`, `Symlink`, `Encrypted`, `Bomb{kind}`, `NoSpace`, `Damaged`, `Unsupported`) and removing `dest` on any error; `list` without writing; `windows_content(names)` rule for REQ-TOR-53.
- Tests: fixtures generated at test time into temp folders (bomb, slip, symlink, split, password, truncated); lowered limits make them fast; a marker-file test for REQ-TOR-43. Real machine: none for logic; case-insensitive collision rule is pure.
- Budget: Q-T2 table; 100,000-entry fixture lists in under 5 s (opinion).

### S5a Classify
- Pure function over a listing plus header reads through the existing `installer_kind` and `pe_info`; returns a kind or a question (the table in the domain expert's section 2). No process spawn; a spy proves it.
- Tests: 10 fixture folders; a bundle starts with every installer unchecked.

### S5b Hand-over
- Core use case `handover(item, choice)`; `InstallSource::Download`; copy verified by size before any delete (REQ-TOR-67); Windows branch by Q-03. Delete-after-import follows CD-013 Q-01 and is blocked until answered; until then files are kept.
- Tests: fake Door B and C, process-launcher spy, cancel path leaves the folder and the library unchanged.

### S6 Warning
- Backend one-shot confirmation (above); dialog with Cancel default, Esc and outside click do nothing. Tests: launcher spy (zero launches before confirm), UI focus tests. Blocked on CD-013 Q-04, Q-05 and approved wording.

## 5. Risks, in order

| # | Risk | Mitigation |
|---|---|---|
| 1 | Upload refusal is read, not run | S1b swarm test; revisit ADR if not 0 |
| 2 | Dependency weight (tokio, reqwest, TLS) and unknown build on Ubuntu and Windows | S1b spike builds on all three before the rest of the slice; `rust-tls` to avoid OpenSSL |
| 3 | Hostile archives through the old code paths | limits inside `unpack::extract` (S4); rar residual risk stated |
| 4 | 7z dictionary memory | S4 spike |
| 5 | Engine memory per hostile peer (up to 32 MiB per metadata offer) | peer limit, time limit; measure |
| 6 | CPU, disk and network load next to a running emulator | real-machine test, possible automatic pause (user decision) |
| 7 | Firewall prompts even with sharing off (DHT UDP) | notice does not promise silence; real machine per OS |
| 8 | Single-maintainer major-version library | pin exact version; port keeps a replacement possible |

## 6. Not verified, plainly
- No build, no run, no swarm, no real torrent. Every statement about librqbit is a reading of the 9.1.0 source of `librqbit` and `librqbit-core`; DHT, uTP, UPnP, LSD, tracker and storage crates beyond `fs.rs` were not read.
- libtorrent statements are from my own knowledge and web search metadata, not read.
- The numbers in Q-T2, the performance budget and the 60 MB idle figure are proposals, not measurements.
- `fs4`, `statvfs` and Windows call behaviour, Windows long paths, APFS purgeable space, firewall and Local Network prompts are from general knowledge, not tried on any OS.
- Whether `JsonStore` writes atomically was not checked.
- Large-game amendment: see 2a.8.
- 7z symlink attribute layout and dictionary cap not verified.
- The UnRAR licence is summarised from its own text; not legal advice; the lawyer's review in CD-012 Q4 is a separate gate.

## 7. Needs from the PM
1. The user to accept or change ADR-003 (engine; zip and 7z readers; rar stays as is). Until then S1b and S4 do not start; S1a, S5a and S3 against the mock can be Ready earlier.
2. A backlog item: "ship the UnRAR licence text in the third-party notices" (and a check that the existing `unrar` use stays decompression-only).
3. The BA to split S1 and S5 as proposed and to change the numbers in H-10 to section 2's Q-T2 table **as amended** and to make the changes listed in 2a.7 (large games: no 50 GiB cap, no 30 minute limit, whole-footprint disk check, metadata cap 32 MiB).
3a. Two stakeholder questions for the user (the PM files them with CD-013): the rule that blocks a start when the estimated footprint does not fit (2a.3), and whether the pipeline may avoid a copy (2a.4).
4. A decision for later (not now): automatic "pause downloads while a game runs", if the real-machine test shows frame-time cost.
