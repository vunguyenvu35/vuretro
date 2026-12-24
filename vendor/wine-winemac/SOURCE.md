# Patched Wine Mac driver (`winemac.so`) for Steam (STEAM-TRAY-1, STEAM-DOCK-2, ADR-012)

`winemac.so` here is Wine's Mac driver (the unix side of `winemac.drv`), built from the
unmodified Wine 10.0 release with two vuretro patches. vuretro writes it into its own
copy of the Sikarugir engine that only Steam uses; the shipped engine is never changed.

Licence: Wine is LGPL-2.1-or-later (GNU Lesser General Public License, version 2.1
or, at your option, any later version). The full text is in `COPYING.LIB`, copied
from the `wine-10.0` source tree. The patches are under the same licence.

## Source

| Item | Value |
|---|---|
| Upstream release | Wine 10.0 |
| Tarball URL | https://dl.winehq.org/wine/source/10.0/wine-10.0.tar.xz |
| Tarball SHA-256 | `c5e0b3f5f7efafb30e9cd4d9c624b85c583171d33549d933cd3402f341ac3601` (also in the FreeBSD and Gentoo ports records) |
| Tarball size | 32,011,244 bytes |
| Patches applied, in this order | 1. `patches/winemac-dock-hidetray.patch`; 2. `patches/winemac-dock-dynamic.patch` (each `patch -p1` in `wine-10.0/`) |

## Files

| File | SHA-256 | What |
|---|---|---|
| `winemac.so` | `84012d6271213eb48478732e34de73732e67bc92141b77c18741ea1749263983` | the r3.1 build, 545,344 bytes, x86_64, signed ad hoc; the bytes embedded in the macOS app |
| `patches/winemac-dock-hidetray.patch` | `26199827df052ebf5d7f86b7c3ed81dad9b4a927587bb692f208266b81ed413e` | the first applied patch (r2): per-exe `HKCU\Software\Wine\AppDefaults\<exe>\Mac Driver` values `ShowInDock` (no Dock icon) and `ShowTrayIcon` (no menu-bar item for that exe's tray icons) |
| `patches/winemac-dock-dynamic.patch` | `dcb9d6dca61c432fb264bc561cff5ab0d26ff9e8eee25a8cb94aaae2350d2784` | the second applied patch (r3.1): the per-exe value `DockWhileWindow` keeps that program in the Dock only while one of its windows is shown or minimized, or the program is hidden |
| `patches/winemac-tray-t1t2.patch` | `08871e38f92bc2bba003c242717503038e78d778d3d0d9ac48c52e8678238fcc` | **not applied, not built, not shipped.** The dropped T1/T2 variant (CD-037), kept for the record; it applies on top of the first patch |
| `build.sh` | see `git log` | the r3.1 build script; vendored with two changes only: the tarball and output folder are arguments, and the work folder is under `$TMPDIR` (nothing is written into the repository) |
| `SHA256SUMS.txt` | — | the spike's checksum list, verbatim; its paths are relative to the spike folder (`out/winemac.so` is this `winemac.so`) |
| `COPYING.LIB` | — | LGPL-2.1 text from `wine-10.0/COPYING.LIB` |

Note on `SHA256SUMS.txt`: its `build.sh` line is the hash of the spike's script before it was
vendored, not of the `build.sh` here. Its `out-*/`, `engine-copy/`, `r1/`, `r2/` and `r3/` lines
name spike files that are not vendored; `out-r2a/winemac.so` is the r2 build that this folder
held before r3.1 (it is in the git history).

The stock `winemac.so` of the Sikarugir engine the patch is paired with has SHA-256
`e55ad44ff97c94921ee52810a817741f35d2b42100a0fd851f92b7f5f21981d9`; the engine archive
pin is `SIKARUGIR_SHA256` in `crates/library/src/adapters/engines.rs`.

## Build host and toolchain (reproducible on this toolchain only)

- Mac: Apple silicon (arm64), macOS 27.2.1 (26B131); the build runs as x86_64 under Rosetta 2.
- Apple clang 21.0.0 (clang-2100.1.1.101), Command Line Tools SDK 26.5 (`LC_BUILD_VERSION` sdk 26.5, minos 10.15).
- GNU bison 3.8.2 (Homebrew, keg-only, `/opt/homebrew/opt/bison/bin`), flex 2.6.4 (Apple flex-35), GNU Make 3.81.
- Two clean runs gave identical bytes (spike r3.1, 2026-12-23).

## Configure settings

Run as `arch -x86_64` with `PKG_CONFIG=false`, `CC`/`OBJC` = `clang -arch x86_64`,
`CFLAGS`/`OBJCFLAGS` = `-O2 -mmacosx-version-min=10.15`, `LDFLAGS=-mmacosx-version-min=10.15`, and:

- `ac_cv_mabi_ms=yes`: Apple clang rejects `-mabi=ms` for Darwin targets and configure
  then refuses a build without MinGW. It only feeds `MSVCRTFLAGS` (PE modules built as
  `.so`), which this target never uses.
- `ac_cv_lib_soname_MoltenVK=libMoltenVK.dylib`: compiles winemac's Vulkan surface code
  as the shipped engine does (it bundles `libMoltenVK.dylib`); nothing is linked.
- `--enable-win64 --without-mingw --without-x` and every optional library off (the full
  list is in `build.sh`).

Only `dlls/winemac.drv/winemac.so` is built. The output then gets the shipped file's
install name and rpath (`install_name_tool -id winemac.so -add_rpath @loader_path/../../`)
and an ad-hoc signature (`codesign -s - -f`).

## Rebuild check (M-01)

Download the tarball (data; verify the SHA above), then run `build.sh` twice and compare:

```sh
./build.sh /path/to/wine-10.0.tar.xz /tmp/out-a && ./build.sh /path/to/wine-10.0.tar.xz /tmp/out-b
cmp /tmp/out-a/winemac.so /tmp/out-b/winemac.so && shasum -a 256 /tmp/out-a/winemac.so   # must equal winemac.so above
```
