---
id: HANDOFF-STEAM-DOCK-2-APP-r1
status: draft
date: 2026-12-23
author-role: engineer
sources: docs/01-business-analysis/spec/steam-engine-patch.md section 14; docs/03-design/STEAM-TRAY-1/tech-design.md section 16
links: STEAM-DOCK-2; STEAM-TRAY-1; ADR-012
---
Role: engineer

# Handoff: STEAM-DOCK-2, app side, r1

- Branch: `feature/STEAM-TRAY-1`. Code head: `093a894`; this report is on top of it (docs only). Environment: one Mac, macOS arm64.
- Clean handoff (PRO-34): the worktree is clean except the BA's open edit of `docs/01-business-analysis/spec/steam-engine-patch.md`, which is not mine. The scoped tests ran on a clean `git archive` extract of `4d38f95`: green. `093a894` merges a later `main` on top; `git diff 4d38f95 093a894 -- crates src-tauri vendor` is empty, so the tests were not run again.
- Not a PASS. The driver swap is not in this handoff.

## 1. Done

| Commit | What |
|---|---|
| `352d16d`, `093a894` | `main` merged in, up to `0952f42`; conflicts in the changelog and SECURITY-PRIVACY |
| `f5ba3ea` | tests first; they did not compile before the code |
| `f27e389` | the code, and the third value in SECURITY-PRIVACY |
| `4d38f95` | the changelog entry for Open Steam |

- **The value (REQ-STEAMPATCH-29, AC-12 to AC-15).** `DockWhileWindow` = `y` is written for `steamwebhelper.exe`, in the Steam prefix only, before every cold start and not on a hand-off. A failed write is one line in `steam.log`; Steam still starts. No `ShowInDock` is written for the helper. The r2 driver ignores the value.
- **Open Steam (REQ-STEAMPATCH-24, K24).** vuretro yields the front before it opens Steam, then renews the yield every 0.5 s for at most a minute. It stops when vuretro is no longer in front, or when macOS has no yield. Play's renewal (`raise_wine_game`) was not reused: it also activates and moves the window. Play is unchanged.

## 2. How to check

```sh
cargo fmt --all --check && (cd src-tauri && cargo fmt --check)
cargo clippy -p vuretro-library -p vuretro-runner --all-targets -- -D warnings
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
cargo test -p vuretro-library
cargo test --manifest-path src-tauri/Cargo.toml
```

Use the `CARGO_TARGET_DIR` and `CXXFLAGS` prefix of process.md (PRO-32).

## 3. Self-check results (not a PASS confirmation)

| Check | Result |
|---|---|
| fmt, root and src-tauri (extract) | clean |
| library tests (extract) | 675 passed, 0 failed, 23 ignored |
| src-tauri tests (extract) | 34 passed, 0 failed |
| clippy: library, runner, src-tauri (worktree) | clean |
| runner tests | not run: its code and the API it uses did not change |
| UI tests | not run: no UI file changed here; those in the diff come from `main` |
| docs-linkcheck at `4d38f95` | 142 problems, none in CHANGELOG or SECURITY-PRIVACY; not compared with `main` |

## 4. Tests that changed, and departures from the design

- Tests that listed two values now list three (tech design 16.2). U-03 skips the new value, which the r2 patch does not read; U-27 covers it after the swap.
- U-27 and U-28 are `#[ignore]`d so that the branch stays green until the swap. The design had them red. Run by name, both fail today, as intended.
- U-29 passed from the start: it is a regression pin, as the design says.
- Tech design 16.1 says nothing in `src-tauri` changes; K24 does change it (`front.rs`, `commands/steam.rs`).

## 5. Not verified, limits

- Nothing ran with Wine, Steam or the app: the value in a real registry, Steam in front and its keys are not tried (AC-A6). The call from `open_steam` to the tested steps was checked by reading.
- If another Steam window (for example its updater) takes the front first, the renewal ends, and a later sign-in window could open behind vuretro.
- Out of scope, by reading: first-time setup and "Uninstall in Steam" also open Steam, without a yield.

## 6. The driver swap (r3.1), rehearsed in a scratch extract only

The 178 Steam and engine tests of the library passed there, with U-27 and U-28 running; nothing else was run on it. One commit, only after the trial of r3.1. Files:

1. `vendor/wine-winemac/winemac.so`: the r3.1 build, SHA-256 `84012d6271213eb48478732e34de73732e67bc92141b77c18741ea1749263983`, 545,344 bytes.
2. `vendor/wine-winemac/patches/winemac-dock-dynamic.patch`: new, SHA-256 `dcb9d6dca61c432fb264bc561cff5ab0d26ff9e8eee25a8cb94aaae2350d2784`.
3. `vendor/wine-winemac/build.sh`, `crates/library/src/adapters/engines.rs` (`STEAM_WINEMAC` and test U-01) and `steam/tests.rs`: the diff below. It also removes the `#[ignore]` lines of U-27 and U-28.
4. `vendor/wine-winemac/SOURCE.md` (both patches and their SHAs, r3.1 SHA and size, the "one vuretro patch" and "r2 build" wording) and `SHA256SUMS.txt`.
5. `THIRD-PARTY-NOTICES.md` line 19, the `winemac.so` row of `docs/02-architecture/SECURITY-PRIVACY.md`, `docs/09-user-guide/PC-INSTALL.md` ("It stays until Steam quits, even after you close the window") and the Steam entry in `CHANGELOG.md`.

Sources of 1 and 2: `out/` and `patches/` of the backup folder `wine-spike-r31-20261223-backup`, in the main checkout's git-ignored cargo target folder.

```diff
--- a/vendor/wine-winemac/build.sh
+++ b/vendor/wine-winemac/build.sh
@@ -18,7 +18,7 @@
 HERE=$(cd "$(dirname "$0")" && pwd)
 TARBALL_SHA256=c5e0b3f5f7efafb30e9cd4d9c624b85c583171d33549d933cd3402f341ac3601
 # r2 (2026-12-23): D1 + P-a2. The T1/T2 variant (patches/winemac-tray-t1t2.patch) is not applied.
-PATCH="$HERE/patches/winemac-dock-hidetray.patch"
+PATCHES="winemac-dock-hidetray.patch winemac-dock-dynamic.patch"
 BISON_DIR=/opt/homebrew/opt/bison/bin
 
 PATCHED=1
@@ -37,7 +37,9 @@
 mkdir -p "$WORK/src" "$WORK/build"
 tar -xJf "$TARBALL" -C "$WORK/src"
 if [ "$PATCHED" = 1 ]; then
-    patch -p1 -d "$WORK/src/wine-10.0" < "$PATCH"
+    for P in $PATCHES; do
+        patch -p1 -d "$WORK/src/wine-10.0" < "$HERE/patches/$P"
+    done
 fi
 
 # 3. Configure x86_64 under Rosetta, no PE cross-compiler, no optional libraries.
--- a/crates/library/src/adapters/engines.rs
+++ b/crates/library/src/adapters/engines.rs
@@ -52,8 +52,8 @@
 pub const STEAM_WINEMAC: Option<WinemacPairing> = Some(WinemacPairing {
     engine_sha256: "c6a6d9ca1a697af5e91858c81e267e87cc90097873feabce603e2e64f42fadde",
     stock_winemac_sha256: "e55ad44ff97c94921ee52810a817741f35d2b42100a0fd851f92b7f5f21981d9",
-    patched_sha256: "09d3028268fe65ca87c713f318362f77f32504ed9d74f794feb6311b0403a404",
-    patched_bytes: 535_008,
+    patched_sha256: "84012d6271213eb48478732e34de73732e67bc92141b77c18741ea1749263983",
+    patched_bytes: 545_344,
     rel_path: "wswine.bundle/lib/wine/x86_64-unix/winemac.so",
 });
 
@@ -738,14 +738,13 @@
         assert_eq!(PATCHED_WINEMAC.len() as u64, p.patched_bytes);
         assert_eq!(
             p.patched_sha256,
-            "09d3028268fe65ca87c713f318362f77f32504ed9d74f794feb6311b0403a404"
+            "84012d6271213eb48478732e34de73732e67bc92141b77c18741ea1749263983"
         );
-        assert_eq!(p.patched_bytes, 535_008);
+        assert_eq!(p.patched_bytes, 545_344);
     }
 
     // STEAM-DOCK-2 U-28 (AC-16): red until the swap commit
     #[test]
-    #[ignore = "STEAM-DOCK-2: remove this line in the commit that swaps the Mac driver build"]
     fn the_embedded_winemac_is_not_the_r2_build() {
         let p = STEAM_WINEMAC.expect("a patched build for this pin");
         assert!(!p.patched_sha256.starts_with("09d3028268fe"));
--- a/crates/library/src/adapters/steam/tests.rs
+++ b/crates/library/src/adapters/steam/tests.rs
@@ -2321,7 +2321,6 @@
 
 // U-27 (AC-16): red until the swap commit vendors the second patch and its build
 #[test]
-#[ignore = "STEAM-DOCK-2: remove this line in the commit that swaps the Mac driver build"]
 fn the_vendored_patch_series_and_source_record_match_the_app() {
     let vendor = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../vendor/wine-winemac");
     let read = |p: &str| std::fs::read_to_string(vendor.join(p)).unwrap();
```
