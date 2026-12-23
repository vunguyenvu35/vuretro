---
id: PM-PLAN-WINE-SPIKE-TOOLCHAIN
status: approved 2026-12-23 (section 3a and 3b done; 3c not approved, not installed)
date: 2026-12-23
author-role: pm
sources: >
  the stakeholder 2026-12-23 "theo khuyến nghị, cài bison, tải wine-10.0, duyệt PLAY-LOCK-01" (approval of 3a and 3b);
  the stakeholder 2026-12-23 "theo khuyến nghị, bắt đầu thử bản vá Wine ngay" (relayed by the main session; CD-035 option A);
  docs/02-architecture/adr/ADR-012-patched-winemac-for-steam-dock-and-tray.md;
  docs/01-business-analysis/reports/domain-expert/2026-12-23-steam-dock-and-tray-fix-paths.md;
  read-only inspection on this Mac 2026-12-23 (file, otool, codesign, shasum, xcode-select, clang, brew, df);
  process.md PRO-22 (only the PM installs or changes environment tools, commands logged)
links: STEAM-TRAY-1; CD-035; ADR-012
---
Role: pm

# Plan: toolchain for the ADR-012 spike (build only `winemac.so` from wine-10.0, x86_64)

Approved by the stakeholder 2026-12-23. Done: 3a (bison) and 3b (download, verification, unpack); log in section 9. Not done: configure, make or any program from the source (the Engineer builds next); 3c (not approved).

## 1. Target: what the shipped engine's `winemac.so` is (read-only inspection)

File: `~/Library/Application Support/dev.vuvn.vuretro/native/engines/sikarugir-10.0/wswine.bundle/lib/wine/x86_64-unix/winemac.so`, engine `version` = "wine sikarugir 10.0 (revision 3)".

| Property | Value |
|---|---|
| Arch | Mach-O 64-bit dylib, x86_64 only (runs under Rosetta) |
| Min macOS / SDK | `LC_BUILD_VERSION` minos 10.15, sdk 26.2 (same minos as `ntdll.so`) |
| Size, SHA-256 | 490,176 bytes, `e55ad44ff97c94921ee52810a817741f35d2b42100a0fd851f92b7f5f21981d9` |
| Signature | ad-hoc, no hardened runtime |
| rpaths | `@loader_path/`, `@loader_path/../../` |
| Linked | `@rpath/ntdll.so`, `@rpath/win32u.so`; system frameworks only (AppKit, Carbon, CoreVideo, Foundation, IOKit, OpenGL, QuartzCore, Security, Metal, CoreFoundation, CoreGraphics, CoreServices), libSystem, libobjc. **No third-party library** (no freetype, gnutls, MoltenVK) |

Consequence: the build needs only a C/Objective-C compiler for x86_64 with a macOS SDK, Wine's own headers and build tools, and `ntdll.so`/`win32u.so` to link against. No x86_64 Homebrew and no third-party x86_64 library is needed.

## 2. What this Mac already has (read-only checks)

| Need | Present | Verdict |
|---|---|---|
| Compiler | CLT at `/Library/Developer/CommandLineTools`, Apple clang 21.0.0 (arm64 host) | OK. Proved: `clang -arch x86_64 -mmacosx-version-min=10.15` builds a C executable and an Objective-C object that uses AppKit (test files in scratch, deleted) |
| macOS SDK | MacOSX26.5.sdk (default), also 10.15, 11.1, 12.1, 15.4 | OK. Build with the default SDK and `-mmacosx-version-min=10.15` to match the shipped minos. The broken-CLT `CXXFLAGS` workaround (AGENT.md) concerns C++ only; `winemac.so` is C and Objective-C |
| Rosetta 2 | running (`arch -x86_64 /usr/bin/true` succeeds) | OK. Lets configure run its x86_64 test programs and Wine's build tools without a cross-compile setup |
| bison | `/usr/bin/bison` 2.3 (Apple) | **Too old.** Wine's configure requires bison 3.0 or newer (it builds widl/wrc/wpp grammars) |
| flex | `/usr/bin/flex` 2.6.4 | OK |
| make | `/usr/bin/make` GNU Make 3.81 | Expected OK (risk R3) |
| pkg-config | `/opt/homebrew/bin/pkg-config` (pkgconf 3.0.11, arm64) | Present; will be **disabled** for the build (`PKG_CONFIG=false`) so configure does not pick up arm64 libraries |
| autoconf | 2.73 | Not needed (the release tarball ships `configure`) |
| xz, shasum | `/opt/homebrew/bin/xz`, `/usr/bin/shasum` | OK, for unpacking and verifying the tarball |
| gpg | not installed | Not needed if the tarball is verified by independent checksums (section 4) |
| Homebrew | arm64 at `/opt/homebrew`; no x86_64 Homebrew in `/usr/local` | arm64 is enough: bison is a build-host tool and only emits C source |
| Disk | 360 GiB free on the data volume | OK |

## 3. Missing: what to install (for the stakeholder's approval)

### 3a. Required

| Package | Source | Download / disk (approx.) | Install command | Remove |
|---|---|---|---|---|
| bison 3.8.2 | Homebrew formula `bison` (bottle, arm64, keg-only, no dependencies) | about 3 MB / about 10 MB | `HOMEBREW_NO_AUTO_UPDATE=1 HOMEBREW_NO_INSTALL_UPGRADE=1 brew install bison` | `brew uninstall bison` |

- Keg-only: it is **not** linked into `/opt/homebrew/bin`, so `/usr/bin/bison` stays the default for every other program. The build uses it only through `PATH=/opt/homebrew/opt/bison/bin:$PATH` on the build command line.
- The two environment variables stop Homebrew from updating itself or upgrading other installed formulae during the install.

### 3b. Data download (not an install; no program from it is run except Wine's own `configure`/`make` in scratch)

| Item | Source | Size (approx.) |
|---|---|---|
| `wine-10.0.tar.xz` and `wine-10.0.tar.xz.sign` | `https://dl.winehq.org/wine/source/10.0/` | about 30 MB download, about 0.5 GB unpacked, about 0.3 GB of build output for this target |

The folder already in scratch (`/private/tmp/claude-501/s/037950122213/scratchpad/wine-src`) holds only the 38 files of `dlls/winemac.drv` (no tarball, no `include/`, no `configure`), so it cannot be checked against a tarball hash and cannot be built alone. A fresh, verified download is needed.

### 3c. Conditional (only if risk R1 happens; asked again separately before any install)

| Package | Source | Download / disk (approx.) | Install command | Remove |
|---|---|---|---|---|
| mingw-w64 | Homebrew formula `mingw-w64` | about 150 MB / about 1 GB | `HOMEBREW_NO_AUTO_UPDATE=1 HOMEBREW_NO_INSTALL_UPGRADE=1 brew install mingw-w64` | `brew uninstall mingw-w64` |
| GNU make 4.x | Homebrew formula `make` (installs as `gmake`) | about 0.5 MB / about 2 MB | same pattern, `brew install make` | `brew uninstall make` |

Not proposed: x86_64 Homebrew under Rosetta, gnupg (pulls about ten formulae), freetype/gnutls/SDL headers for x86_64 (the target links none of them), full Xcode.

## 4. Verifying the source

- WineHQ publishes a GPG signature (`.sign`), not a SHA-256 file, for each tarball. gpg is not installed and is not proposed.
- Plan: compute SHA-256 and SHA-512 of the downloaded `wine-10.0.tar.xz` and accept it only if it matches the checksums for `wine-10.0.tar.xz` published by **two independent distributions** (for example the Arch Linux `wine` PKGBUILD history and the Gentoo `app-emulation/wine-vanilla` Manifest). Both values and their URLs are recorded in the spike report.
- Cross-check: the 38 `dlls/winemac.drv` files in the tarball are compared byte for byte (`diff -r`) with the scratch copy.
- If the checksums disagree or cannot be found: stop and report; no build.

## 5. Build steps (after approval; all in scratch)

Build folder: `/private/tmp/claude-501/s/037950122213/scratchpad/wine-spike/` with `src/` (unpacked tarball, untrusted data until verified) and `build/` (out-of-tree build). Nothing is written elsewhere.

1. `mkdir` the folders; download into `wine-spike/dl/`; verify (section 4); unpack into `src/`.
2. Before configuring, read `src/configure.ac` (grep `with_mingw`) to confirm a build without a PE cross-compiler is still accepted in 10.0 (risk R1).
3. Configure out of tree, whole run as x86_64 under Rosetta, no optional libraries:
   `cd build && arch -x86_64 env PATH=/opt/homebrew/opt/bison/bin:$PATH PKG_CONFIG=false CC="clang -arch x86_64" OBJC="clang -arch x86_64" CFLAGS="-O2 -mmacosx-version-min=10.15" LDFLAGS="-mmacosx-version-min=10.15" ../src/configure --enable-win64 --without-mingw --without-x --without-freetype --without-gnutls --without-sdl --without-gstreamer --without-vulkan --without-opencl --without-cups --without-sane --without-usb --without-capi --without-pcap --without-krb5 --without-netapi --without-gphoto --without-inotify`
   (the exact `--without-*` list is adjusted to what 10.0's `configure --help` offers).
4. Build only the target and what it depends on: `arch -x86_64 make -j8 dlls/winemac.drv/winemac.so` (brings in `tools/` and the unix `ntdll.so`/`win32u.so` it links against; no PE side).
5. Baseline first (no patch): compare the result with the shipped file (`otool -L`, `otool -l` minos, exported/imported symbols with `nm -gU`/`nm -u`). Only then apply the vuretro patch (written by the Engineer to ADR-012) and rebuild.
6. Sign the output ad-hoc in scratch (`codesign -s - <file>`), as the shipped one is.
7. ABI check against Sikarugir: list the symbols the new `winemac.so` imports from `ntdll.so`/`win32u.so` (`nm -u`) and confirm each is exported by the **shipped** engine's `ntdll.so`/`win32u.so` (`nm -gU`, read-only on the engine files).

Out of this plan (each needs its own go from the main session): placing the built `winemac.so` into a **copy** of the engine (in scratch) and running Steam on it; any change to vuretro code (ADR-012 is still Proposed).

## 6. What is not touched

- The user's engines (`~/Library/Application Support/dev.vuvn.vuretro/native/engines/`): read only (`file`, `otool`, `nm`, `shasum`, `codesign -d`); never written, never copied over.
- Wine prefixes, Steam's prefix, the app's data and settings, the repository (except this report): not touched.
- Global PATH, `/opt/homebrew/bin` links, `/usr/bin` tools: unchanged (bison is keg-only).

## 7. Rollback

1. `brew uninstall bison` (and `mingw-w64` / `make` if 3c was ever approved and installed).
2. Delete the build folder with a guarded path: `rm -rf "${SPIKE:?}"` with `SPIKE=/private/tmp/claude-501/s/037950122213/scratchpad/wine-spike` (scratch is also cleared by a reboot).
3. Nothing else to undo: no engine, prefix, app data or system setting was changed.

## 8. Risks and what was not verified

| ID | Risk | If it happens |
|---|---|---|
| R1 | Wine 10.0's configure may no longer accept `--without-mingw` (PE-less builds); not checked, because the full source is not here | Stop and report before any further step; then ask to install mingw-w64 (3c) so configure passes (the PE side is still not built: only the `winemac.so` target is made) |
| R2 | The built `winemac.so` may not match Sikarugir's patched `win32u.so`/`ntdll.so` ABI | Step 5.7 shows missing symbols before anything runs; spike exit criterion in ADR-012 |
| R3 | GNU Make 3.81 may be too old for Wine's generated Makefile | Ask to install `make` (3c) |
| R4 | Homebrew's bottle sizes are estimates, not measured (`brew fetch` was not run, as it downloads) | Real sizes are logged at install |
| R5 | The tarball size and unpacked size are estimates | Logged at download |

Not verified: that configure and make succeed on this Mac; the exact Sikarugir build flags (only minos 10.15 and SDK 26.2 are known); anything on a second Mac.

## 9. Install log (PRO-22)

| Time (UTC) | Command | Result |
|---|---|---|
| 2026-12-23 11:10 | `brew deps bison` (read-only check before install) | no dependencies |
| 2026-12-23 11:10 | `HOMEBREW_NO_AUTO_UPDATE=1 HOMEBREW_NO_INSTALL_UPGRADE=1 brew install bison` | bison 3.8.2 bottle (`arm64_golden_gate`) poured to `/opt/homebrew/Cellar/bison/3.8.2`: 100 files, 3.9 MB; keg-only, not linked (`/opt/homebrew/bin/bison` absent, `which bison` = `/usr/bin/bison`); nothing else installed or upgraded. `/opt/homebrew/opt/bison/bin/bison --version`: GNU Bison 3.8.2 |
| 2026-12-23 11:10 | `curl -fsSLO https://dl.winehq.org/wine/source/10.0/wine-10.0.tar.xz` and `.sign`, into `wine-spike/dl/` (new empty folder) | tarball 32,011,244 bytes; `.sign` 833 bytes (PGP signature, not checked: no gpg) |
| 2026-12-23 | `shasum -a 256` / `-a 512` | SHA-256 `c5e0b3f5f7efafb30e9cd4d9c624b85c583171d33549d933cd3402f341ac3601`; SHA-512 `effb41c5641993e2e52eaa825cc19b7d9846e084992c5a5b066ead2339b24384d320898a9cee347a9a87106bcb3b0f54c8cd2c8d4de3a887a658052ddd5168d6` |
| 2026-12-23 | Reference 1: FreeBSD ports `emulators/wine/distinfo` at commit `f1a878b718dd17c31a60db0cedbe17f5736052e6` ("Update to Wine 10.0"), `https://raw.githubusercontent.com/freebsd/freebsd-ports/f1a878b718dd17c31a60db0cedbe17f5736052e6/emulators/wine/distinfo` | SHA-256 and SIZE 32011244: **match** |
| 2026-12-23 | Reference 2: Gentoo `app-emulation/wine-vanilla/Manifest`, `https://raw.githubusercontent.com/gentoo/gentoo/master/app-emulation/wine-vanilla/Manifest` (gitweb.gentoo.org answered 502) | SHA-512 and size 32011244: **match** |
| 2026-12-23 | `tar -tJf` (listing: 11,743 entries, none absolute or with `..`, all under `wine-10.0/`), then `tar -xJf ... -C wine-spike/src` | 318 MB unpacked |
| 2026-12-23 | `diff -r` scratch `wine-src/` vs `src/wine-10.0/dlls/winemac.drv/` | all 36 source files identical; the scratch copy's 2 extra files are `list.txt` (a file listing) and `wine_info.plist.in`, which is byte-identical to the tarball's `loader/wine_info.plist.in` |

Not run: configure, make, or any program from the source. Fedora's and Arch's records were not used (Fedora's current `sources` lists 11.0 only).
