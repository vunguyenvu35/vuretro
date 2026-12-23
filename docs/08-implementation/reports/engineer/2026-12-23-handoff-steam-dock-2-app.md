---
id: HANDOFF-STEAM-DOCK-2-APP-r1
status: draft
date: 2026-12-23
author-role: engineer
sources: docs/01-business-analysis/spec/steam-engine-patch.md section 14; docs/03-design/STEAM-TRAY-1/tech-design.md section 16
links: STEAM-DOCK-2; STEAM-TRAY-1; ADR-012
---
Role: engineer

# WIP: handoff, STEAM-DOCK-2 app side (not finished, work held on 2026-12-23)

The code is complete at `093a894`; this report is not. Still to write: the results and limits sections.

## The driver swap (r3.1), rehearsed in a scratch extract only

One commit, only after the trial of r3.1. Files:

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
