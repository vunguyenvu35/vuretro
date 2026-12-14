Role: engineer

# Handoff: BlazBlue-Centralfiction-AnkerGames.zip cannot be unpacked (r1, investigation, fix blocked)

## Root cause
- The zip (17.4 GB, Zip64, 18773 entries, no password, no split parts, no nested archives) holds `BlazBlue Centralfiction/BBCF.exe` + data (an already-installed game folder, plus a `.url` file). Entries: 13869 stored, 1 deflated, **4903 zstd (zip method 93)**.
- `crates/library/Cargo.toml:36`: `zip = { version = "9", default-features = false, features = ["deflate"] }`. Without the `zstd` feature the zip crate cannot read method 93. `unpack::extract` (`crates/library/src/unpack.rs`, called by `wine_installer::unpack_into_game`) fails at the first zstd entry: `cannot unpack it: compression method not supported: 93`.
- Not a recipe problem: `pc_games.json` has no BlazBlue entry, and none is needed to unpack.

## Test first (committed, currently FAILING by design)
`unpack::tests::a_zip_with_zstd_entries_unpacks` (hand-built one-entry zstd zip, no new dependency). Output: `a zstd entry (zip method 93) must unpack: "cannot unpack it: compression method not supported: 93"`.
```
cd .claude/worktrees/eng-blazblue
export CXXFLAGS="-isystem $(xcrun --show-sdk-path)/usr/include/c++/v1"
cargo test --offline -p vuretro-library --lib a_zip_with_zstd
```

## Fix not made: needs the TA (through the PM)
Smallest fix is enabling the zip crate feature `zstd` (or `zstd-rs`, pure Rust) in `crates/library/Cargo.toml`. That is a dependency change (new `zstd`/`zstd-sys` crates, not in Cargo.lock or the local cargo cache, needs network; C build vs pure-Rust choice, binary size, licence check). Per my rules I stop and raise it. Not asked/decided: nothing else changed.

## Related risks for the TA (not fixed)
- Extraction of a 17 GB archive: needs ~17.6 GB free in the game folder, no free-space pre-check seen, and it is copied byte by byte (a long wait, "a minute or two" in the log text is wrong for this size).

## Checked / not checked
- Run: `zipinfo`/`unzip -l`-style read-only listing of the real archive (nothing extracted); the failing unit test above; `cargo fmt --all`.
- Not run: clippy, other crates, `cargo check src-tauri` (code unchanged apart from a test). Not installed in the real app, not run under Wine, no real game launched, the 17 GB archive was not unpacked, and the real zstd entries were not decoded (the test uses a synthetic method-93 entry).
