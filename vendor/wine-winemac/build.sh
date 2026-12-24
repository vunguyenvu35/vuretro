#!/bin/sh
# Reproducible build of winemac.so (x86_64) from the wine-10.0 release tarball,
# with or without the vuretro patches (ADR-012 spike).
#
#   ./build.sh [--unpatched] TARBALL OUTDIR
#
#   TARBALL: the downloaded wine-10.0.tar.xz (data; its SHA-256 is checked first).
#   OUTDIR:  where winemac.so is written; keep it outside the repository.
#
# Needs: Apple clang with the macOS SDK, Rosetta 2, flex, GNU make 3.81+,
# bison >= 3 (keg-only Homebrew bison at /opt/homebrew/opt/bison/bin).
# Writes only to OUTDIR and to a fixed work folder under $TMPDIR
# (vuretro-winemac-build); nothing in the repository. Never touches any installed
# Wine engine. Vendored from the ADR-012 spike r3.1 (STEAM-TRAY-1, STEAM-DOCK-2); only the
# argument handling and the work folder changed, the build steps are the same.
set -eu

HERE=$(cd "$(dirname "$0")" && pwd)
TARBALL_SHA256=c5e0b3f5f7efafb30e9cd4d9c624b85c583171d33549d933cd3402f341ac3601
# r2 (2026-12-23): D1 + P-a2. The T1/T2 variant (patches/winemac-tray-t1t2.patch) is not applied.
# r3.1 (2026-12-23): DockWhileWindow, on top of r2. A list in this order, not a glob.
PATCHES="winemac-dock-hidetray.patch winemac-dock-dynamic.patch"
BISON_DIR=/opt/homebrew/opt/bison/bin

PATCHED=1
if [ "${1:-}" = "--unpatched" ]; then PATCHED=0; shift; fi
if [ $# -ne 2 ]; then echo "usage: $0 [--unpatched] TARBALL OUTDIR" >&2; exit 2; fi
TARBALL=$(cd "$(dirname "$1")" && pwd)/$(basename "$1")
mkdir -p "$2"
OUT=$(cd "$2" && pwd)

# 1. Verify the source.
echo "$TARBALL_SHA256  $TARBALL" | shasum -a 256 -c -

# 2. Fresh tree at a fixed path (fixed relative paths keep the output identical).
WORK="${TMPDIR:-/tmp}/vuretro-winemac-build"
rm -rf "${WORK:?}"
mkdir -p "$WORK/src" "$WORK/build"
tar -xJf "$TARBALL" -C "$WORK/src"
if [ "$PATCHED" = 1 ]; then
    for P in $PATCHES; do
        patch -p1 -d "$WORK/src/wine-10.0" < "$HERE/patches/$P"
    done
fi

# 3. Configure x86_64 under Rosetta, no PE cross-compiler, no optional libraries.
#    - ac_cv_mabi_ms=yes: Apple clang rejects -mabi=ms for Darwin targets, and
#      configure then refuses a build without MinGW. The flag only goes into
#      MSVCRTFLAGS (PE modules built as .so), which this target never uses.
#    - ac_cv_lib_soname_MoltenVK: compiles winemac's Vulkan surface code as the
#      shipped engine does (it bundles libMoltenVK.dylib); nothing is linked.
cd "$WORK/build"
arch -x86_64 env PATH="$BISON_DIR:$PATH" PKG_CONFIG=false \
    CC="clang -arch x86_64" OBJC="clang -arch x86_64" \
    CFLAGS="-O2 -mmacosx-version-min=10.15" OBJCFLAGS="-O2 -mmacosx-version-min=10.15" \
    LDFLAGS="-mmacosx-version-min=10.15" \
    ac_cv_lib_soname_MoltenVK=libMoltenVK.dylib ac_cv_mabi_ms=yes \
    ../src/wine-10.0/configure --enable-win64 --without-mingw --without-x \
    --without-freetype --without-gnutls --without-sdl --without-gstreamer --without-opencl \
    --without-cups --without-sane --without-usb --without-capi --without-pcap --without-krb5 \
    --without-netapi --without-gphoto --without-inotify --without-ffmpeg --without-dbus \
    --without-fontconfig --without-gssapi --without-pcsclite --without-pulse --without-alsa \
    --without-oss --without-udev --without-unwind --without-v4l2 --without-wayland \
    --without-osmesa > "$WORK/configure.log" 2>&1

# 4. Build only the unix side of the Mac driver (pulls in tools/, ntdll.so, win32u.so).
arch -x86_64 env PATH="$BISON_DIR:$PATH" make -j8 dlls/winemac.drv/winemac.so > "$WORK/make.log" 2>&1

# 5. Match the shipped file's install name and rpaths, then sign ad hoc like it.
mkdir -p "$OUT"
cp dlls/winemac.drv/winemac.so "$OUT/winemac.so"
install_name_tool -id winemac.so -add_rpath @loader_path/../../ "$OUT/winemac.so" 2>/dev/null
codesign -s - -f "$OUT/winemac.so"
shasum -a 256 "$OUT/winemac.so"
