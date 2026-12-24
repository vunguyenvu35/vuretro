# Third-party notices

> Status: draft, needs stakeholder approval. This is an inventory made from manifests and lockfiles, not legal advice and not a complete compilation of licence texts (see "What this file is not").

vuretro is licensed under MIT (decision CD-022; see [LICENSE](LICENSE)). It uses the software below. Licences are copied from each package's own metadata (`license` field of its `Cargo.toml`, `license` field of the npm lockfile entry); where that could not be read, the licence is marked **unknown** and was not guessed. Dated 2026-12-15, versions from `Cargo.lock`, `src-tauri/Cargo.lock` and `package-lock.json` at that date.

## What this file is not

- It does not reproduce licence texts or copyright lines. Licences that require the notice to travel with binaries (BSD-2/3-Clause, Apache-2.0, MIT, Zlib, Unicode-3.0, OFL-1.1, MPL-2.0, ISC) are named here, but the full texts and per-crate copyright lines still have to be collected (open item DOC-16.9a below; backlog LIC-NOTICES).
- It does not say which crates end up in a given packaged binary: the lockfiles also list build-time and other-platform crates (for example `windows-*` and `webkit2gtk`, which a macOS build does not link).
- Licences of the downloaded components (section 4) are taken from comments in the code or are marked as not recorded; none was checked against the upstream release, except cabextract, whose wording was read from the source tarball (2026-12-15).

## 1. Project and vendored code

| Component | Version | Licence | Source | Note |
|---|---|---|---|---|
| vuretro (all workspace crates: `vuretro-core`, `-library`, `-runner`, `-settings`, `-controls`, `-play`, `-procon`, `-test-core`, `libretro-sys`, `vuretro-app`) | 0.1.7 | MIT | this repository ([LICENSE](LICENSE)) | CD-022 |
| minifb (vendored, patched) | 0.27.0 | MIT OR Apache-2.0 | `vendor/minifb/` (crates.io release of emoon/rust_minifb; licences in `vendor/minifb/LICENSE`, `LICENSE-MIT`, `LICENSE-APACHE`) | one change in `src/native/macosx/MacMiniFB.m`, see `vendor/minifb/VURETRO-PATCH.md`; wired by `[patch.crates-io]` in `Cargo.toml:16`. The only vendored crate (`vendor/` also holds the Wine Mac driver below). |
| Wine Mac driver `winemac.so` (vendored binary, **modified by vuretro**) | Wine 10.0, built 2026-12-23; binary SHA-256 `84012d627121…3983` (545,344 bytes, x86_64) | LGPL-2.1-or-later (text in `vendor/wine-winemac/COPYING.LIB`, from the `wine-10.0` tree) | `vendor/wine-winemac/`: the binary, the patches `patches/winemac-dock-hidetray.patch` and `patches/winemac-dock-dynamic.patch` (applied in this order), `build.sh` and `SOURCE.md` (base, hashes, toolchain, rebuild check). Base source: the unmodified release tarball `https://dl.winehq.org/wine/source/10.0/wine-10.0.tar.xz`, SHA-256 `c5e0b3f5…3601` (full value in `SOURCE.md`) | Notice of change (LGPL §2(a)): vuretro modified `dlls/winemac.drv/{cocoa_app.h,cocoa_app.m,cocoa_window.h,cocoa_window.m,macdrv_cocoa.h,macdrv_main.c,systray.c}` on 2026-12-23 so that per-program Mac Driver values can hide a program's Dock icon and menu-bar icons, or keep a program in the Dock only while it has a window; vuretro uses it to show Steam with one Dock icon, only while a Steam window is shown or minimized or Steam is hidden, and no menu-bar icon (STEAM-TRAY-1, STEAM-DOCK-2, ADR-012, CD-038, CD-041). Embedded in the macOS app and written only into vuretro's own copy of the Sikarugir engine that Steam uses; Wine loads it, vuretro code never links or calls it. Source offer: the patches, build script and licence text are in this repository next to the binary; the `wine-10.0` tarball is referenced above and is to be mirrored as an asset of the first app release that ships this file (a release act, not done yet). The variant `patches/winemac-tray-t1t2.patch` is kept for the record and is not applied, built or shipped. |

## 2. Rust crates from crates.io

Both lockfiles together hold 678 distinct `name version` pairs from the crates.io registry (412 in the root workspace `Cargo.lock`, 545 in `src-tauri/Cargo.lock`, overlapping), plus the workspace's own crates and the vendored minifb above. Dev-dependencies and build dependencies are included (the lockfile does not separate them).

- Licence column = the `license` field of the crate's `Cargo.toml` (some crates write the old `A/B` form for `A OR B`; copied as written). Groups are sorted by size.
- Marker `[R]` = only in the root workspace lockfile, `[T]` = only in `src-tauri/Cargo.lock`; no marker = in both.
- **78 crates have an unknown licence here.** Their sources were not in the local cargo cache (`~/.cargo/registry`, offline), almost all being Windows, Linux or Android only dependencies of the Tauri app. `cargo metadata --offline` could not read `src-tauri` for the same reason. They need a metadata run with network access (DOC-16.9b). Nothing was assumed from other versions of the same crate.

Licences that need attention beyond the permissive default:

- `MPL-2.0` (5 crates): file-level copyleft on those crates' own files; no vuretro code is mixed into them.
- `MIT OR Apache-2.0 OR LGPL-2.1-or-later` (2 crates): the licence offered is a choice; the permissive options apply.
- `CDLA-Permissive-2.0` (1 crate): data licence of a root-certificate bundle.
- `unrar` / `unrar_sys` are declared `MIT OR Apache-2.0` but compile the UnRAR C++ source, which has its own licence: see section 5.

#### MIT OR Apache-2.0 (268)

ahash 0.8.12 [R], android-activity 0.6.1 [R], anstream 1.0.0 [R], anstyle 1.0.14 [R], anstyle-parse 1.0.0 [R], anstyle-query 1.1.5 [R], anstyle-wincon 3.0.11 [R], anyhow 1.0.104, arrayvec 0.7.8 [R], as-raw-xcb-connection 1.0.1 [R], base64 0.21.7 [T], base64 0.22.1 [T], base64 0.23.1, bitflags 2.13.2, block-buffer 0.10.4, block-buffer 0.12.1 [T], bumpalo 3.20.4, camino 1.2.6 [T], cargo-platform 0.1.9 [T], cc 1.11.2, cfg-expr 0.15.8, cfg-if 1.0.5, chrono 0.4.45 [T], clap 4.6.8 [R], clap_builder 4.6.7 [R], clap_derive 4.6.8 [R], clap_lex 1.1.2 [R], colorchoice 1.0.5 [R], cookie 0.18.3 [T], core-foundation 0.10.1 [T], core-foundation 0.9.4, core-foundation-sys 0.8.7, core-graphics 0.23.2 [R], core-graphics 0.25.0 [T], core-graphics-types 0.1.3 [R], core-graphics-types 0.2.0 [T], cpufeatures 0.2.17, cpufeatures 0.3.1 [T], crc32fast 1.5.5, crossbeam-channel 0.5.17, crossbeam-utils 0.8.23, crypto-common 0.1.7, crypto-common 0.2.2 [T], dasp_sample 0.11.0 [R], deranged 0.5.9 [T], digest 0.10.7, digest 0.11.3 [T], directories 5.0.1, dirs 7.0.0 [T], dirs-sys 0.4.1, dirs-sys 0.5.0 [T], displaydoc 0.2.7 [T], dtoa 1.0.11 [T], dyn-clone 1.0.20 [T], either 1.19.0 [R], embed_plist 1.2.2 [T], env_filter 2.0.0 [R], env_logger 0.11.11 [R], erased-serde 0.4.11 [T], errno 0.3.15, fdeflate 0.3.7, field-offset 0.3.6, find-msvc-tools 0.1.15, flate2 1.1.11, form_urlencoded 1.2.3 [T], futures 0.3.34 [R], futures-channel 0.3.34, futures-core 0.3.34, futures-executor 0.3.34, futures-io 0.3.34, futures-macro 0.3.34, futures-sink 0.3.34, futures-task 0.3.34, futures-util 0.3.34, getrandom 0.2.17, getrandom 0.3.4, getrandom 0.4.3, glob 0.3.4, hashbrown 0.12.3 [T], hashbrown 0.17.1, heck 0.4.1, heck 0.5.0, hermit-abi 0.5.3 [R], hex 0.4.3 [T], html5ever 0.39.0 [T], http 1.5.0, httparse 1.10.1, httpdate 1.0.3, hybrid-array 0.4.15 [T], iana-time-zone 0.1.65 [T], idna 1.1.0 [T], ipnet 2.12.2 [T], is_terminal_polyfill 1.70.2 [R], itertools 0.13.0 [R], itoa 1.0.19, jni 0.22.4, jni-macros 0.22.4, jni-sys 0.3.1, jni-sys 0.4.1, jni-sys-macros 0.4.1, jobserver 0.1.35, js-sys 0.3.107, jsonptr 0.7.1 [T], keyboard-types 0.7.0 [T], keyboard-types 0.8.3, lazy_static 1.5.1 [R], libc 0.2.191, lock_api 0.4.14 [T], log 0.4.35, markup5ever 0.39.0 [T], memmap2 0.9.12 [R], mime 0.3.18 [T], ndk 0.8.0 [R], ndk 0.9.0, ndk-context 0.1.1, ndk-sys 0.5.0+25.2.9519653 [R], ndk-sys 0.6.0+11769913, num-conv 0.2.2 [T], num-derive 0.4.2 [R], num-traits 0.2.19, once_cell 1.21.4, once_cell_polyfill 1.70.2 [R], osakit 0.3.1 [T], parking_lot 0.12.5 [T], parking_lot_core 0.9.12 [T], percent-encoding 2.3.2, pkg-config 0.3.34, png 0.17.16, png 0.18.1, powerfmt 0.2.1 [T], proc-macro-crate 1.3.1, proc-macro-crate 2.0.2, proc-macro-crate 3.5.0, proc-macro-error 1.0.4, proc-macro-error-attr 1.0.4, proc-macro2 1.0.107, quote 1.0.47, ref-cast 1.0.27 [T], ref-cast-impl 1.0.27 [T], regex 1.13.1, regex-automata 0.4.18, regex-syntax 0.8.11, reqwest 0.13.5 [T], rtrb 0.4.1 [R], rustc_version 0.4.1, rustls-pki-types 1.16.0, rustls-platform-verifier 0.7.1 [T], rustversion 1.0.23, scopeguard 1.2.0 [T], security-framework 3.7.0 [T], security-framework-sys 2.17.0 [T], semver 1.0.28, serde 1.0.229, serde-untagged 0.1.9 [T], serde_core 1.0.229, serde_derive 1.0.229, serde_derive_internals 0.29.1 [T], serde_json 1.0.157, serde_repr 0.1.21 [T], serde_spanned 0.6.9, serde_spanned 1.1.3 [T], serde_with 3.24.0 [T], serde_with_macros 3.24.0 [T], serialize-to-javascript 0.1.2 [T], serialize-to-javascript-impl 0.1.2 [T], servo_arc 0.4.3 [T], sha2 0.10.9, sha2 0.11.1 [T], shlex 1.3.0 [R], shlex 2.0.1, simdutf8 0.1.5, siphasher 1.0.4 [T], smallvec 1.16.5, smol_str 0.2.2 [R], socket2 0.6.5 [T], stable_deref_trait 1.2.1 [T], string_cache 0.9.0 [T], string_cache_codegen 0.6.1 [T], swift-rs 1.0.9 [T], syn 1.0.109, syn 2.0.119, syn 3.0.10, system-configuration 0.7.0 [T], system-configuration-sys 0.6.0 [T], system-deps 6.2.2, tar 0.4.46 [T], tempfile 3.27.0, tendril 0.5.1 [T], thiserror 1.0.69, thiserror 2.0.21, thiserror-impl 1.0.69, thiserror-impl 2.0.21, time 0.3.55 [T], time-core 0.1.9 [T], time-macros 0.2.32 [T], tokio-rustls 0.26.6 [T], toml 0.8.2, toml 1.2.1+spec-1.1.0 [T], toml_datetime 0.6.3, toml_datetime 1.1.3+spec-1.1.0, toml_edit 0.19.15, toml_edit 0.20.2, toml_edit 0.25.19+spec-1.1.0, toml_parser 1.1.5+spec-1.1.0, toml_writer 1.2.0+spec-1.1.0 [T], tray-icon 0.25.1 [T], ttf-parser 0.25.1 [R], typed-path 0.13.0, typeid 1.0.3 [T], typenum 1.20.1, unicode-segmentation 1.13.3, unrar 0.5.8, unrar_sys 0.5.8, ureq 3.5.2, ureq-proto 0.7.1, url 2.5.9 [T], utf8-zero 0.8.1, wasm-bindgen 0.2.130, wasm-bindgen-futures 0.4.80, wasm-bindgen-macro 0.2.130, wasm-bindgen-macro-support 0.2.130, wasm-bindgen-shared 0.2.130, web-sys 0.3.107, web-time 1.1.0, web_atoms 0.2.6 [T], widestring 1.2.1, windows 0.54.0 [R], windows 0.58.0, windows-core 0.54.0 [R], windows-core 0.58.0, windows-implement 0.58.0, windows-interface 0.58.0, windows-link 0.2.1, windows-result 0.1.2, windows-result 0.2.0, windows-strings 0.1.0, windows-sys 0.45.0, windows-sys 0.48.0, windows-sys 0.52.0, windows-sys 0.61.2, windows-targets 0.42.2, windows-targets 0.48.5, windows-targets 0.52.6, windows_aarch64_gnullvm 0.42.2, windows_aarch64_gnullvm 0.48.5, windows_aarch64_gnullvm 0.52.6, windows_aarch64_msvc 0.42.2, windows_aarch64_msvc 0.48.5, windows_aarch64_msvc 0.52.6, windows_i686_gnu 0.42.2, windows_i686_gnu 0.48.5, windows_i686_gnu 0.52.6, windows_i686_gnullvm 0.52.6, windows_i686_msvc 0.42.2, windows_i686_msvc 0.48.5, windows_i686_msvc 0.52.6, windows_x86_64_gnu 0.42.2, windows_x86_64_gnu 0.48.5, windows_x86_64_gnu 0.52.6, windows_x86_64_gnullvm 0.42.2, windows_x86_64_gnullvm 0.48.5, windows_x86_64_gnullvm 0.52.6, windows_x86_64_msvc 0.42.2, windows_x86_64_msvc 0.48.5, windows_x86_64_msvc 0.52.6, x11rb 0.13.2, x11rb-protocol 0.13.2, xattr 1.7.0 [T]

#### MIT (143)

alsa-sys 0.3.1 [R], android-properties 0.2.2 [R], atk 0.18.2, atk-sys 0.18.2, block2 0.5.1 [R], block2 0.6.2 [T], bytes 1.12.1, cairo-rs 0.18.5, cairo-sys-rs 0.18.2, calloop 0.13.0 [R], calloop-wayland-source 0.3.0 [R], cargo_metadata 0.19.2 [T], cfb 0.14.0 [T], cfg_aliases 0.2.2, combine 4.6.9, coreaudio-sys 0.2.18 [R], darling 0.24.1 [T], darling_core 0.24.1 [T], darling_macro 0.24.1 [T], derive_more 2.1.1 [T], derive_more-impl 2.1.1 [T], dispatch 0.2.0 [R], dlib 0.5.3 [R], dom_query 0.28.0 [T], embed-resource 3.0.12 [T], gdk 0.18.2, gdk-pixbuf 0.18.5, gdk-pixbuf-sys 0.18.0, gdk-sys 0.18.2, generic-array 0.14.7, gio 0.18.4, gio-sys 0.18.1, glib 0.18.5, glib-macros 0.18.5, glib-sys 0.18.1, glutin-winit 0.5.0 [R], gobject-sys 0.18.0, gtk 0.18.2, gtk-sys 0.18.2, gtk3-macros 0.18.2, hidapi 2.6.7, http-body 1.1.0 [T], http-body-util 0.1.5 [T], hyper 1.12.0 [T], hyper-util 0.1.21 [T], ico 0.6.0 [T], infer 0.22.0 [T], libredox 0.1.25, libudev-sys 0.1.4, memoffset 0.6.5 [R], memoffset 0.9.1, minisign-verify 0.3.0 [T], mio 1.2.5 [T], new_debug_unreachable 1.0.6 [T], nix 0.24.3 [R], nix 0.29.0, nix 0.32.0, nom 7.1.3 [R], objc-sys 0.3.5 [R], objc2 0.5.3 [R], objc2 0.6.5, objc2-app-kit 0.2.2 [R], objc2-cloud-kit 0.2.2 [R], objc2-contacts 0.2.2 [R], objc2-core-data 0.2.2 [R], objc2-core-image 0.2.2 [R], objc2-core-location 0.2.2 [R], objc2-encode 4.1.0, objc2-foundation 0.2.2 [R], objc2-foundation 0.3.2, objc2-link-presentation 0.2.2 [R], objc2-metal 0.2.2 [R], objc2-quartz-core 0.2.2 [R], objc2-symbols 0.2.2 [R], objc2-ui-kit 0.2.2 [R], objc2-uniform-type-identifiers 0.2.2 [R], objc2-user-notifications 0.2.2 [R], orbclient 0.3.55 [R], pango 0.18.3, pango-sys 0.18.0, phf 0.13.1 [T], phf_codegen 0.13.1 [T], phf_generator 0.13.1 [T], phf_macros 0.13.1 [T], phf_shared 0.13.1 [T], plist 1.10.4 [T], precomputed-hash 0.1.1 [T], quick-xml 0.41.0 [R], quick-xml 0.42.0 [T], redox_syscall 0.4.1 [R], redox_syscall 0.9.5 [R], redox_users 0.4.6, rfd 0.17.2 [T], schemars 0.8.22 [T], schemars 0.9.0 [T], schemars 1.2.3 [T], schemars_derive 0.8.22 [T], sctk-adwaita 0.10.1 [R], sdl2 0.38.0 [R], simd-adler32 0.3.10, slab 0.4.12, smithay-client-toolkit 0.19.2 [R], strict-num 0.1.1 [R], strsim 0.11.1, synstructure 0.14.0 [T], sysinfo 0.33.1, tauri-winres 0.3.7 [T], tokio 1.54.1, tokio-util 0.7.20 [T], tower 0.5.3 [T], tower-http 0.6.11 [T], tower-layer 0.3.3 [T], tower-service 0.3.3 [T], tracing 0.1.44, tracing-core 0.1.36, try-lock 0.2.5 [T], urlpattern 0.6.0 [T], version-compare 0.1.1 [R], version-compare 0.2.1, want 0.3.2 [T], wayland-backend 0.3.17 [R], wayland-client 0.29.5 [R], wayland-client 0.31.15 [R], wayland-commons 0.29.5 [R], wayland-csd-frame 0.3.0 [R], wayland-cursor 0.29.5 [R], wayland-cursor 0.31.14 [R], wayland-protocols 0.29.5 [R], wayland-protocols 0.32.13 [R], wayland-protocols-plasma 0.3.12 [R], wayland-protocols-wlr 0.3.12 [R], wayland-scanner 0.29.5 [R], wayland-scanner 0.31.11 [R], wayland-sys 0.29.5 [R], wayland-sys 0.31.11 [R], winnow 0.5.40, winnow 1.0.5, x11-dl 2.21.0, xcursor 0.3.11 [R], xkbcommon-dl 0.4.2 [R], xml-rs 0.8.29 [R], zip 9.8.0, zmij 1.0.23

#### Apache-2.0 OR MIT (45)

atomic-waker 1.1.2, autocfg 1.5.1, bit-set 0.8.0 [T], bit-vec 0.8.0 [T], cargo_toml 1.0.1 [T], concurrent-queue 2.5.0 [R], const-oid 0.10.3 [T], ctor 1.0.14 [T], equivalent 1.0.3, fastrand 2.5.0, global-hotkey 0.8.0 [T], idna_adapter 1.2.2 [T], indexmap 1.9.3 [T], indexmap 2.14.2, muda 0.20.0 [T], muda 0.21.2 [R], ntapi 0.4.3, pin-project 1.2.0 [R], pin-project-internal 1.2.0 [R], pin-project-lite 0.2.17, polling 3.11.0 [R], portable-atomic 1.15.0, portable-atomic-util 0.2.8, rustc-hash 2.1.3, simd_cesu8 1.2.0, tauri 2.12.6 [T], tauri-build 2.7.5 [T], tauri-codegen 2.7.5 [T], tauri-macros 2.7.5 [T], tauri-plugin 2.7.3 [T], tauri-plugin-dialog 2.8.4 [T], tauri-plugin-fs 2.7.1 [T], tauri-plugin-global-shortcut 2.4.1 [T], tauri-plugin-updater 2.14.1 [T], tauri-runtime 2.12.3 [T], tauri-runtime-wry 2.12.4 [T], tauri-utils 2.10.3 [T], utf8_iter 1.1.0 [T], utf8parse 0.2.2 [R], utf_types 1.0.0 [T], uuid 1.29.3, window-vibrancy 0.8.1 [T], wry 0.57.2 [T], zeroize 1.9.2, zeroize_derive 1.5.0

#### Apache-2.0 (20)

ab_glyph 0.2.32 [R], ab_glyph_rasterizer 0.1.10 [R], clang-sys 1.9.1 [R], cpal 0.15.3 [R], gethostname 1.1.0, gl_generator 0.14.0 [R], glutin 0.32.3 [R], glutin_egl_sys 0.7.1 [R], glutin_glx_sys 0.6.1 [R], glutin_wgl_sys 0.6.1 [R], khronos_api 3.1.0 [R], lzma-rust2 0.25.0, oboe 0.6.1 [R], oboe-sys 0.6.1 [R], owned_ttf_parser 0.25.1 [R], sevenz-rust2 0.25.0, sync_wrapper 1.0.2 [T], tao 0.37.2 [T], winit 0.30.13 [R], zopfli 0.8.4

#### MIT/Apache-2.0 (19)

bitflags 1.3.2, bs58 0.5.1 [T], coreaudio-rs 0.11.3 [R], downcast-rs 1.2.1 [R], filetime 0.2.30 [T], foreign-types 0.5.0, foreign-types-macros 0.2.4, foreign-types-shared 0.3.1, ident_case 1.0.1 [T], jni 0.21.1, json-patch 4.2.0 [T], minimal-lexical 0.2.1 [R], plain 0.2.3 [R], scoped-tls 1.0.1 [R], vec_map 0.8.2, version_check 0.9.5, winapi 0.3.9, winapi-i686-pc-windows-gnu 0.4.0, winapi-x86_64-pc-windows-gnu 0.4.0

#### Unicode-3.0 (18)

icu_collections 2.4.0 [T], icu_locale_core 2.4.0 [T], icu_normalizer 2.4.0 [T], icu_normalizer_data 2.4.0 [T], icu_properties 2.4.0 [T], icu_properties_data 2.4.0 [T], icu_provider 2.4.0 [T], litemap 0.8.3 [T], potential_utf 0.1.6 [T], tinystr 0.8.5 [T], writeable 0.6.4 [T], yoke 0.8.4 [T], yoke-derive 0.8.4 [T], zerofrom 0.1.8 [T], zerofrom-derive 0.1.8 [T], zerotrie 0.2.5 [T], zerovec 0.11.9 [T], zerovec-derive 0.11.7 [T]

#### Zlib OR Apache-2.0 OR MIT (11)

bytemuck 1.25.2, dispatch2 0.3.1, objc2-app-kit 0.3.2, objc2-core-foundation 0.3.2, objc2-core-graphics 0.3.2 [T], objc2-exception-helper 0.1.1 [T], objc2-io-surface 0.3.2 [T], objc2-osa-kit 0.3.2 [T], objc2-quartz-core 0.3.2 [T], objc2-web-kit 0.3.2 [T], tinyvec 1.13.3 [T]

#### BSD-3-Clause (9)

alloc-no-stdlib 3.0.0 [T], alloc-stdlib 0.3.0 [T], bindgen 0.72.1 [R], instant 0.1.13 [R], subtle 2.6.1, tiny-skia 0.11.4 [R], tiny-skia-path 0.11.4 [R], zstd 0.14.5, zstd-safe 8.4.0

#### Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT (7)

linux-raw-sys 0.12.1, linux-raw-sys 0.4.15 [R], rustix 0.38.44 [R], rustix 1.1.6, wasi 0.11.1+wasi-snapshot-preview1, wasip2 1.0.4+wasi-0.2.12, wit-bindgen 0.57.1

#### Unlicense OR MIT (7)

aho-corasick 1.1.5, byteorder 1.5.0 [T], jiff 0.2.46, jiff-core 0.1.8, jiff-static 0.2.46, memchr 2.8.3, winapi-util 0.1.11

#### Apache-2.0/MIT (6)

alsa 0.9.1 [R], cesu8 1.1.0, cexpr 0.6.0 [R], gilrs 0.10.10, gilrs-core 0.5.15, md5 0.7.0

#### ISC (5)

inotify 0.10.2, inotify-sys 0.1.8, libloading 0.8.9 [R], rustls-webpki 0.103.17, untrusted 0.9.0

#### MIT OR Apache-2.0 OR Zlib (5)

cursor-icon 1.2.0 [R], glow 0.18.0 [R], raw-window-handle 0.6.2, static_vcruntime 3.0.0 [T], xkeysym 0.2.1

#### MPL-2.0 (5)

cssparser 0.37.0 [T], cssparser-macros 0.7.1 [T], dtoa-short 0.3.5 [T], option-ext 0.2.0, selectors 0.38.0 [T]

#### Zlib (3)

foldhash 0.2.0 [T], slotmap 1.1.1 [R], zlib-rs 0.6.8

#### Apache-2.0 OR ISC OR MIT (2)

hyper-rustls 0.27.10 [T], rustls 0.23.46

#### BSD-2-Clause OR Apache-2.0 OR MIT (2)

zerocopy 0.8.63 [R], zerocopy-derive 0.8.63 [R]

#### BSD-3-Clause OR MIT OR Apache-2.0 (2)

num_enum 0.7.6, num_enum_derive 0.7.6

#### CC0-1.0 OR MIT-0 OR Apache-2.0 (2)

constant_time_eq 0.6.1, dunce 1.0.5 [T]

#### MIT / Apache-2.0 (2)

cgl 0.3.2 [R], io-kit-sys 0.4.1

#### MIT OR Apache-2.0 OR LGPL-2.1-or-later (2)

r-efi 5.3.0, r-efi 6.0.0

#### MIT OR Zlib OR Apache-2.0 (2)

miniz_oxide 0.8.9, miniz_oxide 0.9.1

#### Unlicense/MIT (2)

same-file 1.0.6, walkdir 2.5.0

#### (MIT OR Apache-2.0) AND Unicode-3.0 (1)

unicode-ident 1.0.27

#### 0BSD OR MIT OR Apache-2.0 (1)

adler2 2.0.1

#### Apache-2.0 / MIT (1)

fnv 1.0.7

#### Apache-2.0 AND ISC (1)

ring 0.17.14

#### Apache-2.0 AND MIT (1)

dpi 0.1.2

#### Apache-2.0 WITH LLVM-exception (1)

target-lexicon 0.12.16

#### BSD-2-Clause (1)

arrayref 0.3.9 [R]

#### BSD-2-Clause OR MIT OR Apache-2.0 (1)

mach2 0.4.3

#### BSD-3-Clause AND BSD-2-Clause (1)

zstd-sys 2.2.0+zstd.1.6.0

#### BSD-3-Clause AND MIT (1)

brotli 9.1.3 [T]

#### BSD-3-Clause/MIT (1)

brotli-decompressor 6.3.2 [T]

#### CDLA-Permissive-2.0 (1)

webpki-roots 1.0.12

#### MIT AND Zlib (1)

sdl2-sys 0.38.0 [R]

#### unknown (not determined: see the note above) (78)

android_system_properties 0.1.6 [T], bit-set 0.11.1 [T], bit-vec 0.10.2 [T], cssparser 0.38.0 [T], dbus 0.9.12 [T], dlopen2 0.8.2 [T], dlopen2_derive 0.4.3 [T], dom_query 0.29.0 [T], gdkwayland-sys 0.18.2 [T], gdkx11 0.18.2 [T], gdkx11-sys 0.18.2 [T], html5ever 0.40.1 [T], iana-time-zone-haiku 0.1.2 [T], javascriptcore-rs 1.1.2 [T], javascriptcore-rs-sys 1.1.1 [T], jiff-tzdb 0.1.10 [T], jiff-tzdb-platform 0.1.3 [T], libappindicator 0.9.0 [T], libappindicator-sys 0.9.0 [T], libdbus-sys 0.2.7 [T], libloading 0.7.4 [T], link-section 0.19.4 [T], markup5ever 0.40.0 [T], objc2-cloud-kit 0.3.2 [T], objc2-core-data 0.3.2 [T], objc2-core-image 0.3.2 [T], objc2-core-location 0.3.2 [T], objc2-core-text 0.3.2 [T], objc2-ui-kit 0.3.2 [T], objc2-user-notifications 0.3.2 [T], openssl-probe 0.2.2 [T], phf 0.14.0 [T], phf_codegen 0.14.0 [T], phf_generator 0.14.0 [T], phf_macros 0.14.0 [T], phf_shared 0.14.0 [T], redox_syscall 0.5.18 [T], redox_users 0.5.3 [T], rustls-native-certs 0.8.5 [T], rustls-platform-verifier-android 0.2.0 [T], schannel 0.1.30 [T], selectors 0.41.0 [T], servo_arc 0.5.0 [T], softbuffer 0.4.8 [T], soup3 0.5.0 [T], soup3-sys 0.5.0 [T], string_cache 0.11.0 [T], string_cache_codegen 0.11.2 [T], tao-macros 0.1.4 [T], vswhom 0.1.0 [T], vswhom-sys 0.1.3 [T], wasm-streams 0.5.0 [T], web_atoms 0.3.0 [T], webkit2gtk 2.0.2 [T], webkit2gtk-sys 2.0.2 [T], webpki-root-certs 1.0.12 [T], webview2-com 0.39.1 [T], webview2-com-macros 0.8.1 [T], webview2-com-sys 0.39.1 [T], windows 0.57.0 [T], windows 0.62.2 [T], windows-collections 0.3.2 [T], windows-core 0.57.0 [T], windows-core 0.62.2 [T], windows-future 0.3.2 [T], windows-implement 0.57.0 [T], windows-implement 0.60.2 [T], windows-interface 0.57.0 [T], windows-interface 0.59.3 [T], windows-numerics 0.3.1 [T], windows-registry 0.6.1 [T], windows-result 0.4.1 [T], windows-strings 0.5.1 [T], windows-sys 0.59.0 [T], windows-threading 0.2.1 [T], windows-version 0.1.7 [T], winreg 0.56.0 [T], x11 2.21.0 [T]

## 3. npm packages (`ui/`)

Source: `package-lock.json` (lockfile version 3; the UI has no lockfile of its own, the root `package.json` holds its dependencies).

### 3.1 Shipped inside the app's UI bundle (6 packages, the lockfile's non-dev entries)

| Package | Version | Licence |
|---|---|---|
| @fontsource-variable/inter | 5.3.0 | OFL-1.1 |
| @fontsource-variable/jetbrains-mono | 5.3.0 | OFL-1.1 |
| @fontsource-variable/space-grotesk | 5.3.0 | OFL-1.1 |
| @fontsource/press-start-2p | 5.3.0 | OFL-1.1 |
| @tauri-apps/api | 2.12.5 | Apache-2.0 OR MIT |
| @tauri-apps/plugin-dialog | 2.8.4 | MIT OR Apache-2.0 |

`svelte` 5.57.3 (MIT) is listed as a dev dependency but its runtime is compiled into the UI bundle, so treat it as shipped too. The four `@fontsource*` packages carry the SIL Open Font License 1.1 (fonts Inter, JetBrains Mono, Space Grotesk, Press Start 2P); OFL-1.1 requires the licence and font copyright notice to travel with the font files.

### 3.2 Build and test tooling, not shipped (101 packages, `dev: true` in the lockfile)

Licences found in the lockfile: MIT (most), Apache-2.0 OR MIT, Apache-2.0, ISC, BSD-3-Clause, MIT OR Apache-2.0, one root entry without a licence field (the private project itself). Full list:

| Package | Version | Licence |
|---|---|---|
| @esbuild/aix-ppc64 | 0.25.12 | MIT |
| @esbuild/android-arm | 0.25.12 | MIT |
| @esbuild/android-arm64 | 0.25.12 | MIT |
| @esbuild/android-x64 | 0.25.12 | MIT |
| @esbuild/darwin-arm64 | 0.25.12 | MIT |
| @esbuild/darwin-x64 | 0.25.12 | MIT |
| @esbuild/freebsd-arm64 | 0.25.12 | MIT |
| @esbuild/freebsd-x64 | 0.25.12 | MIT |
| @esbuild/linux-arm | 0.25.12 | MIT |
| @esbuild/linux-arm64 | 0.25.12 | MIT |
| @esbuild/linux-ia32 | 0.25.12 | MIT |
| @esbuild/linux-loong64 | 0.25.12 | MIT |
| @esbuild/linux-mips64el | 0.25.12 | MIT |
| @esbuild/linux-ppc64 | 0.25.12 | MIT |
| @esbuild/linux-riscv64 | 0.25.12 | MIT |
| @esbuild/linux-s390x | 0.25.12 | MIT |
| @esbuild/linux-x64 | 0.25.12 | MIT |
| @esbuild/netbsd-arm64 | 0.25.12 | MIT |
| @esbuild/netbsd-x64 | 0.25.12 | MIT |
| @esbuild/openbsd-arm64 | 0.25.12 | MIT |
| @esbuild/openbsd-x64 | 0.25.12 | MIT |
| @esbuild/openharmony-arm64 | 0.25.12 | MIT |
| @esbuild/sunos-x64 | 0.25.12 | MIT |
| @esbuild/win32-arm64 | 0.25.12 | MIT |
| @esbuild/win32-ia32 | 0.25.12 | MIT |
| @esbuild/win32-x64 | 0.25.12 | MIT |
| @jridgewell/gen-mapping | 0.3.13 | MIT |
| @jridgewell/remapping | 2.3.5 | MIT |
| @jridgewell/resolve-uri | 3.1.3 | MIT |
| @jridgewell/sourcemap-codec | 1.6.0 | MIT |
| @jridgewell/trace-mapping | 0.3.31 | MIT |
| @rollup/rollup-android-arm-eabi | 4.68.5 | MIT |
| @rollup/rollup-android-arm64 | 4.68.5 | MIT |
| @rollup/rollup-android-x64 | 4.68.5 | MIT |
| @rollup/rollup-darwin-arm64 | 4.68.5 | MIT |
| @rollup/rollup-darwin-x64 | 4.68.5 | MIT |
| @rollup/rollup-freebsd-arm64 | 4.68.5 | MIT |
| @rollup/rollup-freebsd-x64 | 4.68.5 | MIT |
| @rollup/rollup-linux-arm-gnueabihf | 4.68.5 | MIT |
| @rollup/rollup-linux-arm-musleabihf | 4.68.5 | MIT |
| @rollup/rollup-linux-arm64-gnu | 4.68.5 | MIT |
| @rollup/rollup-linux-arm64-musl | 4.68.5 | MIT |
| @rollup/rollup-linux-loong64-gnu | 4.68.5 | MIT |
| @rollup/rollup-linux-loong64-musl | 4.68.5 | MIT |
| @rollup/rollup-linux-ppc64-gnu | 4.68.5 | MIT |
| @rollup/rollup-linux-ppc64-musl | 4.68.5 | MIT |
| @rollup/rollup-linux-riscv64-gnu | 4.68.5 | MIT |
| @rollup/rollup-linux-riscv64-musl | 4.68.5 | MIT |
| @rollup/rollup-linux-s390x-gnu | 4.68.5 | MIT |
| @rollup/rollup-linux-x64-gnu | 4.68.5 | MIT |
| @rollup/rollup-linux-x64-musl | 4.68.5 | MIT |
| @rollup/rollup-openbsd-x64 | 4.68.5 | MIT |
| @rollup/rollup-openharmony-arm64 | 4.68.5 | MIT |
| @rollup/rollup-win32-arm64-msvc | 4.68.5 | MIT |
| @rollup/rollup-win32-ia32-msvc | 4.68.5 | MIT |
| @rollup/rollup-win32-x64-gnu | 4.68.5 | MIT |
| @rollup/rollup-win32-x64-msvc | 4.68.5 | MIT |
| @sveltejs/acorn-typescript | 1.0.13 | MIT |
| @sveltejs/vite-plugin-svelte | 5.1.1 | MIT |
| @sveltejs/vite-plugin-svelte-inspector | 4.0.1 | MIT |
| @tauri-apps/cli | 2.12.5 | Apache-2.0 OR MIT |
| @tauri-apps/cli-darwin-arm64 | 2.12.5 | Apache-2.0 OR MIT |
| @tauri-apps/cli-darwin-x64 | 2.12.5 | Apache-2.0 OR MIT |
| @tauri-apps/cli-linux-arm-gnueabihf | 2.12.5 | Apache-2.0 OR MIT |
| @tauri-apps/cli-linux-arm64-gnu | 2.12.5 | Apache-2.0 OR MIT |
| @tauri-apps/cli-linux-arm64-musl | 2.12.5 | Apache-2.0 OR MIT |
| @tauri-apps/cli-linux-riscv64-gnu | 2.12.5 | Apache-2.0 OR MIT |
| @tauri-apps/cli-linux-x64-gnu | 2.12.5 | Apache-2.0 OR MIT |
| @tauri-apps/cli-linux-x64-musl | 2.12.5 | Apache-2.0 OR MIT |
| @tauri-apps/cli-win32-arm64-msvc | 2.12.5 | Apache-2.0 OR MIT |
| @tauri-apps/cli-win32-ia32-msvc | 2.12.5 | Apache-2.0 OR MIT |
| @tauri-apps/cli-win32-x64-msvc | 2.12.5 | Apache-2.0 OR MIT |
| @types/estree | 1.0.10 | MIT |
| acorn | 8.19.0 | MIT |
| aria-query | 5.3.1 | Apache-2.0 |
| axobject-query | 4.1.0 | Apache-2.0 |
| clsx | 2.1.1 | MIT |
| debug | 4.4.3 | MIT |
| deepmerge | 4.3.1 | MIT |
| devalue | 5.9.4 | MIT |
| esbuild | 0.25.12 | MIT |
| esm-env | 1.2.2 | MIT |
| esrap | 2.4.0 | MIT |
| fdir | 6.5.0 | MIT |
| fsevents | 2.3.3 | MIT |
| is-reference | 3.0.3 | MIT |
| kleur | 4.1.5 | MIT |
| locate-character | 3.0.0 | MIT |
| magic-string | 0.30.21 | MIT |
| ms | 2.1.3 | MIT |
| nanoid | 3.3.20 | MIT |
| picocolors | 1.1.1 | ISC |
| picomatch | 4.0.7 | MIT |
| postcss | 8.5.33 | MIT |
| rollup | 4.68.5 | MIT |
| source-map-js | 1.2.2 | BSD-3-Clause |
| svelte | 5.57.3 | MIT |
| tinyglobby | 0.2.17 | MIT |
| vite | 6.4.6 | MIT |
| vitefu | 1.1.4 | MIT |
| zimmerframe | 1.1.5 | MIT |

## 4. Downloaded at run time, NOT bundled

None of the following is in the repository or in the installer. The app (or the `make cores` scripts) downloads it on the user's request, from the host shown. Licence cells quote the code comment named in the source column; "not recorded" means the repository does not say and it was not checked.

| Component | Version / pin | Licence | Comes from | Code (file:line) |
|---|---|---|---|---|
| libretro cores (40 core stems named in `crates/core/data/systems.json`, not counting its `wine` entry) | nightly build, no pin, no hash | each core has its own licence (several are GPL or non-commercial); not recorded in the repo: **unknown** | `buildbot.libretro.com/nightly` | `crates/library/src/adapters/installer.rs:7` |
| libretro system data (blueMSX `Machines`, `Databases`) | no pin | not recorded: **unknown** | `buildbot.libretro.com/assets/system` | `installer.rs:9`, `:12` |
| Wine (Staging build for macOS) | 11.21 (`wine-staging-11.21-osx64.tar.xz`), SHA-256 pinned | not stated in the repo (Wine is generally LGPL; verify against the release) | github.com/Gcenx/macOS_Wine_builds | `crates/library/src/adapters/wine_installer.rs:32-33` |
| DXVK for macOS (Direct3D 9/10/11 over Vulkan) | v1.10.3-20230507, SHA-256 pinned | zlib (code comment) | github.com/Gcenx/DXVK-macOS | `wine_installer.rs:675`, `:700-702`, `:712-714` |
| DXMT (Direct3D 10/11 over Metal) | v0.80, SHA-256 pinned | zlib (code comment) | github.com/3Shain/dxmt | `wine_installer.rs:675`, `:731-733` |
| cnc-ddraw | v7.1.0.0, SHA-256 pinned | MIT (code comment) | github.com/FunkyFr3sh/cnc-ddraw | `wine_installer.rs:35`, `:38-40` |
| winetricks (script) | release 20240105, SHA-256 pinned; the user's own copy is used first if present | LGPL (code comment; version of the LGPL not stated) | raw.githubusercontent.com/Winetricks/winetricks | `wine_installer.rs:2180-2185` |
| Windows libraries that winetricks installs into a game's prefix (verbs `corefonts`, `vcrun2015`, plus any a recipe asks for) | winetricks decides | Microsoft licences, not recorded: **unknown**; downloaded by winetricks, not by vuretro's code | Microsoft hosts, via winetricks | `wine_installer.rs:2190` (`BASE_VERBS`) |
| cabextract (Microsoft Cabinet extractor; winetricks needs it for `corefonts` and `vcrun2015`) | 1.12, built by the project as one universal macOS binary (arm64 + x86_64, minimum macOS 11.0, ad-hoc signed, only system libraries linked). Binary: 220,384 bytes, SHA-256 `6eae609f414527523dd9f151df9ae01e45013ee245eb4c78eee08af6fa94093c`. Source tarball `cabextract-1.12.tar.gz`: 494,099 bytes, SHA-256 `8f39ad5f9c076b9c62c67dea4f8649e75dcc16899a2d8122ca32ba68262cb713` (upstream gives no signature) | Licence wording as seen in the tarball: `COPYING` is the GNU GPL version 3 text; the header of `src/cabextract.c` says "version 2 or later"; the bundled `getopt`, `fnmatch` and `md5` files say GPL version 2 or later; the `mspack/*.c` library files are LGPL 2.1, and the tarball does not contain `COPYING.LIB` (the LGPL 2.1 text was added to the release as `COPYING.LIB-LGPL-2.1.txt`). The project does not choose between "v2 or later" and "v3": the stricter reading is applied (source offered, GPLv3 text given, LGPL 2.1 text given). Not legal advice; the stakeholder confirmed keeping this reading on 2026-12-15 (CD-024 section 9, ADR-006). Not legal advice. **Separate program, never linked**: the app runs it as a child process of winetricks (put first on `PATH` for that child only) and no vuretro code is combined with it. Source offer: the same release holds the exact source tarball, `COPYING` (SHA-256 `3972dc9744f6499f0f9b2dbf76696f2ae7ad8af9b23dde66d6af86c9dfb36986`) and `COPYING.LIB-LGPL-2.1.txt` (SHA-256 `20e50fe7aae3e56378ebf0417d9de904f55a0e61e4df315333e632a4d3555d95`); the offer (the attached tarball plus `build.sh`, asked through the repository's issues) stands for as long as the release exists (stakeholder, 2026-12-15, CD-024 section 9) | Built from the pinned tarball (source `https://www.cabextract.org.uk/cabextract-1.12.tar.gz`) and published as release `tools-cabextract-1.12`: `https://github.com/vunguyenvu35/vuretro/releases/tag/tools-cabextract-1.12`; build record 2026-12-15, two builds gave identical bytes | Fetch code **not merged yet** (BASE-RETRY, ADR-006); no code reference exists today |
| Sikarugir Wine 10.0 engine | v1.0 asset `WS12WineSikarugir10.0_3.tar.xz`, SHA-256 pinned | LGPL (code comment) | github.com/Sikarugir-App/Engines | `crates/library/src/adapters/engines.rs:21-24` |
| Wineskin wrapper libraries (SDL, FreeType, GnuTLS, MoltenVK, GStreamer and others, from the Porting Kit wrapper) | Wineskin-3.0.6-2, SHA-256 pinned | a bundle of several projects: **unknown** (not recorded) | github.com/vitor251093/porting-kit-wrappers | `engines.rs:27-30` |
| Road Rash native port (source, built locally with git, cmake and a C++ compiler) | default branch, `git pull`, no pin | not recorded: **unknown** | github.com/arkits/road-rash | `crates/library/src/adapters/native_installer.rs:10`, `:484-499` |

Not downloaded, never bundled, never run by vuretro: Apple's Game Porting Toolkit (D3DMetal). The user points to their own copy and the app copies the files it needs (`crates/library/src/adapters/gptk.rs:1-12`). Also not shipped: ROMs and BIOS files; the user imports their own.

## 5. UnRAR (default-on `rar` feature)

- `crates/library/Cargo.toml:22-23`: `default = ["rar"]`, `rar = ["dep:unrar"]`; the crate is `unrar` 0.5.8 (`Cargo.toml:43`), declared `MIT OR Apache-2.0`. It depends on `unrar_sys` 0.5.8 (declared `MIT OR Apache-2.0`), whose `vendor/unrar/` folder holds the UnRAR C++ source that `build.rs` compiles into the binary.
- That source carries its own licence (`license.txt` in `vendor/unrar/` of the `unrar_sys` package). Clauses that matter, quoted: "UnRAR source code may be used in any software to handle RAR archives without limitations free of charge, but cannot be used to develop RAR (WinRAR) compatible archiver and to re-create RAR compression algorithm, which is proprietary." and "Distribution of modified UnRAR source code in separate form or as a part of other software is permitted, provided that full text of this paragraph, starting from "UnRAR source code" words, is included in license, or in documentation if license is not available, and in source code comments of resulting package." The licence also says UnRAR is provided "AS IS" with no warranty.
- vuretro only reads RAR archives (`crates/library/src/unpack.rs:46`, `:328`); it contains no RAR compression code. Whether shipping the feature under MIT is allowed, and the exact wording users need, is not decided here: it is the open work of backlog items **LIC-UNRAR** (TA reads the licence texts and reports) and **LIC-UNRAR-NOTE** (the user-facing note), see [docs/04-wbs/backlog.md](docs/04-wbs/backlog.md). When they report, this section is replaced by their text. Until then the full UnRAR licence paragraph above must not be dropped from any distribution that includes the rar feature.
- The feature can be turned off for a build (`--no-default-features`), per the comment at `crates/library/Cargo.toml:21`.

## Open items

- DOC-16.9a: collect licence texts and copyright lines for the shipped dependencies (a generator tool such as `cargo about` would do it; only the PM installs tools).
- DOC-16.9b: resolve the 78 unknown Rust licences with a networked `cargo metadata` of `src-tauri`.
- Wine Mac driver (section 1): mirror the `wine-10.0` source tarball with the first app release that ships the patched `winemac.so` (stakeholder's release act, CD-038).
- Licences marked unknown in section 4 (cores, system data, Windows libraries, the Wineskin wrapper bundle, the Road Rash port) and the Wine licence need a check against upstream.
- LIC-UNRAR and LIC-UNRAR-NOTE (section 5).
- cabextract (section 4): licence reading, source-offer wording and the README note are decided (2026-12-15, CD-024 section 9; the note is in the README License section). The BASE-RETRY code that fetches it is merged (fb41290, Tester PASS r2); not yet tried on a real Mac. MIT for vuretro itself is unchanged.
