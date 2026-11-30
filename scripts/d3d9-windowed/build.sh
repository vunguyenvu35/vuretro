#!/bin/sh
# Build d3d9.dll (32-bit Windows) from d3d9.c on macOS: brew install mingw-w64
set -eu
cd "$(dirname "$0")"
i686-w64-mingw32-gcc -shared -O2 -s -static-libgcc -Wl,--kill-at -Wall -o d3d9.dll d3d9.c
echo "built $(pwd)/d3d9.dll"
