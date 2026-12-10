---
id: ADR-003
status: proposed
date: 2026-12-10
author-role: ta
sources: docs/01-business-analysis/spec/torrent-download.md (section 10, Q-T1..Q-T11); docs/06-governance/decisions/CD-012.md; docs/01-business-analysis/reports/domain-expert/2026-12-10-torrent-handover.md; librqbit 9.1.0 and librqbit-core 9.1.0 source (crates.io tarballs, read, not built, not run); crates/library/src/unpack.rs; unrar_sys 0.5.8 vendor/unrar/license.txt
links: docs/02-architecture/reports/ta/2026-12-10-torrent-design.md, docs/04-wbs/backlog.md (TOR-39)
---
Role: ta

# ADR-003: Use librqbit (with its `disable-upload` feature) as the torrent engine, behind a port; zip and 7z readers with our own limit-counting writer; rar stays handed over as is
- Status: Proposed
- Date: 2026-12-10   Proposed by (role): ta   Decided by: (the user, pending)   Links: docs/01-business-analysis/spec/torrent-download.md, docs/06-governance/decisions/CD-012.md, docs/02-architecture/reports/ta/2026-12-10-torrent-design.md

Evidence labels: **read** = I read the source or the file in this session; **doc** = a web page or crates.io/GitHub metadata I fetched; **opinion** = my judgement. No downloaded program was run, nothing was compiled, and the source tarballs were only unpacked into a scratch folder and read.

## Context (problem, forces, constraints)
TOR-39 adds a download feature for magnet links and `.torrent` files the person supplies. CD-012 (binding): upload off by default with a Settings switch (Q1 B); zip and 7z unpacked by vuretro, rar and disc images handed over as they are, the ADR may revisit rar (Q2 B); `downloads/` in the data folder with an override (Q3 C); feature hidden behind a switch (Q5 B). The project is MIT licensed (`Cargo.toml`, `LICENSE`, read), builds on macOS, Ubuntu and Windows, keeps the core free of I/O, and keeps the runner small (`crates/core/tests/architecture.rs`). The engine must be able to (a) stay idle with no socket while the feature is off, (b) send no piece data at all while the sharing switch is off, including during the download (spec Q-T1), (c) be replaced by a fake in tests (REQ-TOR-70).

## Options (each: pros, cons, cost)

### Engine
| Option | What | Pros | Cons | Cost |
|---|---|---|---|---|
| A | `librqbit` 9.1.0 (Rust, async on tokio) | Licence Apache-2.0, compatible with MIT (read: `Cargo.toml` of librqbit and librqbit-core; the upstream LICENSE is the Apache 2.0 text, doc). Pure Rust, no C++ toolchain: matches the existing macOS CXXFLAGS pain. Maintained: 9.1.0 published 2026-10-29, repo pushed 2026-11-03 (doc, crates.io and GitHub API), about 250k downloads. Has a Cargo feature `disable-upload` and a runtime `SessionOptions.disable_upload` (read, section "Q-T1" below). `list_only` add mode gives the metadata without writing files; `paused` add; `delete`/`pause` on the session; `storage_factory` for a custom store; `ratelimits`; per-session switches for DHT, LSD, trackers, UPnP, listen sockets (read). Parses `btmh` magnets and has hybrid v1+v2 handling (read, `magnet.rs`, `torrent_metainfo.rs`). Rejects `..` and separators in path parts (read, `validate`). Metadata fetch capped at 32 MiB (read, `peer_info_reader/mod.rs:87`). | Big dependency tree: its `Cargo.lock` has 470 packages with all features on (read; the real count with the features we pick is smaller and not measured). Pulls tokio and reqwest (HTTP client for tracker/URL use) into the build; default TLS is `default-tls` = native-tls, which means OpenSSL on Ubuntu (read, features list); a `rust-tls` feature exists. Edition 2024 crate (needs the project's Rust toolchain to be recent enough, not checked). `disable_upload` is fixed when the session is created (read): the sharing switch means rebuilding the session. Upload ban is not tested by us yet. Single maintainer (doc: one main author). Not 1.0-stable API (version 9, majors move often, opinion). | Smallest adapter of the options (one crate, tests with a fake); dependency build time and binary growth not measured (see Honesty note) |
| B | libtorrent-rasterbar through Rust bindings | The most mature engine (doc: BSD-3-Clause, used by qBittorrent; opinion), full BEP coverage, tested at scale. Upload can probably be restricted by settings (unchoke slots / `upload_mode`; opinion, not verified) | The Rust bindings on crates.io are stale: `libtorrent-sys` 1.0.0 last updated 2022-06 and `libtorrent` 0.1.1 2022-06 (doc, crates.io search). Using it means our own cxx bridge to a large C++ library plus Boost on three platforms, or a vendored build (needs a `vendor/` source record). Heavy build, macOS CLT already needs a CXXFLAGS workaround. C++ code on untrusted network input inside the app process. | Largest adapter plus a C++ build on three platforms; I do not recommend |
| C | Run an external torrent program (qBittorrent, transmission-daemon) as a child process | Process isolation; mature | We would have to ship or require it: "no manual setup" principle fails; ships third-party GPL code; the runner-style control is another protocol to build | large; not recommended |
| D | Write our own minimal client | No dependency | Protocol, DHT, resume, disk checks: months, and it would be the least tested part of the product | not recommended |
| E | Other Rust crates (`fx-torrent` 0.10.5, `irontide` 1.7.0, both updated in 2026; `cratetorrent` 2020, v1 only) | Candidates exist (doc, crates.io search) | I did not read them; far less used (about 3k downloads vs 250k for librqbit, doc); no evidence they can disable upload | not evaluated; listed so the user knows the field was looked at |

### Archive readers
| Option | Pros | Cons |
|---|---|---|
| Keep `zip` 9 (MIT) and `sevenz-rust2` 0.25 (Apache-2.0), both already in `crates/library/Cargo.toml` (read), and write our own extraction loop that counts bytes actually written, enforces the limits and refuses symlinks | No new dependency; pure Rust; licences compatible; `zip` exposes `is_symlink`, `unix_mode`, `encrypted`, `enclosed_name`, `size`, `compressed_size` per entry (read, `read/zipfile.rs`); `sevenz-rust2` has `decompress_file_with_extract_fn` giving us each entry and a `&mut dyn Read` to copy ourselves (read, `util/decompress.rs`) | Today's `extract` uses `sevenz_rust2::decompress_file` and a plain `io::copy` with no limits (read, `unpack.rs:113-144`). `sevenz-rust2` has no symlink handling at all (grep for `symlink` in its `src` found nothing, read): it would write a symlink entry as a regular file; we must read `windows_attributes` ourselves to detect one (high 16 bits unix mode `0o120000`, or reparse-point bit; this layout is from my knowledge of the 7z format, opinion, to be tested with a fixture). 7z LZMA dictionary memory is decided by the archive header: a hostile 7z could ask for a very large dictionary. I did not check whether the crate caps it (not verified): a spike in S4; the refusal threshold is half of the available RAM, not a fixed 1 GiB, because 7-Zip allows up to 1,536 MiB and large repacks may use big dictionaries (doc, from memory) |
| Replace the readers | none found that is better | cost without evidence |

### Rar (spec Q-02, Q-T8)
Read: `unrar` 0.5.8 and `unrar_sys` 0.5.8 are `MIT OR Apache-2.0` wrappers, but `unrar_sys` vendors the C++ UnRAR source whose own `vendor/unrar/license.txt` is the "UnRAR freeware" licence. Its terms (read, quoted in meaning): source may be used in any software to handle RAR archives free of charge; it may not be used to build a RAR-compatible archiver or to re-create the RAR compression algorithm; distribution of modified UnRAR source needs the paragraph kept in the licence or documentation; unmodified distribution inside other software is allowed; no warranty. Consequence (opinion, not legal advice): decompression-only use inside an MIT app is allowed by the text, so the licence is not a blocker for CD-012 option C; what the licence asks of us is to ship the licence text with the app (the repo has no third-party notices file that mentions unrar, read: a grep of `*.md`, `*.txt`, `*.json` outside docs found nothing). It is not an OSI licence, which matters for Linux distro packaging only (opinion). The technical reason to keep rar out of the new extraction path is different: the C++ code is memory-unsafe on untrusted data in the app process, and the crate's `extract_with_base` writes the file itself, so we cannot count the bytes actually written or stop in the middle of an entry; only the declared size could be checked (read, `unpack.rs:55-78`; opinion for the consequence).

| Option | Meaning | Recommendation |
|---|---|---|
| R1 (CD-012 Q2 B, spec Q-02 A) | rar and disc images handed over as they are; plus a separate backlog item "ship the UnRAR licence text" (the existing code already links it) | recommended for v1 |
| R2 | Unpack rar in the new path with limits | possible later, licence allows it; weaker limits as above; needs the user (CD-012 says any change comes back to the user) |

## Decision (one sentence)
Use `librqbit` 9.1.0 with the `disable-upload` feature, behind a `TorrentEngine` port with an engine-free session created only when the first item is added, keep the existing `zip` and `sevenz-rust2` readers with a new extraction loop of our own that counts what is written, and leave rar handed over as is (CD-012 Q2 B), with the licence text of UnRAR added to the notices as a separate item.

### What the engine can and cannot do (answers Q-T1, Q-T4, Q-T6, read in librqbit 9.1.0 source)
- **Upload of piece data with sharing off: it can be switched off, during and after the download.** With the feature `disable-upload` compiled in and `SessionOptions.disable_upload = true`: the session never sends a bitfield (`should_send_bitfield` false), never sends `have` (`should_transmit_have` false), and a `Request` from a peer makes the peer connection fail with "upload disabled, but peer requested a piece" (`on_download_request`), so no piece data is sent; once a torrent is finished, new peers are ignored (`task_peer_adder`). Caveats: (1) the feature is a compile-time Cargo feature and the flag is a session option read when the session is created, so turning the sharing switch on or off means pausing everything, dropping the session and creating a new one (a few seconds; the list is ours, so nothing is lost); (2) metadata pieces (the `info` dictionary, `ut_metadata`) are still served to peers for non-private torrents (read, `send_metadata_piece` not gated): that is the torrent's description, not file data, and the first-use notice and REQ-TOR-31 wording must say "no file data", not "no traffic"; (3) the peer sees our IP address, our connection and our handshake whatever we do; (4) some swarms and private trackers reward sharing and may choke or ban a client that gives nothing back (CD-012 Q1 con, doc). The test in REQ-TOR-31 (local swarm, count of bytes sent) is how this is verified; it is not run yet.
- **Idle when the switch is off:** the engine is not constructed until the first item is added (our port creates it lazily), so no socket exists; the engine itself opens sockets in `Session::new_with_opts` (UDP tracker client, DHT, LSD, optional listener; read), so "idle" is guaranteed by not creating a session, not by a setting.
- **What a hash-only magnet makes the engine contact** (Q-T4, read): DHT (UDP, default on with persistence), trackers listed in the link or `.torrent` plus any in `SessionOptions.trackers` (default empty), local service discovery (multicast, `disable_local_service_discovery`), peer exchange with peers it has, and an optional TCP/uTP listener (`listen`, default `None`) with optional UPnP port mapping (default off). No web seeds were found in the code (grep not exhaustive, not verified). Chosen configuration: DHT on (without it a hash-only magnet cannot find peers), DHT persistence off or inside our data dir (the default writes to an OS-specific folder, read), LSD off, no extra trackers, trackers from the supplied link or file only, UPnP off, `listen` off when sharing is off, `listen` TCP only when sharing is on. Not disabled: `disable_trackers` stays false because the person's own link supplies trackers (REQ-TOR-34). The first-use notice must say the person's IP address is visible to the peers and to the trackers of the supplied link, and (with DHT) to DHT nodes.
- **v2 and hybrid** (Q-T6): the magnet parser accepts `urn:btmh:1220<64 hex>` and hybrid torrents validate (read). Whether a pure v2 torrent downloads end to end is not verified (I read no download path for it). Recommendation: accept `btih` (40 hex or 32 base32) in the app's own validator; refuse a magnet that has only `btmh` with the message "this torrent type is not supported yet"; accept a hybrid because it carries `btih`.
- **Metadata size:** the engine refuses a peer's metadata over 32 MiB and allocates the buffer in one piece (read, `peer_info_reader/mod.rs:86-90`); the app's own limit (32 MiB since the 2026-12-10 amendment, the same figure as the engine's, so there is no gap) is applied after the fetch, by `list_only`, before any file is created. A hostile swarm can make the engine allocate up to 32 MiB per connection that offers a large size (opinion on the worst case; concurrency not measured); mitigated by the peer limit per torrent (`peer_limit`, read) and by dropping the item at the time limit.
- **Files are written inside the folder we give** (`output_folder` per torrent, read in `AddTorrentOptions`; the engine creates directories and opens files with `create(true)` and does not create symlinks, read in `storage/filesystem/fs.rs` and the grep). It already refuses `..` and `/` or `\` inside a path part (read). It does not refuse Windows reserved names, over-long parts, control characters or case collisions (not seen, so our validator does that, REQ-TOR-09). A torrent with the BEP 47 symlink attribute is written as a regular file (read: no symlink code in storage); our validator refuses it anyway.
- **Resume:** `fastresume` is off by default (read); on resume the engine re-hashes the files, which is what REQ-TOR-17 asks for; large torrents take a while ("Checking files").

### Amendment 2026-12-10: very large games (the user raised 30 to 50 GiB and more; direction confirmed)
Numbers and reasons are in the design report, sections Q-T2 (amended) and 2a. Effect on this ADR: the engine and reader choices are unchanged; the limits of our extraction loop change.
- No fixed archive cap (the 50 GiB is removed): the unpack limit is free space minus the 1 GiB reserve, read again while writing, plus two header-honesty rules (the sum of declared sizes must fit; an entry may not write more than it declared). Ratio 200 stays (whole-archive, checked after 64 MiB). My opinion, not measured on a real archive: 200 is safe for real game data and repacks; it can refuse a zipped, almost empty disk image.
- No 30 minute extraction limit: a 60 s no-progress watchdog and a cancel token remain.
- The disk check before a download counts the whole footprint (download, unpacked, library copy, install, Wine prefix) per volume, with space already committed to other items; the unpacked size cannot be read from headers before the download, so it is an estimate until the download ends.
- Metadata and `.torrent` cap 32 MiB (the engine's own cap), files per torrent or archive 250,000, piece length 16 KiB to 32 MiB; a file-handle limit and the engine's piece buffering are flags for the S1b spike (not read).
- Open for the user (not decided here): which rule blocks a start when only the estimated part does not fit, and whether the pipeline may avoid a copy (move, extract in place, clone).
- This changes the behaviour of the existing import paths too (the limits live in `unpack::extract`): a regression test is part of S4.

## Consequences (good, bad, follow-up work, remaining risks)
- Good: pure Rust, Apache-2.0, upload can be refused at the protocol layer by the library itself, a lazily created session gives a real "nothing runs while off", `list_only` lets us validate before writing anything, and the engine sits behind a port so a fake serves the CI tests.
- Bad: a large dependency tree (tokio, reqwest, TLS, DHT, uTP, UPnP, LSD) in a project that has none of tokio today (read: only `ureq` in the library); build time and binary size will grow (not measured); the sharing switch costs a session restart; a single-maintainer library at major version 9.
- Follow-up: new crate `vuretro-torrent` (adapter, only `src-tauri` depends on it); `architecture.rs` gets two rules (library and runner must not depend on it); `Cargo.toml` features pinned: `default-features = false` plus `disable-upload` plus `rust-tls` (so Ubuntu needs no OpenSSL; confirm it builds on all three, not tried); a `vendor/`-style source record is not needed (a normal crates.io dependency); notices file for UnRAR (separate backlog item).
- Remaining risks: (R1) the upload refusal is read, not run: the S1 test swarm is the proof; (R2) memory and CPU of the engine next to a running emulator are unknown, the runner is a separate process so a crash or load in the app is not in the game's process, but CPU for hashing and the network threads compete on the same machine (opinion); (R3) the 7z dictionary-size question; (R4) a major version bump of librqbit would change the adapter (pin the exact version, `=9.1.0`, and review each upgrade as an ADR note); (R5) firewall prompts when a listener opens (see the report, Q-T11).

## Validation (spike, test, measurement) and results if run
Environment: macOS (Darwin 27.2.0), sources read from crates.io tarballs unpacked into a scratch folder; no build, no run, no network swarm.

| Item | Result |
|---|---|
| librqbit licence | Apache-2.0 (Cargo.toml of librqbit and librqbit-core 9.1.0; upstream LICENSE text) |
| `disable-upload` feature and session flag exist | yes (read) |
| Upload refused at protocol level | yes, by reading `on_download_request`, `should_send_bitfield`, `should_transmit_have`, `task_peer_adder`; not run |
| Metadata served although upload disabled | yes (read) |
| Session can be created with no listener, DHT optional, LSD optional | yes (read in `SessionOptions`, `ListenerOptions`) |
| `list_only` metadata without writing | the option exists (read in `AddTorrentOptions`); its behaviour on a magnet not run |
| Path traversal in torrent | `..`, `/`, `\` in a part refused (read); reserved names, length, case not checked |
| v2 magnet parse / hybrid | parse yes (read); pure v2 download not verified |
| Builds on macOS, Ubuntu, Windows | not tried; crate README offers binaries for OSX and Windows and build-from-source for Linux (doc) |
| Binary size, build time, memory, CPU | not measured |
| `zip` symlink, encrypted, sizes API | exist (read); fixtures not run |
| `sevenz-rust2` symlink handling | none in the crate (read); attribute detection to be tested |
| `unrar` licence | read, text above |

Spike before S1b closes (the Engineer, not before): build `vuretro-torrent` on the three OSes with the chosen features, run the local two-peer swarm with `disable_upload` and read the engine's uploaded counter and an interface counter; measure idle RSS and the size of the app binary with and without the crate. If the upload counter is not 0 the ADR is revisited (conditions below).

## Honesty note (what was compiled from documentation or not run; manual checks still needed)
- Everything about librqbit is from reading its source (two crates, version 9.1.0) and from crates.io and GitHub metadata. Nothing was compiled or run. I did not read the DHT, uTP, LSD, UPnP or tracker crates, so "contacts" are from the options in `session.rs` and the README, not from a network trace.
- libtorrent claims (BSD-3-Clause, maturity, settings to restrict upload) are from my knowledge, not checked in this session, and are labelled opinion. The other Rust crates were only seen in a crates.io search.
- The 7z symlink-attribute layout and the dictionary-size risk are from my knowledge of the format, to be settled by a fixture and a read of the crate.
- Large-game amendment (2026-12-10): no archive or torrent over 1 GiB was looked at; the ratio verdict, estimate factors and hash-time figures are opinion; librqbit's file-handle use, piece buffering and fast-resume were not read; `sevenz-rust2` mid-block stop, zip64 and the free-space, volume and file-system calls on the three OSes were not tried.
- Not legal advice; the UnRAR licence is summarised from its own text.
- Real-OS behaviour (firewall prompts, long paths, case-insensitive disks, removable drives) was not tried.

## Conditions for revisiting
- The local swarm test shows any piece data sent with `disable_upload` on: change engine (option B) or stop (CD-012 Q1 would need the user).
- librqbit becomes unmaintained (no release for 12 months) or a security issue is found and not fixed: option B or E.
- The build on any of the three platforms cannot be made reliable with the pinned features.
- Idle cost or binary growth is more than the budget in the design report.
- The S1b spike shows the engine holds every file open or buffers whole large pieces in a way that breaks the 250,000-file or 32 MiB-piece bounds.
- The user wants rar in the new path (R2) or wants per-file selection or a speed limit (engine supports both, read; scope change only).
