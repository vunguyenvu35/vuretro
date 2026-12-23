---
id: REF-CH4-ARCHITECTURE
status: draft
date: 2026-12-23
author-role: ta
sources: docs/02-architecture/ARCHITECTURE.md (SAD, 2026-12-21); docs/02-architecture/DATA-DICTIONARY.md (2026-12-21); docs/02-architecture/INTERFACE-SPEC.md (2026-12-21); docs/02-architecture/SECURITY-PRIVACY.md (2026-12-21); docs/02-architecture/adr/ (README, ADR-001..ADR-012); docs/02-architecture/reports/ta/ (6 reports, 2026-12-10..2026-12-23); docs/03-design/{BASE-RETRY,PC-QUICKEXIT-1,PLAY-LOCK-01,STEAM-1,STEAM-KEYFOCUS-1,UI-09,UI-39,UI-PCART,WIZ-ARCHIVE,ZIP-ZSTD}/tech-design.md; Cargo.toml (workspace), crates/*/Cargo.toml, src-tauri/Cargo.toml, crates/*/src and src-tauri/src (file lists only, read on main at 68672eb, 2026-12-23)
links: docs/02-architecture/ARCHITECTURE.md, docs/02-architecture/adr/README.md, docs/02-architecture/DATA-DICTIONARY.md, docs/02-architecture/INTERFACE-SPEC.md, docs/02-architecture/SECURITY-PRIVACY.md
---
# Chương 4 — Kiến trúc hệ thống

Role: ta

Chương này tổng hợp bộ tài liệu kiến trúc nền của vuretro thành một bản đối chiếu: SAD, từ điển dữ liệu, đặc tả giao diện, tài liệu bảo mật và quyền riêng tư, 12 ADR, các tech-design theo hạng mục và các báo cáo của TA. Chương chỉ thuật lại nội dung đã có trong tài liệu nguồn, không đưa ra quyết định mới. Nếu tài liệu nguồn và mã trên `main` (commit 68672eb, 2026-12-23) không khớp nhau, chương ghi nhận điểm lệch ở mục 4.13 và không sửa tài liệu nguồn.

Quy ước trạng thái dùng trong chương (theo SAD và INTERFACE-SPEC):

| Từ | Nghĩa |
|---|---|
| Đã xây (as built) | có trên `main` |
| Thiết kế, đang thử, chưa merge | mã chỉ có ở nhánh chưa merge (WIZ-ARCHIVE bước 3b) |
| Chấp nhận, chưa xây (accepted, not built) | ADR đã được stakeholder chấp nhận, tài liệu ghi là chưa có mã. Với Steam, mã thực tế đã merge sau ngày tài liệu được viết (xem 4.13) |
| Đề xuất (Proposed) | ADR chờ stakeholder quyết định |

Nguồn: docs/02-architecture/ARCHITECTURE.md, docs/02-architecture/INTERFACE-SPEC.md (mục "Status words")

## 4.1 Mục tiêu và ràng buộc kiến trúc

### 4.1.1 Phương pháp mô tả

Theo CD-020, SAD dùng ISO/IEC/IEEE 42010 ở mức "tailored-light" (stakeholder, mối quan tâm, góc nhìn) kết hợp mô hình C4 (ngữ cảnh, container, thành phần). Mỗi sơ đồ là một SVG sinh từ một script Node trong `docs/assets/diagrams/*.mjs`. Script là nguồn, SVG không bao giờ được sửa tay. INTERFACE-SPEC dựa trên ISO/IEC/IEEE 29148 (yêu cầu giao diện). Cả SAD, DATA-DICTIONARY và INTERFACE-SPEC đều được dẫn ra bằng cách đọc mã, không chạy chương trình.

### 4.1.2 Stakeholder và mối quan tâm

| Stakeholder | Mối quan tâm | Được đáp ứng ở (SAD) |
|---|---|---|
| Người dùng / stakeholder (vuvn) | chi phí thay đổi; không phải cấu hình tay; quyền quyết định ở người dùng | mục 8, 9 |
| Người chơi | game khởi động và chạy mượt; core crash không kéo sập app; không mất save; chơi offline | mục 3, 5, 7, 8 |
| Nhóm agent (PM, BA, Designer, TA, Engineer, Tester, Domain expert) | kiểm thử được mà không cần máy thật; ranh giới rõ; mỗi loại thay đổi có một chỗ | mục 4, 7, 8, 12 |
| Bên thứ ba (tác giả core, Wine và renderer, ScreenScraper, libretro buildbot) | tôn trọng giấy phép; không dội tải máy chủ; không phát hành thứ của họ khi chưa được phép | mục 2, 7, 8, 12 |

### 4.1.3 Mục tiêu kiến trúc

| Mục tiêu | Cách đạt |
|---|---|
| Ổn định | core libretro và game Wine là mã ngoài tầm kiểm soát, nên mỗi thứ chạy trong một tiến trình riêng. Một lần crash chỉ mất game đó |
| Kiểm thử được | port (trait) với fake; crate thuần được canh bởi `crates/core/tests/architecture.rs` (`core_is_pure`, `play_is_pure`); core giả `vuretro-test-core` |
| Tự động, không cấu hình tay | dò máy (`SysMachine`), tự cài Wine, engine và core; thao tác tay chỉ để ghi đè (AGENT.md) |
| Dữ liệu an toàn | ghi tạm rồi đổi tên nguyên tử, staging, không ghi vào thư viện trước khi bấm Install |
| Dễ sửa đổi | hệ máy và công thức game được khai báo bằng dữ liệu (`systems.json`, `pc_games.json`); lệnh IPC thêm theo kiểu cộng dồn |
| Offline | chơi game đã cài không cần mạng |

### 4.1.4 Ràng buộc

| Ràng buộc | Nội dung | Nguồn quy định |
|---|---|---|
| Nội dung phát hành | không phát hành ROM, BIOS hay Apple GPTK; người dùng tự nhập | AGENT.md "Non-negotiable"; SECURITY-PRIVACY mục 10 |
| Giấy phép | mã vuretro theo MIT (CD-022). Core là thư viện riêng nạp lúc chạy, mỗi core theo giấy phép của nó (FBNeo phi thương mại, PCSX ReARMed GPLv2, snes9x phi thương mại, mGBA MPL-2.0). DuckStation không dùng. Mọi thứ vendor phải ghi nguồn trong `vendor/` | SAD mục 12 "License" |
| Thay đổi hợp đồng | thay đổi định dạng lưu trữ, IPC hoặc API giữa các module cần một ADR. Định dạng có version thì phải tăng version | SAD mục 7 "Versioned formats"; process.md |
| Hướng phụ thuộc | phụ thuộc chỉ trỏ vào trong; vi phạm làm build thất bại | `crates/core/tests/architecture.rs` |
| Nền tảng | phát triển chính trên macOS. CI cấu hình cho macOS, Ubuntu và Windows nhưng đang tắt (R-01), nên chỉ macOS được kiểm tra cục bộ | SAD mục 6, 10 |
| Một game mỗi lúc | `App` giữ đúng một slot `playing`, mỗi khoá cài đặt một claim `Busy`, và một slot cho job giải nén | SAD mục 4.1 |

Nguồn: docs/02-architecture/ARCHITECTURE.md (mục 1, 3, 4, 6, 7, 8, 12), AGENT.md, docs/02-architecture/SECURITY-PRIVACY.md

## 4.2 Góc nhìn ngữ cảnh (C4 mức 1)

vuretro là ứng dụng desktop cục bộ, không có máy chủ riêng và không có tài khoản. Người chơi dùng app. App đọc và ghi tệp cục bộ, và qua HTTPS gọi đến các hệ thống ngoài trong bảng dưới.

| Hệ thống ngoài | Mục đích | Mã gọi | Khi nào |
|---|---|---|---|
| `buildbot.libretro.com` | tải core, dữ liệu hệ thống | `adapters/installer.rs` | người dùng cài core, hoặc bật `auto_install_cores` (mặc định tắt) |
| `thumbnails.libretro.com`, `api.screenscraper.fr` | ảnh bìa | `adapters/art.rs`, `screenscraper.rs` | người dùng bật (opt-in) |
| GitHub releases của dự án (`latest.json`, gói đã ký) | cập nhật app | `src-tauri/src/commands/update.rs`, `tauri-plugin-updater` | kiểm tra khoảng 4 s sau khi mở app nếu "Check for updates when Vuretro starts" bật (mặc định bật); cài khi người dùng yêu cầu |
| GitHub releases (Gcenx Wine/DXVK, 3Shain DXMT, cnc-ddraw, Sikarugir, Wineskin), winetricks pin theo tag, `cabextract` của chính dự án (`tools-cabextract-1.12`) | Wine, renderer, công cụ (macOS) | `adapters/wine_installer.rs`, `engines.rs`, `cabextract.rs` | bấm Play một game Windows khi Wine chưa sẵn sàng |
| `cdn.cloudflare.steamstatic.com` (chỉ `/client/installer/SteamSetup.exe`) | trình cài Steam (macOS, ADR-009) | `adapters/steam/setup.rs` | người dùng chọn "Set up Steam" |
| `github.com/arkits/road-rash` qua `git`, `cmake`, `brew` | bản port Road Rash | `adapters/native_installer.rs` | người dùng cài game đó |

Không có mã torrent: ADR-003 vẫn Proposed và không `Cargo.toml` nào có phụ thuộc torrent. Sau khi cài, Steam client tự liên lạc với Valve. Lưu lượng đó là của Steam, không phải của vuretro.

Nguồn: docs/02-architecture/ARCHITECTURE.md (mục 2), docs/02-architecture/SECURITY-PRIVACY.md (mục 5), docs/02-architecture/adr/ADR-009-steam-installer-fetch.md, crates/library/src/adapters/cabextract.rs

## 4.3 Góc nhìn thành phần

### 4.3.1 Container (C4 mức 2)

| Container | Công nghệ | Trách nhiệm |
|---|---|---|
| Svelte UI | Svelte, `ui/src`. `lib/api.js` là cửa duy nhất vào backend; `lib/mock.js` trả lời khi chạy trong trình duyệt | màn hình, mô hình focus (bàn phím, chuột, gamepad), toast và hộp thoại; không có quy tắc nghiệp vụ ngoài logic hiển thị |
| Tauri shell | Rust, `src-tauri` (crate `vuretro-app`, workspace Cargo riêng để workspace lõi build được mà không cần thư viện webview) | lệnh mỏng, menu, luồng theo dõi pad (`gamepad.rs`), updater, nối adapter vào `App` trong `main.rs` |
| Các crate Rust (trong tiến trình app) | Rust | domain, use case, adapter, luật phiên chơi |
| `vuretro-runner` | binary Rust, sidecar (`externalBin`) | chạy một game console: nạp core, vẽ (cửa sổ OpenGL, minifb dự phòng), âm thanh, pad, ghi save, báo sự kiện qua stdout |
| Core libretro | thư viện C, giấy phép riêng, được `dlopen` trong runner | trình giả lập; là mã native bên thứ ba duy nhất trong tiến trình runner |
| Wine và renderer | tải về thư mục dữ liệu (macOS) | chạy game Windows như một tiến trình con thường, không qua runner |
| Steam client (macOS, ADR-008) | client Windows của Valve trong một prefix chung `<data>/native/steam/prefix` trên engine Sikarugir 10.0 đã pin | cây tiến trình bên thứ ba sống lâu. Chỉ khởi động khi cần, đóng khi thoát vuretro, được theo dõi bằng probe danh sách tiến trình |
| Tệp dữ liệu | JSON nhúng vào binary | 32 hệ máy, công thức và bản sửa của game PC |
| Lưu trữ cục bộ | tệp trong thư mục dữ liệu | mọi thứ người dùng sở hữu hoặc app tạo ra |

### 4.3.2 Các crate và gói

Workspace lõi (`Cargo.toml`, version 0.1.7, giấy phép MIT) gồm 9 crate. `src-tauri` là workspace riêng.

| Crate (thư mục) | Trách nhiệm | Phụ thuộc nội bộ (theo `Cargo.toml`) | Phụ thuộc ngoài chính |
|---|---|---|---|
| `vuretro-core` (`crates/core`) | domain, use case (`service::App`), port, registry hệ máy, dò ROM, `pcprofile`, `protocol`, `quickexit`, `steam` (thuần). Không I/O | controls, settings | `serde`, `serde_json` |
| `vuretro-library` (`crates/library`) | adapter cho port của core (`JsonStore`, `FsCatalog`, `FsLocator`, `ProcessLauncher`, installer, art, Wine/PC, `steam/`), module `archive/`, `unpack.rs`, binary `vuretro-scan` | core, controls, settings | `ureq`, `sysinfo` (`system`, `disk`), `zip` (deflate, zstd), `sevenz-rust2`, `unrar` (tuỳ chọn, feature `rar`), `sha2`, `png`, `libc` (chỉ macOS, ADR-011) |
| `vuretro-play` (`crates/play`) | phiên chơi (`session.rs`) và luật thuần (cửa sổ, rewind, speed, perf, rumble, bộ lọc CRT/LCD/scale2x, cover, badge) sau port. Không cửa sổ, âm thanh, pad, FFI | core, controls, settings | `anyhow`, `log` |
| `vuretro-runner` (`crates/runner`) | binary chạy một game; adapter của `vuretro-play`: `core.rs`, `frontend.rs`, `gl_screen.rs`, `hw.rs`, `screen.rs`, `audio.rs`, `resample.rs`, `input.rs`, `files.rs`, `appicon.rs`, `headless.rs` | libretro-sys, controls, core, play, library, settings, procon | `libloading`, `winit`, `glutin`, `glow`, `minifb`, `cpal`, `rtrb`, `gilrs`, `clap` |
| `vuretro-controls` (`crates/controls`) | cấu hình phím và macro dùng chung cho runner và app; gán pad cho người chơi | — | `serde` |
| `vuretro-settings` (`crates/settings`) | tệp cài đặt game dùng chung cho runner và app; core options, cheats, lớp ghi đè | — | `serde` |
| `vuretro-procon` (`crates/procon`) | đọc Switch Pro Controller qua HID | — | `gilrs` |
| `libretro-sys` (`crates/libretro-sys`) | kiểu FFI từ `libretro.h`, chỉ phần đang dùng | — | — |
| `vuretro-test-core` (`crates/test-core`) | core giả (cdylib) cho test, `make dev`, `make smoke` | libretro-sys | — |
| `vuretro-app` (`src-tauri`) | Tauri shell, binary `vuretro` | play, core, library, controls, settings, procon | `tauri` 2, `tauri-plugin-dialog`, `tauri-plugin-global-shortcut`, `tauri-plugin-updater`, `gilrs` |

### 4.3.3 Sơ đồ phụ thuộc (dạng văn bản)

```
 Tiến trình 1 (app)                                   Tiến trình 2 (một game console)
 ┌──────────────────────────────┐                     ┌──────────────────────────────┐
 │ Svelte UI (ui/src)           │                     │ vuretro-runner               │
 │   lib/api.js  (cửa duy nhất) │                     │  (window, audio, pads, FFI)  │
 └──────────────┬───────────────┘                     │        │            │        │
       Tauri IPC│ (commands / events)                 │        ▼            ▼        │
 ┌──────────────▼───────────────┐  spawn --events     │  vuretro-play   libretro core│
 │ src-tauri (vuretro-app)      │────────────────────►│  (session,      (dlopen, C)  │
 │  commands/, menu, gamepad,   │◄── JSON lines ──────│   pure rules)                │
 │  front.rs, updater           │     trên stdout     └──────────────────────────────┘
 └──────────────┬───────────────┘
                ▼                                     Tiến trình 3 (game Windows / Steam, macOS)
 ┌──────────────────────────────┐  spawn_native       ┌──────────────────────────────┐
 │ vuretro-library (adapters)   │────────────────────►│ Wine + renderer / Steam tree │
 └──────────────┬───────────────┘  (không giao thức)  └──────────────────────────────┘
                ▼
 ┌──────────────────────────────┐
 │ vuretro-core (domain, ports) │ ◄── vuretro-play cũng phụ thuộc vào core
 │ vuretro-controls / -settings │     (dùng chung bởi app và runner)
 └──────────────────────────────┘
```

### 4.3.4 Các module của `src-tauri`

| Tệp | Vai trò |
|---|---|
| `main.rs` | `build_app()` nối adapter vào `App` bằng các builder `with_*`; đăng ký lệnh trong `generate_handler!`; xử lý `RunEvent::ExitRequested` (đóng Steam khi thoát) |
| `commands/` | lệnh mỏng theo nhóm: `library`, `launch`, `pc`, `config`, `cores`, `covers`, `backup`, `update`, `steam`, `steam_play`, `steam_library` |
| `state.rs` | những gì Tauri quản lý cho các lệnh: tầng use case và danh sách pad đang cắm |
| `gamepad.rs` | luồng `gilrs`: phát `pads-changed`, `pad-button`, `dongle-waiting` |
| `menu.rs` | menu native, phím tắt |
| `front.rs` | đưa cửa sổ lên trước, phóng to cửa sổ Wine (quyền Accessibility, hỏi một lần), nhường activation cho Wine (STEAM-KEYFOCUS-1: port `Activation`, `yield_to_wine`) |
| `platform.rs` | nhờ hệ điều hành mở tệp và thư mục |

### 4.3.5 Giao diện người dùng (`ui/src`)

| Phần | Vai trò |
|---|---|
| `lib/api.js` | cửa duy nhất: `call()` bọc `invoke`, `on()` bọc `listen`. Ngoài Tauri thì dùng `lib/mock.js` |
| `lib/store.svelte.js`, `lib/ui.svelte.js` | trạng thái và hành động của app; hộp thoại, menu, toast |
| `lib/*.js` thuần, có test `npm test` | `library.js`, `pcarchive.js`, `quickExit.js`, `baseRetry.js`, `steam.js`, `steamGames.js`, `steamPlay.js`, `gamepadNav.js`, `home*.js`... |
| `components/*.svelte` | chỉ hiển thị và gọi lớp trên (Home, Library, PcWizard, QuickExitCard, SteamDialog, SteamWaitCard, PlayingBanner, Storage...) |

### 4.3.6 Dữ liệu nhúng (chỉ đọc lúc chạy)

`crates/core/data/systems.json` (32 hệ máy), cùng `crates/library/data/` gồm `pc_games.json` (công thức), `game_fixes.json`, `game_windows.json`, `game_desktops.json`, `steam_hidden.json` (app ID không phải game). Tất cả được nhúng bằng `include_str!`.

Nguồn: docs/02-architecture/ARCHITECTURE.md (mục 3, 4, 12 "Layers", "Crates", "The app"), docs/03-design/STEAM-1/tech-design.md (mục 1), docs/03-design/STEAM-KEYFOCUS-1/tech-design.md (mục 1), Cargo.toml, crates/*/Cargo.toml, src-tauri/Cargo.toml, src-tauri/src/, ui/src/

## 4.4 Luồng chạy (runtime)

### 4.4.1 Chạy một game console

| Bước | Thành phần | Việc |
|---|---|---|
| 1 | UI → `launch_game` | người chơi bấm Play |
| 2 | shell | nếu thiếu core thì tải về (`core-downloading`, `core-progress`). Luôn phát `pc-preparing "Starting"` và `pc-prepared` (với game console, `prepare_pc` trả về ngay) |
| 3 | `core::App` | kiểm tra BIOS, tìm core, giữ slot `playing` |
| 4 | `ProcessLauncher` | spawn `vuretro-runner --events` (stderr ghi vào `logs/runner.log`) |
| 5 | runner | `dlopen` core, kiểm tra `retro_api_version`, `retro_init`, `load_game`, mở cửa sổ, báo `ready` |
| 6 | shell | `launch_game` resolve khi nhận `ready`, hoặc sau 1,5 s không có tín hiệu (0,6 s với chương trình native). Một luồng watcher chuyển mọi sự kiện thành `game-event`, cứ 100 ms một lần |
| 7 | runner | vòng lặp: đọc input, `retro_run`, `video_cb`, `audio_batch_cb`, vẽ. Gửi `progress` mỗi 30 s; ghi SRAM mỗi 30 s và khi thoát |
| 8 | `App` | khi runner kết thúc: giải phóng slot, lưu `last_played` và `play_secs` (thời gian do runner đếm, không tính lúc tạm dừng), phát `game-exited {quickExit: null}` |

Khi lỗi, UI hiển thị sự kiện `error` của runner. Nếu không có, đuôi `logs/runner.log` được dùng làm dự phòng. Một core crash chỉ kết thúc runner.

Âm thanh: core ghi mẫu vào một hàng đợi lock-free một-ghi-một-đọc (`rtrb`). Luồng `cpal` lấy mẫu ra và resample bằng bộ lọc sinc cửa sổ Kaiser. Điều khiển tốc độ động (±0,5 %) giữ hàng đợi quanh 60 ms. Khi hàng đợi đầy, mẫu mới nhất bị bỏ.

### 4.4.2 Chạy một game Windows qua Wine (macOS)

| Bước | Việc |
|---|---|
| 1 | `launch_game` là điểm vào chung. Nó chạy `prepare_pc`, lần đầu cài Wine và game, báo dòng `pc-preparing` |
| 2 | `App::launch_game` chuyển hệ `windows` sang `launch_pc`, giữ slot `playing` và lấy `NativeSpec` từ `NativeInstaller` |
| 3 | `Launcher::spawn_native` khởi chạy Wine trực tiếp; output ghi vào `logs/native.log`; không có giao thức sự kiện |
| 4 | Khi game kết thúc hoặc bị dừng, lệnh `stop` của spec chạy với cùng môi trường để kết thúc `wineserver` |
| 5 | Thời gian chơi là thời gian sống của tiến trình |

Thoát nhanh (ADR-007, đã xây, merge 8cb013c, chưa thấy trên game thật): game Windows có thể tự kết thúc trong vòng chưa tới 15 s sau khi spawn mà người chơi không dừng nó. Khi đó `App::watch` liệt kê tên tệp trong thư mục chương trình (dấu hiệu OnlineFix) và đọc đuôi `native.log` (dấu hiệu `[S_API FAIL]`). Sau đó nó ghi thêm một dòng `[vuretro]` và trả kết quả vào payload `game-exited`. `ports::Exit` mang `code: Option<i32>`, nên mã thoát 9 của game không bị nhầm với SIGKILL của app.

Thử lại bước nền (ADR-005, ADR-006, đã xây, merge fb41290): mỗi verb winetricks thất bại được ghi một dấu `winetricks-failed:<verb>:<cause>:<engine-key>:<app-version>` trong `ready` và ghi log vào `winetricks.out` (giới hạn 256 KiB). Có lệnh `retry_pc_base` và `pc_base_status`. `cabextract` là binary universal do dự án tự build, được pin bằng SHA-256.

Trên Windows, cùng luồng đó chạy game trực tiếp, không qua Wine (`windows_pc.rs`). Phần này được viết mà không có máy Windows và chưa được kiểm thử ở đó.

### 4.4.3 Cài từ tệp nén trong wizard PC (ADR-004)

| Bước | Lệnh / thành phần | Việc |
|---|---|---|
| 1 | `inspect_pc_archive` | chỉ đọc danh sách tệp, trả về `ArchivePlan` |
| 2 | `unpack_pc_archive` | `App` giữ slot job; giải nén vào `native/pc/.arc-<job>/` cùng volume, có cờ huỷ; phát `pc-archive-progress` tối đa 4 lần/giây |
| 3 | kết quả `ask` | câu hỏi được trả về dưới dạng outcome, không chặn luồng. Lệnh `resolve_pc_archive` để trả lời thuộc nhóm "thiết kế, đang thử, chưa merge" |
| 4a | `cancel_pc_archive` | đổi tên thành `.del-<job>` rồi xoá trên một luồng riêng |
| 4b | `install_pc_archive` | đổi tên nội dung đã staging vào thư mục game, không sao chép |

Thiết kế nhưng chưa merge (bước 3b): tệp khoá `.staging.lock` giữ suốt đời tiến trình, và đợt quét lúc khởi động dọn `.arc-*`, `.iso-*`, `.del-*`.

### 4.4.4 Steam (macOS; ADR-008..ADR-011)

| Pha | Diễn biến |
|---|---|
| Cài đặt | `setup_steam` giữ claim `steam` và chạy một kế hoạch tiếp tục được, các bước đã xong ghi trong `native/steam/state.json` (v1). Các bước: dung lượng trống; engine Sikarugir; prefix (sao từ template, `sandbox_prefix`: không có ổ `z:`); đặt Windows 10 ở cuối; tải `SteamSetup.exe` và kiểm SHA-256 theo danh sách pin; cài với `/S`; lần khởi động đầu, chờ đến khi thấy `steamwebhelper.exe`. Tiến độ báo qua `steam-setup-progress` (≤ 4/s). Người dùng đăng nhập trong cửa sổ của Steam; vuretro không bao giờ thấy thông tin đăng nhập |
| Giám sát | Một luồng shell gọi `App::steam_tick()` mỗi 10 s khi Steam hoặc quá trình cài đang chạy, mỗi 60 s khi không. Probe theo ADR-011: một tiến trình thuộc prefix Steam khi nó mở thư mục Wine server của prefix (`server-<dev>-<ino>`, đọc qua `libc` `proc_pidinfo`). Sau đó tiến trình được phân loại theo đường dẫn chương trình Windows, không phân biệt hoa thường. Không đọc môi trường tiến trình. `ActiveUser` chỉ được đọc bằng `wine reg query` trong lúc một lần chạy đang chờ |
| Chơi | `api.launchGame` chuyển khoá `steam:<appid>` sang `play_steam_game`. `App` giữ slot ngay. Adapter khởi động Steam (`-silent`) nếu cần, chờ Ready, gửi `steam.exe -applaunch <appid>`, rồi theo dõi tiến trình của chính game (chương trình nằm dưới `steamapps/common/<name>`) mỗi 2 s. Game được coi là kết thúc 5 s sau khi tiến trình cuối biến mất. Thời gian chơi và quy tắc 15 s dùng `ran_for()`. Stop chỉ kết thúc PID của game; Steam vẫn chạy, không chạy `wineserver -k` |
| Thư viện | mỗi `overview()` đọc `libraryfolders.vdf` và `appmanifest_*.acf` (ngân sách ≤ 20 ms cho 200 tệp). Game Steam được khoá `steam:<appid>` trong `library.json`, không cần migration. `steam-games-changed` báo khi manifest đổi |
| Thoát app | handler `ExitRequested`: nếu probe thấy Steam thì chặn việc thoát, ẩn cửa sổ, chạy `steam.exe -shutdown`, chờ, rồi chạy `wineserver -k` chỉ cho prefix Steam. Tổng thời gian giới hạn 35 s |
| Gỡ Steam | `remove_steam` (bị từ chối khi đang cài hoặc khi một game Steam đang chạy): tắt Steam, kiểm tra đường dẫn (đúng `native/steam`, có `state.json`), đổi tên thành `native/.steam-del-<time>` rồi xoá trên một luồng. Thời gian chơi vẫn giữ trong `library.json` |

ADR-012 (Proposed) đề xuất chạy Steam trên một bản sao engine Sikarugir có `winemac.so` build lại từ wine-10.0 cộng một bản vá nhỏ. Bản vá ẩn icon Dock của `steam.exe` (D1) và ẩn icon thanh menu của Steam (P-a2, tuyến CD-037). Trong lúc chờ thử nghiệm, ràng buộc C-1 áp dụng: không dùng DXMT/D3DMetal trên bản sao này.

### 4.4.5 Bàn phím vào game Wine ngay (STEAM-KEYFOCUS-1)

Từ macOS 14, activation là hợp tác: game Wine không lấy được focus bàn phím từ vuretro. Ngay trước khi game Windows xin lên trước, và chỉ khi vuretro còn đang active, shell gọi `yieldActivationToApplicationWithBundleIdentifier:` với `org.winehq.wine`. Việc này chạy trên main thread và chờ tối đa 250 ms, không bao giờ chặn Play. Thay đổi không đụng IPC, định dạng hay phụ thuộc nào, nên không cần ADR. Bản sửa đã merge (4c46fcb); nghiệm thu trên build từ `main` còn mở.

Nguồn: docs/02-architecture/ARCHITECTURE.md (mục 5, 12), docs/02-architecture/INTERFACE-SPEC.md (mục 2.5, 3), docs/02-architecture/adr/ADR-004..ADR-012, docs/03-design/STEAM-1/tech-design.md, docs/03-design/PC-QUICKEXIT-1/tech-design.md, docs/03-design/BASE-RETRY/tech-design.md, docs/03-design/STEAM-KEYFOCUS-1/tech-design.md, docs/02-architecture/reports/ta/2026-12-23-winemac-metal-table-ruling.md

## 4.5 Góc nhìn triển khai theo hệ điều hành

| | macOS | Windows | Linux (Ubuntu) |
|---|---|---|---|
| Gói | `.dmg` / app bundle universal (sidecar aarch64 + x86_64 ghép bằng `lipo`), qua `release.yml` | trình cài từ Tauri bundler (`windows-latest`) | gói từ Tauri bundler (`ubuntu-22.04`) |
| Webview | WKWebView | WebView2 | WebKitGTK |
| Thư mục dữ liệu (`ProjectDirs::from("dev","vuvn","vuretro")`) | `~/Library/Application Support/dev.vuvn.vuretro` | `%APPDATA%\vuvn\vuretro\data` | `~/.local/share/vuretro` (hoặc `$XDG_DATA_HOME/vuretro`) |
| Game console | có | có | có |
| Game Windows | Wine, renderer DXVK/DXMT/D3DMetal; GPTK do người dùng nhập, không phát hành | không Wine, chạy trực tiếp (`windows_pc.rs`, chưa từng chạy trên Windows) | không hỗ trợ |
| Steam client | trong `<data>/native/steam/prefix` trên Sikarugir 10.0, cài theo yêu cầu | không có (`available = false`) | không có |
| Chi tiết runner | `Vuretro.app` nhỏ được tạo trong thư mục dữ liệu để Dock hiện đúng icon | không | không |
| Được kiểm tra | chỉ kiểm tra cục bộ (CI tắt, R-01) | chưa kiểm tra | chưa kiểm tra |

Gói được ký cho updater bằng khoá của dự án; khoá công khai nằm trong `tauri.conf.json`. Việc phát hành do người dùng quyết định. Chưa xác minh: bundle thật, code signing và notarisation trên bất kỳ hệ điều hành nào. Tệp `accessibility-asked` (chỉ macOS) nằm trong `app_data_dir()` của Tauri. Thư mục này trùng thư mục dữ liệu trên macOS nhưng khác trên Linux và Windows (DATA-DICTIONARY Q-1).

Nguồn: docs/02-architecture/ARCHITECTURE.md (mục 6, 12 "Data directory"), docs/02-architecture/DATA-DICTIONARY.md (mục 1)

## 4.6 Tóm tắt từ điển dữ liệu

Mọi đường dẫn được dựng ở một chỗ, `Paths` (`crates/core/src/paths.rs`). Quy tắc chung: tệp không parse được thì được coi như không có và nạp giá trị mặc định; trường mới thêm có default qua serde.

| Tệp (dưới `<data>`) | Trường chính | Chủ sở hữu (kiểu / mã) | Version | Ghi nguyên tử |
|---|---|---|---|---|
| `settings.json` | `rom_dir`, `disabled`, `fetch_art`, `auto_install_cores`, `pc_raw_gamepads`, `pc_install_agreed`, `screenscraper {user,password}`, `hardware_on`, `cores`, `native_games[]` | `core::model::Settings`; `JsonStore` | không | không (`fs::write`, Q-2) |
| `library.json` | khoá: đường dẫn game, `native:<id>`, `steam:<appid>`; giá trị `GameMeta`: `last_played`, `play_secs`, `favorite`, `name`, `tags`, `core`, `custom_name`, `added_at` (ADR-001) | `GameMeta`; `JsonStore` | không | không |
| `config/game.json` | `window_scale`, `sound`, `volume`, `sync_display`, `crt`, `rewind`, `fast_forward`, `resume`, `lcd`, `scale2x`, `integer_scale`, `fullscreen`, `rumble`, `auto_coin`... | `vuretro_settings::GameSettings` (app sửa, runner áp dụng) | không; `sanitized()` giới hạn giá trị | không |
| `config/overrides.json` | `systems`, `games` → `Override` (null = kế thừa) | `vuretro_settings::scoped::Overrides` | không | không |
| `config/controls*.json` | `players[]`: `device`, `keyboard`, `gamepad`, `deadzone`, `stick_as_dpad` | `vuretro_controls::ControlsConfig` | không | — |
| `config/macros.json` | `global`, `systems`, `games`, `profiles`, `active` | `vuretro_controls::macros::MacroConfig` | không | — |
| `config/<core>.cfg`, `config/cheats/<stem>.cht` | `key = value`; định dạng cheat | `vuretro_settings::{core_options,cheats}` | không | — |
| `saves/<stem>.srm`, `.state<N>`, `.state<N>.png`, `.stateauto` | dữ liệu thô của core | runner / `play::session` | định dạng riêng của core | — |
| `covers/<name>.png`, `.png.art`, `.png.icon` | ảnh xem trước, ảnh bìa (≤ 8 MB), icon exe | `Paths::cover_file`; `pc_art.rs` | không | `.icon`: có (`.tmp` rồi rename) |
| `roms/pc/<name>.pcgame` | `{"id","size"}` | `wine_installer.rs`, `scan.rs` | không | — |
| `native/pc/<id>/ready` | dòng 1 chương trình, dòng 2 `WxH`, dòng 3 chế độ, sau đó là dấu (`recipe:`, `rev-<n>`, fix, `winetricks-failed:`) | `Ready` trong `wine_installer.rs` | dấu `rev-<n>` so với `Recipe.revision` | — |
| `native/pc/<id>/profile.json` | `name`, `windows`, `window`, `renderer`, `dependencies`, `overrides`, `env`, `engine`, `size`, `keep_aspect`, `scaling`, `host_access`, `preinstalled`, `installer`, `program`, `notes` | `core::pcprofile::PcProfile`; `adapters::pc_profile` | không (mọi trường có default) | có (`.part` rồi rename) |
| `native/steam/state.json` (macOS) | `version` (1), `engine`, `done[]`, `installer_sha256`, `created` | `adapters/steam/setup.rs` | có, `version` = 1; version khác thì không xoá, không ghi lại | có (`.tmp` rồi rename) |
| `native/pc/.arc-<job>/marker.json` | `v` (1), `job`, `started`, `archive`, `app` | `archive/staging.rs` `Marker` | có, `v` = 1 | không |
| `native/pc/.staging.lock`, `.arc-<job>.ptr` | khoá OS; một dòng đường dẫn | (thiết kế, chưa có trong mã, Q-14) | — | — |
| tệp backup (zip) | manifest: `format` (1), `app_version`, `created`, `includes`; mục cho phép: `settings.json library.json config dats saves covers` | `core::backup` | có, `FORMAT` = 1; bản mới hơn bị bản cũ từ chối | — |
| `logs/runner.log`, `native.log`, `steam.log` (≤ 1 MiB), `steam-setup.log` (≤ 256 KiB) | văn bản | runner, launcher, adapter Steam | — | — |

Dữ liệu nhúng chỉ đọc gồm `systems.json` (trường `id`, `name`, `core`, `alt_cores`, `extensions`, `folders`, `bios[]`, `hardware`, `runtime`...), `pc_games.json` (`Recipe`), `game_fixes.json` (`Fix`), `game_windows.json`, `game_desktops.json` (`OwnWindow`) và `steam_hidden.json`.

Câu hỏi mở chính của DATA-DICTIONARY:

| # | Câu hỏi |
|---|---|
| Q-2 | `settings.json`, `library.json`, `game.json`, `overrides.json`, `marker.json` ghi không nguyên tử; `write_json` nuốt lỗi |
| Q-3 | mật khẩu ScreenScraper lưu plain text |
| Q-4 | `GameMeta` thiếu ba trường đầu thì cả `library.json` bị đọc thành rỗng |
| Q-11 | hai ROM cùng stem dùng chung save, state, override |
| Q-14 | `.staging.lock`, `.ptr`, đợt quét, staging `.iso-<id>` chưa có trong mã |
| Q-15, Q-16 | tên manifest trong backup; `native/` không được backup |

Nguồn: docs/02-architecture/DATA-DICTIONARY.md (mục 1-19), docs/02-architecture/adr/ADR-001-date-added-field.md, docs/02-architecture/adr/ADR-005-base-failure-record-and-log.md, docs/02-architecture/adr/ADR-008-steam-shared-setup-and-supervisor.md

## 4.7 Giao diện

### 4.7.1 Tổng quan

| Id | Giao diện | Giữa | Kiểu | Số lượng theo INTERFACE-SPEC |
|---|---|---|---|---|
| I-1 | Tauri commands | UI → `src-tauri` | request/reply, JSON qua Tauri IPC | 105 đã xây, cộng 8 lệnh Steam ở mục 2.8 |
| I-2 | Tauri events | `src-tauri` → UI | đẩy một chiều | 18 đã xây, cộng 3 sự kiện Steam |
| I-3 | Dòng lệnh runner | `ProcessLauncher` → runner | tham số tiến trình | 16 cờ |
| I-4 | Dòng sự kiện runner | runner → `ProcessLauncher` | JSON lines trên stdout, `vuretro` = 1 | 6 loại sự kiện |
| I-5 | Core ports | `vuretro-core` → adapter | trait Rust | 11 (+ `SteamHost`) |
| I-6 | Play ports | `vuretro-play` → runner | trait Rust | 7 |
| I-7 | libretro C API | runner → core | C ABI, `RETRO_API_VERSION` 1 | — |
| I-8 | Tệp | mọi thành phần | JSON và tệp khác | xem 4.6 |
| I-9 | Mạng | adapter, updater → máy chủ | HTTPS | xem 4.7.7 |
| I-10 | Menu và phím tắt | OS → shell | id menu native, một phím tắt toàn cục | — |

### 4.7.2 Tauri commands

Quy ước: `invoke` được bọc một lần trong `call()` của `api.js`. Tên tham số Rust `snake_case` thành `camelCase` ở JS. Ảnh được truyền dạng `data:` URL. Trong 105 lệnh: 57 trả `Result<_, String>`, 45 không thể lỗi, 3 dùng lỗi có cấu trúc (`ArchiveIssue`, `PcInstallError`). 27 lệnh là `async fn`; 78 là `fn` thường. Không có quyền theo từng lệnh: capability chỉ cấp `core:default` và `dialog:default`.

| Nhóm (tệp) | Số lệnh theo spec | Ví dụ |
|---|---|---|
| Library (`commands/library.rs`) | 23 | `get_overview`, `import_roms`, `remove_roms`, `set_favorite` |
| PC wizard (`commands/pc.rs`) | 22 | `inspect_pc_archive`, `unpack_pc_archive`, `cancel_pc_archive`, `install_pc_archive`, `install_pc_game`, `pc_options` |
| Config (`commands/config.rs`) | 20 | điều khiển, macro, cài đặt game, ghi đè |
| Launch (`commands/launch.rs`) | 17 (mã hiện có 19) | `launch_game`, `stop_game`, `run_pc_installer`, `launch_native`, `install_road_rash`; trong mã có thêm `retry_pc_base`, `pc_base_status` |
| Covers (`commands/covers.rs`) | 10 | `generate_covers`, `fetch_art`, `get_pc_icons` |
| Cores (`commands/cores.rs`) | 7 | `install_core` |
| Backup (`commands/backup.rs`) | 4 | `create_backup`, `inspect_backup`, `restore_backup`, `export_library` |
| Update (`commands/update.rs`) | 2 | `check_update`, `install_update` |
| Steam (`commands/steam.rs`, `steam_play.rs`, `steam_library.rs`) | 8 (mục 2.8) | `steam_status`, `setup_steam`, `cancel_steam_setup`, `open_steam`, `steam_space`, `remove_steam`, `play_steam_game`, `steam_uninstall_game` |
| Thiết kế, chưa merge | 2 | `resolve_pc_archive`, `pc_archive_status` |

### 4.7.3 Tauri events

| Sự kiện | Payload | Điều tiết |
|---|---|---|
| `core-downloading` | stem của core | một lần mỗi lần chạy |
| `core-progress` | `{core, percent}` | không giới hạn |
| `pc-preparing` | một dòng tiến độ | mỗi dòng |
| `pc-prepared` | spec: `()`; ADR-005 và mã: `{baseStep}` | một lần mỗi lệnh |
| `game-event` | sự kiện runner không kèm trường `vuretro` | theo thứ tự, poll 100 ms |
| `game-exited` | `{quickExit: null \| {game, runSecs, cause, files, log, logShown}}` (ADR-007) | đúng một lần mỗi game |
| `native-install-log`, `pc-install-log` | một dòng | không giới hạn |
| `pc-archive-progress` | `ArchiveProgress {job, phase, files_done, files_total, bytes_done, bytes_total}` | ≤ 4/s |
| `covers-updated`, `covers-done`, `icons-updated`, `icons-done` | đường dẫn game / null | `icons-done` không có listener (O-2) |
| `update-progress` | `{done, total}` | mỗi chunk |
| `pads-changed`, `pad-button`, `dongle-waiting` | danh sách pad / nút / bool | khi thay đổi; vòng 8 ms |
| `menu` | id mục menu | mỗi lần bấm |
| `steam-setup-progress` | `{step, percent}` | ≤ 4/s |
| `steam-state` | `SteamStatus` | chỉ khi thay đổi |
| `steam-games-changed` | `null` | chỉ khi thay đổi |

Payload Steam: `SteamStatus {available, state, games}`, với `state` thuộc `unavailable | notSetUp | incomplete | settingUp | stopped | starting | signedOut | ready | stopping`. `SteamIssue {kind, needed?, free?, log, logShown}` có 16 `kind`. `GameView` có thêm hai trường cộng dồn `source` và `steam {app_id, playable}`.

### 4.7.4 Giao thức runner

Dòng lệnh (`crates/runner/src/main.rs`, clap):

| Cờ | Nghĩa | App truyền khi |
|---|---|---|
| `--core` (bắt buộc), `--rom` | thư viện core, game | luôn luôn |
| `--system-dir`, `--save-dir` | BIOS; SRAM và state | luôn luôn; `--save-dir` khi chạy tạo cover |
| `--system`, `--load-slot` | chọn ghi đè và phím; nạp slot | khi chơi |
| `--events` | ghi JSON lines ra stdout | khi chơi |
| `--headless-frames N`, `--cover`, `--screenshot` | chạy không cửa sổ, lưu PNG/PPM | khi tạo cover (N = 1500), test |
| `--options-json`, `--list-options` | in các tuỳ chọn của core | `get_core_options`; khi gọi tay |
| `--scale`, `--settings`, `--controls`, `--options` | ghi đè | không bao giờ |
| `--window-selftest`, `--hw-selftest` | chẩn đoán | khi gọi tay |

Biến môi trường: `VURETRO_RUNNER`, `VURETRO_CORES_DIR`, `VURETRO_CORES_OFFLINE`, `VURETRO_WINDOW=minifb`, `RUST_LOG`.

Sự kiện (`crates/core/src/protocol.rs`, một đối tượng JSON mỗi dòng, mở đầu bằng xuống dòng):

| `event` | Trường | Khi |
|---|---|---|
| `ready` | `core`, `core_version`, `width`, `height`, `fps`, `window` (`opengl`/`basic`), `hardware_render` | game đã nạp, cửa sổ đã mở |
| `progress` | `played_secs` | mỗi 30 s chơi không tạm dừng |
| `state` | `action` (`saved`/`loaded`), `slot` | ghi hoặc đọc slot |
| `screenshot` | `path` | đã chụp màn hình |
| `error` | `message` | runner không chạy tiếp được |
| `exit` | `played_secs` | kết thúc bình thường |

Bên đọc bỏ qua mọi dòng không bắt đầu bằng `{`, dòng không parse được, dòng khác `"vuretro":1`, sự kiện lạ và trường thừa. Thay đổi nghĩa phải tăng `VERSION`.

### 4.7.5 Ports

| Port (core, `ports.rs`) | Hiện thực thật (`vuretro-library`) | Mục đích |
|---|---|---|
| `Store` (34 phương thức) | `JsonStore` | settings, meta, điều khiển, macro, ghi đè, slot, cover, cheat, core option |
| `Catalog` (12) | `FsCatalog` | quét, BIOS, nhập/xoá ROM, patch, DAT |
| `Locator` (3) | `FsLocator` | vị trí runner và core |
| `GameProcess` (4, + `ran_for()` mặc định) | `Runner`; `SteamGameProcess` | game đang chạy |
| `Launcher` (4) | `ProcessLauncher` | spawn runner và chương trình native |
| `PcArt` (2) | `PcArtFiles` | icon exe |
| `NativeInstaller` (31) | `RoadRashInstaller` (uỷ quyền cho `wine_installer`, `engines`, `gptk`, `pc_profile`, `archive`) | Wine, chuẩn bị/cài game Windows, profile, engine, wizard, storage |
| `Machine` (1) | `SysMachine` | đo cấu hình máy |
| `ArtSource` (2) | `ThumbnailsArt`, `ScreenScraperArt` | ảnh bìa |
| `CoreInstaller` (2) | `BuildbotInstaller` | tải và kiểm tra cập nhật core |
| `Archive` (4) | `ZipBackup` | backup, khôi phục, CSV |
| `SteamHost` (ADR-008/010; mọi phương thức có thân mặc định "build này không có Steam") | `SteamAdapter` (chỉ macOS) | trạng thái, cài đặt, mở, game, khởi chạy, gỡ, dung lượng, xoá, tắt |

Play ports (`crates/play/src/ports.rs`): `Keyboard`, `Screen` (`GlScreen`, `MiniFbScreen`), `Emulator` (`core::Core`), `Controller` (`input::Input`), `FrameSource` (`CoreFrames`), `Events` (`RunnerEvents`), `Files` (`DiskFiles`). Các seam nội bộ của library (`archive/`): `Clock`, `Names`, `FreeSpace` (`SysinfoFreeSpace`), `Volumes`. Activation port trong shell: `Activation` (`AppKitActivation`, STEAM-KEYFOCUS-1).

### 4.7.6 libretro API

Runner nạp core bằng `dlopen`/`LoadLibrary` và đòi `retro_api_version() == 1`. Có 26 lệnh environment được xử lý và trả true, 6 lệnh được ghi nhận rồi bỏ qua. `SET_HW_RENDER` chỉ nhận OpenGL khi có cửa sổ GPU. `SET_HW_SHARED_CONTEXT` và `SET_SYSTEM_AV_INFO` bị từ chối. Cờ `EXPERIMENTAL` không bao giờ bị gỡ. Hệ 3D bị giữ tắt bởi `HARDWARE_RENDERER = false`. Trên macOS chỉ có OpenGL 4.1 core.

### 4.7.7 Dịch vụ ngoài (giao diện mạng)

| Bên gọi | Port / plugin | Yêu cầu | Xử lý phản hồi |
|---|---|---|---|
| tải core | `CoreInstaller` / `BuildbotInstaller` | GET buildbot nightly; HEAD để kiểm tra cập nhật | chỉ nhận zip có đúng thư viện native; giới hạn 800 MB (core) và 300 MB (dữ liệu); máy chủ không cung cấp hash |
| ảnh bìa | `ArtSource` / `ThumbnailsArt` | GET `thumbnails.libretro.com/.../Named_Boxarts/<name>.png` | PNG/JPEG; `None` khi không có |
| ảnh bìa | `ArtSource` / `ScreenScraperArt` | GET `api2/jeuInfos.php` với id nhà phát triển (biến môi trường) và đăng nhập của người dùng | ≤ 8 MB mỗi ảnh; chỉ bật khi có credential nhà phát triển |
| cập nhật app | updater qua `check_update`, `install_update` | GET `latest.json` rồi tải gói | kiểm chữ ký bằng khoá công khai |
| runtime Windows | `NativeInstaller` | GitHub releases, script winetricks | pin SHA-256, giới hạn kích thước |
| Road Rash | `NativeInstaller` | `git clone`, `cmake`, `brew` | không pin |
| trình cài Steam | `SteamHost` / `adapters/steam/setup.rs` | GET `SteamSetup.exe` | ≤ 8 MiB; SHA-256 phải nằm trong danh sách pin, nếu không thì trả `installerUnverified` và không chạy gì |

### 4.7.8 Mô hình lỗi và quy tắc tương thích

| Kiểu lỗi | Dùng ở |
|---|---|
| Chuỗi văn bản (`Err(String)`, một câu tiếng Anh để hiển thị) | mặc định; UI không rẽ nhánh theo nội dung |
| Danh sách `Outcome {source, ok, message}` | lệnh hàng loạt (`import_roms`, `remove_roms`, `apply_patch`...) |
| Có cấu trúc `ArchiveIssue {kind, ...}` (20 `kind`), `PcInstallError` (untagged), `SteamIssue` | wizard tệp nén; Steam |
| Lỗi runner | `launch_game` bị reject với `error` của runner hoặc đuôi log |

Quy tắc: định dạng dòng runner có version, chỉ được thêm. IPC không có version: UI và shell phát hành cùng nhau, và mỗi thay đổi cập nhật cả `mock.js`. Thay đổi hợp đồng giữa module cần ADR. Phương thức port mới nên có thân mặc định.

Nguồn: docs/02-architecture/INTERFACE-SPEC.md (mục 1-9), docs/02-architecture/adr/ADR-005-base-failure-record-and-log.md, docs/02-architecture/adr/ADR-007-game-exited-quick-exit.md, docs/02-architecture/adr/ADR-010-steam-games-library-and-play.md, docs/03-design/STEAM-KEYFOCUS-1/tech-design.md, src-tauri/src/commands/

## 4.8 Bảo mật và quyền riêng tư

Tài liệu nguồn là bản nháp do Engineer viết và cần stakeholder duyệt trước khi công bố. Nó mô tả những gì mã làm và không phải ý kiến pháp lý.

### 4.8.1 Mô hình mối đe doạ

| Nguồn | Điều có thể xảy ra | Phòng vệ chính |
|---|---|---|
| Tệp người dùng đưa vào (ROM, tệp nén, `.exe`) | tệp nén độc ghi ra ngoài thư mục hoặc làm đầy đĩa; chương trình Windows độc chạy | an toàn đường dẫn, giới hạn kích thước, staging; chương trình chỉ chạy trong Wine sau khi người dùng đồng ý một lần (`pc_install_agreed`) |
| Tệp tải về | bản tải bị sửa sẽ chạy trên máy | HTTPS, pin SHA-256 cho thành phần game Windows, update có chữ ký; không có cho core |
| Dữ liệu lưu trên máy | mật khẩu bị đọc hoặc lọt vào backup | lưu plain text, được nói thẳng |
| Webview | script trong trang gọi app | capability tối thiểu; không có CSP (Q3) |
| Steam client | chương trình bên thứ ba tự cập nhật, giữ đăng nhập | trình cài được pin SHA-256; prefix không có `z:`; vuretro không đụng thông tin đăng nhập |

### 4.8.2 Ranh giới tin cậy và ngoại lệ

- Mọi thứ nhập hoặc tải về là dữ liệu, không phải lệnh.
- Core libretro là mã native chạy với toàn quyền của người dùng trong tiến trình runner riêng.
- Wine không phải sandbox.
- Ngoại lệ với quy tắc "chương trình tải về chỉ chạy trong Wine": script `winetricks` (đã pin) chạy native, và bản port Road Rash được clone mà không pin commit hay hash rồi build, chạy native. Đây là điểm tin cậy yếu nhất (Q1).
- Liên kết chỉ được mở tới GitHub và Ko-fi của dự án (`links.rs`, allow-list).

### 4.8.3 Tệp nén không tin cậy

Chỉ chấp nhận phần đường dẫn bình thường; mọi tên có gốc tuyệt đối khiến cả tệp nén bị từ chối. Thư mục được tạo từng cấp. Không ghi đè tệp có sẵn, và hai tên chỉ khác hoa thường được coi là trùng. Liên kết bị bỏ qua, và sau khi giải nén `sweep_links` quét lại. Tối đa 500.000 mục. Số byte được đếm trong lúc chép. Dung lượng trống phải ≥ kích thước giải nén cộng max(5 %, 500 MB). Tệp có mật khẩu hoặc chia nhiều phần bị từ chối. Mọi thứ đi qua staging trước.

### 4.8.4 Toàn vẹn bản tải

| Thành phần | Pin SHA-256 |
|---|---|
| Wine 11.21, DXVK v1.10.3, DXMT v0.80, cnc-ddraw 7.1.0.0, winetricks 20240105, engine Sikarugir, thư viện Wineskin | có |
| `cabextract` 1.12 (ADR-006) | có (`CABEXTRACT_PIN` trong `adapters/cabextract.rs`) |
| `SteamSetup.exe` (ADR-009) | có, theo danh sách; giá trị đầu tiên là 2.380.800 byte, `7d3654…12bcb` |
| core libretro, dữ liệu hệ thống | không (buildbot không công bố checksum) |
| mã nguồn Road Rash | không |
| cập nhật app | chữ ký kiểu minisign, không dùng SHA-256 |
| cập nhật Steam client | do Valve kiểm |

### 4.8.5 Quyền riêng tư và thông tin đăng nhập

- Không tài khoản, không telemetry, analytics hay crash reporting trong mã. Chưa kiểm tra các phụ thuộc (Q4).
- Dữ liệu rời máy: địa chỉ IP và tên tệp mỗi lần tải; tên game, khi bật ảnh bìa; tên và mật khẩu ScreenScraper dưới dạng query HTTPS; yêu cầu `latest.json`.
- ROM, BIOS, save, thư viện và lịch sử chơi không bao giờ được tải lên.
- Mật khẩu ScreenScraper nằm plain text trong `settings.json` và bị chép vào backup (Q6, quyết định của stakeholder).
- Steam: vuretro không xử lý credential nào. Không dòng lệnh nào có thể chứa `-login`. vuretro không mở `Steam/config/`, `userdata/`, `ssfn*`, `logs/` hay `user.reg`. `ActiveUser` chỉ được so với 0 trong bộ nhớ. Probe chỉ đọc dòng lệnh và đường dẫn descriptor của tiến trình cùng user, không đọc môi trường. Một sentinel test kiểm rằng không credential nào lọt vào log hay tệp lưu.
- Webview: `"csp": null`. Mọi lệnh đều gọi được từ webview (O-6, Q3, Q5).

Nguồn: docs/02-architecture/SECURITY-PRIVACY.md (mục 1-10, Open questions), docs/02-architecture/ARCHITECTURE.md (mục 7), docs/02-architecture/adr/ADR-011-steam-process-tie-by-wine-server-dir.md, crates/library/src/adapters/cabextract.rs

## 4.9 Bảng ADR

| ADR | Tiêu đề (rút gọn) | Trạng thái | Quyết định | Ngày |
|---|---|---|---|---|
| ADR-001 | Lưu ngày thêm game | Accepted | `added_at` trong `GameMeta`, ghi lúc nhập, có trên `GameView`, cộng dồn | 2026-12-08 |
| ADR-002 | Game native trên Home | Accepted | trường cộng dồn trên `list_native_games` để game native hiện trên Home với lần chơi gần nhất thật và thời gian xấp xỉ | 2026-12-08 |
| ADR-003 | Engine torrent | Proposed (chưa hiện thực) | `librqbit` 9.1.0 với `disable-upload` sau port `TorrentEngine`, session tạo lười; giữ đầu đọc zip/7z với vòng đếm giới hạn riêng; rar giữ như cũ | 2026-12-10 |
| ADR-004 | Tệp nén trong wizard PC: job có staging | Accepted | lệnh dài với sự kiện tiến độ, câu hỏi trả về dưới dạng outcome, thư mục staging có marker, khoá đời tiến trình và quét lúc khởi động, `sysinfo` `disk` sau trait | 2026-12-14 |
| ADR-005 | Ghi nhận và thử lại verb nền thất bại | Accepted | dấu theo verb trong `ready`, `winetricks.out` ≤ 256 KiB, `retry_pc_base`, `pc_base_status`, payload `pc-prepared {baseStep}`, `W_CACHE` trong thư mục app | 2026-12-15 |
| ADR-006 | Cấp phát cabextract | Accepted in full; mã merge fb41290; chưa thử trên Mac thật | binary universal do dự án build, pin checksum, đặt vào `native/wine/tools/bin`, đứng đầu PATH chỉ cho winetricks | 2026-12-15 |
| ADR-007 | `game-exited` mang kết quả thoát nhanh | Accepted; merge 8cb013c; chưa kiểm trên game thật | `{quickExit: null \| {...}}`, `ports::Exit.code`, `App::watch` trả kết quả; T = 15 s, giữ `WINEDEBUG=-all` | 2026-12-21 |
| ADR-008 | Một bản cài Steam chung và supervisor | Accepted; ghi "not built"; bị thay một phần bởi ADR-011 | `native/steam/{state.json v1, prefix/}` chỉ trên Sikarugir, đặt Windows 10 ở cuối; supervisor dựa trên probe; khởi động khi cần, đóng khi thoát | 2026-12-21 |
| ADR-009 | Tải trình cài Steam | Accepted; ghi "not built" | `SteamSetup.exe` từ CDN của Valve, giới hạn kích thước, chỉ chạy khi SHA-256 nằm trong danh sách pin | 2026-12-21 |
| ADR-010 | Game Steam trong thư viện và Play | Accepted; ghi "not built"; F1 bị thay một phần bởi ADR-011 | khoá `steam:<appid>`, `play_steam_game`, `-applaunch`, theo dõi tiến trình thư mục cài, Stop chỉ PID của game, `ran_for()` | 2026-12-21 |
| ADR-011 | Gắn tiến trình với prefix Steam qua thư mục Wine server | Accepted; ghi "not built" | T1: tiến trình thuộc prefix khi mở `server-<dev>-<ino>` (`proc_pidinfo`), rồi phân loại theo đường dẫn chương trình Windows | 2026-12-22 |
| ADR-012 | `winemac.so` vá cho Dock và tray của Steam | Proposed; spike được duyệt (CD-035); tuyến chọn theo CD-037 | E1: bản sao engine Sikarugir với `winemac.so` từ wine-10.0 + bản vá; phạm vi D1 + P-a2; ràng buộc C-1 (không DXMT/D3DMetal trên bản sao); mã nguồn LGPL trong `vendor/wine-winemac/` | 2026-12-23 |

Nguồn: docs/02-architecture/adr/README.md, docs/02-architecture/adr/ADR-001..ADR-012, docs/02-architecture/reports/ta/2026-12-23-winemac-metal-table-ruling.md

## 4.10 Thiết kế kỹ thuật theo hạng mục và báo cáo của TA

| Tech-design | Trạng thái ghi trong front matter | Ngày | Nội dung chính | ADR |
|---|---|---|---|---|
| UI-09 (Home) | draft | 2026-12-08 | thành phần Home, hàm thuần, ràng buộc cho Designer | ADR-001, ADR-002 |
| UI-39 | draft | 2026-12-11 | thu nhỏ scale toàn cục, khung chọn cố định, làm tối ô lân cận; ngân sách khung hình ≤ 16,7 ms | — |
| UI-PCART | draft | 2026-12-14 | ảnh ô cho game PC từ `pe_icon`, cache `.icon` | — |
| WIZ-ARCHIVE | draft | 2026-12-14 | job tệp nén, staging, hợp đồng IPC, huỷ, quét | ADR-004 |
| ZIP-ZSTD | draft | 2026-12-14 | đọc mục zstd (method 93) trong zip | — |
| BASE-RETRY | implemented (fb41290) | 2026-12-15 | dấu thất bại, log, thử lại, cabextract | ADR-005, ADR-006 |
| PC-QUICKEXIT-1 | approved-for-build | 2026-12-21 | thoát nhanh, hợp đồng `game-exited` | ADR-007 |
| STEAM-1 | approved-for-build | 2026-12-22 | Steam: cài, supervisor, thư viện, Play, thoát, gỡ; ba slice | ADR-008..011 |
| STEAM-KEYFOCUS-1 | ready | 2026-12-23 | nhường activation cho `org.winehq.wine` | không cần |
| PLAY-LOCK-01 | review | 2026-12-23 | `Overview.playing` (cộng dồn), installer khi game đang chạy | đề xuất không có ADR riêng, hoặc ADR-013 nếu PM muốn |

| Báo cáo TA | Ngày | Kết luận |
|---|---|---|
| `2026-12-10-torrent-design.md` | 2026-12-10 | trả lời kỹ thuật TOR-39, phác thảo slice, đề xuất ADR-003 |
| `2026-12-21-review-pc-quickexit-1.md` | 2026-12-21 | "Conforms", không có thay đổi bắt buộc |
| `2026-12-22-conformance-steam1-slice1.md`, `-slice2.md`, `-slice3.md` | 2026-12-22 | danh sách lệch so với thiết kế cho từng slice Steam; ở slice 3 các hợp đồng `play_steam_game` và `game-exited` khớp |
| `2026-12-23-winemac-metal-table-ruling.md` | 2026-12-23 | bảng `macdrv_functions` bị thiếu: chọn (b) chấp nhận khoảng trống với C-1, (c) song song xin mã nguồn Sikarugir, (d1) khi REQ-STEAM-21 cần; phạm vi vá D1 + P-a2 |

Nguồn: docs/03-design/*/tech-design.md, docs/02-architecture/reports/ta/

## 4.11 Thuộc tính chất lượng và ngân sách hiệu năng

### 4.11.1 Thuộc tính chất lượng

| Thuộc tính | Cách kiến trúc đáp ứng | Bằng chứng |
|---|---|---|
| Ổn định | core và game Wine chạy trong tiến trình riêng | SAD mục 3 |
| Kiểm thử được | port với fake; crate thuần được canh; core giả; self-test cửa sổ (`--window-selftest`, `--hw-selftest`) | SAD mục 7 |
| Hiệu năng game | cửa sổ OpenGL, ảnh giữ trên GPU với core phần cứng, âm thanh có luồng riêng và điều khiển tốc độ động (~60 ms), nhịp 60 fps theo timer | SAD mục 12; chưa đo ngân sách |
| Hiệu năng UI bên cạnh game | game ở tiến trình khác; job dài báo bằng sự kiện được điều tiết (4/s) | ADR-004 |
| An toàn dữ liệu | ghi và đổi tên nguyên tử, staging | ADR-004 |
| Khả chuyển | `directories`; adapter sau port; đường Wine chỉ macOS | SAD mục 6 |
| Tự động cài đặt | `SysMachine`, tự cài Wine và core | AGENT.md |
| Dễ sửa đổi | hệ máy và công thức khai báo bằng dữ liệu | ADR-001, ADR-002 |
| Bảo mật | tải về có pin và kiểm tra, update có chữ ký, giới hạn tệp nén | SAD mục 7 |
| Offline | chơi không cần mạng | SAD mục 2 |

### 4.11.2 Ngân sách hiệu năng trong các tech-design

| Hạng mục | Ngân sách | Cách đo | Đã đo? |
|---|---|---|---|
| WIZ-ARCHIVE `inspect_pc_archive` (18.773 mục) | < 2 s, không chặn UI | log; unit test 20.000 mục | test smoke |
| WIZ-ARCHIVE giải nén 17,6 GB | ≥ 150 MB/s | thời gian giữa sự kiện tiến độ đầu và cuối | chưa |
| WIZ-ARCHIVE huỷ | ≤ 5 s (hợp đồng REQ-WIZA-41) | test 2000 mục | 27 ms (zip), 64 ms (7z) ở bước 3a |
| WIZ-ARCHIVE bộ nhớ | ≤ 256 MB, phẳng | `/usr/bin/time -l` | chưa |
| BASE-RETRY lần chạy bình thường | 0 việc thêm | fake đếm số lần gọi | test |
| BASE-RETRY một verb | ≤ 900 s | fake với giới hạn rút ngắn | test |
| PC-QUICKEXIT-1 kiểm tra sau thoát nhanh | < 20 ms (Apple silicon), < 100 ms (Mac chậm nhất) | `Instant` trên fixture | do Engineer ghi |
| STEAM-1 probe khi khởi động | ≤ 30 ms trên luồng nền | dòng `steam.log` | chưa (release) |
| STEAM-1 `get_overview` | + ≤ 20 ms cho 200 manifest | test bị ignore, chạy release | debug khoảng 22 ms; release đạt |
| STEAM-1 Steam rảnh | ≤ 0,1 % một lõi | Activity Monitor, 5 phút | chưa |
| STEAM-1 khi game Steam chạy | ≤ 1 % một lõi; probe ấm ≤ 20 ms, probe mới ≤ 50 ms | `ps -o time=`, `real_probe_timing` | debug: 25,4 ms lạnh, 20,7 ms ấm (719 tiến trình) |
| STEAM-1 thoát | cửa sổ đóng ngay, tiến trình ≤ 35 s | R-4 | chưa |
| STEAM-KEYFOCUS-1 nhường activation | ≤ 10 ms, trần 250 ms | `log::debug!` | chưa |
| UI-39 kéo/trượt | không khung nào > 16,7 ms do Home | trace DevTools, `slowFrames.js` | chưa |
| PLAY-LOCK-01 `Overview.playing` | một mutex lock < 1 µs, clone < 200 byte | xem xét mã | — |

Ngân sách thời gian của STEAM-1 áp dụng cho build release trên máy Apple Silicon của stakeholder. Build debug dùng trần hồi quy 3x.

Nguồn: docs/02-architecture/ARCHITECTURE.md (mục 8), docs/03-design/WIZ-ARCHIVE/tech-design.md (mục 8), docs/03-design/BASE-RETRY/tech-design.md (mục 7), docs/03-design/PC-QUICKEXIT-1/tech-design.md (mục 7), docs/03-design/STEAM-1/tech-design.md (mục 9), docs/03-design/STEAM-KEYFOCUS-1/tech-design.md (mục 8), docs/03-design/UI-39/tech-design.md (mục 4), docs/03-design/PLAY-LOCK-01/tech-design.md (mục 4)

## 4.12 Rủi ro kỹ thuật và nợ kỹ thuật

| Mục | Vì sao quan trọng | Nguồn |
|---|---|---|
| R-01: CI tắt | lỗi trên Ubuntu và Windows không ai thấy | risks.md, SAD mục 10 |
| R-02: Wine chỉ được xác minh trên một máy | hành vi trên máy khác chưa biết | risks.md |
| Đường Windows trực tiếp chưa từng chạy trên Windows | một lời hứa trong gói Windows mà chưa ai kiểm tra | SAD mục 10 |
| `"csp": null` | không có phòng vệ nhiều lớp nếu webview từng nạp nội dung từ xa | SAD mục 10; SECURITY Q3 |
| Pin của bản tải bên thứ ba có thể cũ | file upstream bị đổi sẽ bị từ chối, nhưng pin không bao giờ được kiểm lại; mã bên thứ ba chạy với quyền người dùng | SAD mục 10 |
| Core không có hash; Road Rash không pin | toàn vẹn chỉ dựa vào HTTPS | SECURITY Q1, Q7 |
| `service.rs` rất lớn | khó review | SAD mục 10 |
| Render phần cứng tắt (`HARDWARE_RENDERER = false`) | đường OpenGL chưa được chứng minh với core thật trên mọi OS | SAD mục 10 |
| Ngân sách hiệu năng chưa đo | SAD chỉ nêu được ý định | SAD mục 10; 4.11.2 |
| Steam: client bên thứ ba sống lâu | một bản cập nhật Steam có thể làm engine đã pin không vẽ được, và không phát hiện được cửa sổ đen; thoát có thể mất tới 35 s; `SteamSetup.exe` đã pin sẽ cũ khi Valve thay | SAD mục 10; STEAM-1 mục 11 |
| ADR-012: `winemac.so` tự build | ABI phải khớp Sikarugir; thiếu bảng `macdrv_functions` (C-1); phải làm lại cho mỗi pin; nghĩa vụ LGPL | ADR-012; ruling 2026-12-23 |
| Ghi tệp không nguyên tử, `write_json` nuốt lỗi | tệp có thể bị rách và lỗi lưu không ai thấy | DATA-DICTIONARY Q-2 |
| 78 lệnh `fn` thường có thể chạy trên main thread và có I/O đĩa | đĩa chậm có thể làm đứng UI | INTERFACE-SPEC O-3, O-4 |
| Ba SVG cũ không khớp mã | người đọc bị dẫn sai về runner và âm thanh | SAD mục 11 |

Chưa xác minh (theo SAD): bundle, ký mã, chạy trên Windows/Linux, số đo hiệu năng; luồng Wine được mô tả từ mã chứ chưa chạy thật.

Nguồn: docs/02-architecture/ARCHITECTURE.md (mục 10, 11, "Not verified"), docs/06-governance/risks.md, docs/02-architecture/SECURITY-PRIVACY.md (Open questions), docs/02-architecture/DATA-DICTIONARY.md (mục 19), docs/02-architecture/INTERFACE-SPEC.md (mục 9), docs/03-design/STEAM-1/tech-design.md (mục 11), docs/02-architecture/adr/ADR-012-patched-winemac-for-steam-dock-and-tray.md

## 4.13 Điểm lệch và khoảng trống

So sánh tài liệu nguồn với nhau và với cấu trúc mã trên `main` (68672eb, 2026-12-23). Chương này chỉ ghi nhận, không sửa tài liệu nào.

| # | Điểm lệch | Chỗ |
|---|---|---|
| D-01 | SAD, ADR README, ADR-008..ADR-011, INTERFACE-SPEC 2.8, DATA-DICTIONARY 12.6 và SECURITY-PRIVACY đều ghi Steam là "accepted, not built". Nhưng mã Steam đã có trên `main` (slice 3 merge ở 35150c3, ghi sổ ở 6e20cfb) | docs/02-architecture/ARCHITECTURE.md mục 3, 4.1, 4.2, 5.4, 6, 9, 10; docs/02-architecture/adr/README.md; src-tauri/src/commands/steam.rs, steam_play.rs, steam_library.rs; crates/library/src/adapters/steam/; crates/core/src/steam.rs, steam_library.rs, steam_play.rs, crates/core/src/service/ |
| D-02 | INTERFACE-SPEC đếm 105 lệnh, 17 lệnh trong `launch.rs`. Mã có 115 `#[tauri::command]`: `launch.rs` có 19, thiếu `retry_pc_base` và `pc_base_status` (ADR-005, đã merge fb41290), cộng 8 lệnh Steam | docs/02-architecture/INTERFACE-SPEC.md mục 1, 2.2; src-tauri/src/commands/launch.rs |
| D-03 | INTERFACE-SPEC 2.4 ghi payload `pc-prepared` là `()` (null). ADR-005 và mã dùng `Prepared { base_step }` (`{baseStep}`) | docs/02-architecture/INTERFACE-SPEC.md mục 2.4; docs/02-architecture/adr/ADR-005-base-failure-record-and-log.md; src-tauri/src/commands/launch.rs:11-16 |
| D-04 | Dòng ADR-010 trong README ghi "7 Steam commands". INTERFACE-SPEC 2.8 và mã có 8 | docs/02-architecture/adr/README.md; docs/02-architecture/INTERFACE-SPEC.md mục 2.8 |
| D-05 | SAD mục 9 chỉ liệt kê ADR-001..ADR-010, thiếu ADR-011 (Accepted 2026-12-22) và ADR-012 (Proposed). SAD không nhắc tới bản sao engine Steam có `winemac.so` vá, CD-037 hay ràng buộc C-1 | docs/02-architecture/ARCHITECTURE.md mục 9; docs/02-architecture/adr/ADR-011-*.md, ADR-012-*.md |
| D-06 | Front matter của ADR README ghi nguồn là "ADR-001 to ADR-010" trong khi bảng có 12 dòng. Dòng ADR-008 vẫn tả probe theo "`WINEPREFIX`" (trạng thái có ghi bị thay một phần, nhưng cột Decision chưa đổi) | docs/02-architecture/adr/README.md |
| D-07 | SAD tự mâu thuẫn về cabextract: mục 2 ghi đã merge fb41290; mục 10 ghi "not merged yet, no constant in the code today". Mã có `CABEXTRACT_PIN`. Bảng pin ở SECURITY-PRIVACY mục 8 cũng thiếu dòng cabextract | docs/02-architecture/ARCHITECTURE.md mục 2, 10; docs/02-architecture/SECURITY-PRIVACY.md mục 8; crates/library/src/adapters/cabextract.rs:25 |
| D-08 | Tên tệp thiết kế Steam khác với mã. Thiết kế có `manifest.rs`, `game.rs`, `src-tauri/src/steam_watch.rs`. Mã có `vdf.rs`, `library.rs`, `play.rs`, `matching.rs`, `tie_macos.rs`, `probe.rs`, `guard.rs`, `registry.rs`, `log.rs`, và supervisor là `watch` trong `commands/steam.rs` | docs/02-architecture/ARCHITECTURE.md mục 4.2; docs/03-design/STEAM-1/tech-design.md mục 1; crates/library/src/adapters/steam/; src-tauri/src/commands/steam.rs:122 |
| D-09 | Sơ đồ lớp trong SAD vẽ `vuretro-runner` chỉ phụ thuộc `vuretro-play` (rồi tới core). `Cargo.toml` của runner còn phụ thuộc trực tiếp `vuretro-library`, `vuretro-core`, `vuretro-procon` | docs/02-architecture/ARCHITECTURE.md mục 12 "Layers"; crates/runner/Cargo.toml |
| D-10 | SAD mục 4.1 chưa có các module core mới: `quickexit.rs`, `storage.rs`, `steam_library.rs`, `steam_play.rs`, thư mục `service/`. SAD mục 10 ghi `service.rs` khoảng 2.350 dòng, trong khi tệp hiện có 2.589 dòng | docs/02-architecture/ARCHITECTURE.md mục 4.1, 10; crates/core/src/ |
| D-11 | DATA-DICTIONARY chưa ghi các tệp của ADR-005/006: `native/pc/<id>/winetricks.out`, `native/wine/winetricks-cache` (`W_CACHE`), `native/wine/tools/bin` (cabextract). Dấu `winetricks-failed:` trong `ready` cũng chưa được liệt kê (Q-13 còn mở) | docs/02-architecture/DATA-DICTIONARY.md mục 1, 12.2, 12.3; docs/02-architecture/adr/ADR-005-*.md, ADR-006-*.md |
| D-12 | DATA-DICTIONARY 12.6 ghi `steam.log` "bị cắt khi Steam khởi động". Mã xoay vòng sang `steam.log.1` (DEF-STEAM3-07, bb3174a). DD cũng còn ghi `setup.rs` "(planned)" và `steam_hidden.json` "accepted, not built", trong khi cả hai đã có | docs/02-architecture/DATA-DICTIONARY.md mục 1, 12.6; crates/library/src/adapters/steam/log.rs:51-54; crates/library/data/steam_hidden.json |
| D-13 | ADR-004 (Accepted) quyết định có khoá `.staging.lock` và đợt quét lúc khởi động, nhưng bước 3b chưa merge, và `resolve_pc_archive` chưa được xây (`job.rs:329`). README chỉ ghi "Accepted (2026-12-14)" mà không nói phần nào chưa xây | docs/02-architecture/adr/README.md; docs/02-architecture/DATA-DICTIONARY.md Q-14; crates/library/src/archive/job.rs:329 |
| D-14 | SECURITY-PRIVACY nằm trong `02-architecture` (nhà của TA) nhưng có `author-role: engineer` và dòng đầu `Role: engineer`; đang draft, chờ stakeholder duyệt | docs/02-architecture/SECURITY-PRIVACY.md |
| D-15 | Định dạng ADR không đồng nhất: ADR-001, ADR-002 không có front matter YAML, còn ADR-003..ADR-012 có | docs/02-architecture/adr/ADR-001-date-added-field.md, ADR-002-native-games-on-home.md |
| D-16 | Front matter của tech-design STEAM-1 là "approved-for-build" và của PC-QUICKEXIT-1 là "approved-for-build", dù cả hai đã merge. Mục 0 và 4 của STEAM-1 vẫn tả probe theo `WINEPREFIX` (có ghi chú bị thay bởi ADR-011) | docs/03-design/STEAM-1/tech-design.md; docs/03-design/PC-QUICKEXIT-1/tech-design.md |
| D-17 | PLAY-LOCK-01 thêm hợp đồng IPC cộng dồn `Overview.playing` (`PlayingView`) và đề xuất không có ADR riêng (dựa vào CD-036), trái với quy tắc "đổi hợp đồng thì cần ADR" nếu PM không duyệt ngoại lệ. INTERFACE-SPEC chưa có trường này (mã cũng chưa có) | docs/03-design/PLAY-LOCK-01/tech-design.md mục 2; docs/02-architecture/INTERFACE-SPEC.md |
| D-18 | SAD (2026-12-21), DATA-DICTIONARY, INTERFACE-SPEC (dữ kiện tại 61526d7, 2026-12-15) và SECURITY-PRIVACY (cây 2026-12-15) đều cũ hơn các merge STEAM-1, STEAM-KEYFOCUS-1 và BASE-RETRY. SAD mục 4.3, 4.4 và INTERFACE-SPEC chưa có `front.rs`, port `Activation` và lời gọi `yield_to_wine_now` của STEAM-KEYFOCUS-1 (TD nói không cần ADR, nhưng là thành phần mới của shell) | docs/02-architecture/ARCHITECTURE.md mục 12 "Layers"; docs/02-architecture/INTERFACE-SPEC.md; src-tauri/src/front.rs:39, 152 |
| D-19 | SECURITY-PRIVACY mục 4 liệt kê lệnh của app trong 8 tệp `commands/`, chưa có `steam.rs`, `steam_play.rs`, `steam_library.rs` | docs/02-architecture/SECURITY-PRIVACY.md mục 4; src-tauri/src/commands/ |

Khoảng trống chưa được tài liệu nào trả lời (đã ghi là câu hỏi mở trong nguồn): DATA-DICTIONARY Q-1..Q-17; SECURITY-PRIVACY Q1..Q9; INTERFACE-SPEC mục 10. Không có ngân sách hiệu năng nào cho đường chơi game console được đo (SAD mục 10).

Chương này được lập chỉ bằng cách đọc tài liệu và danh sách tệp mã. Không chạy chương trình, cargo hay npm nào. Số lệnh 115 được đếm bằng grep `#[tauri::command]` và khớp với số tên trong `generate_handler!` (`src-tauri/src/main.rs:135`).

Nguồn: docs/02-architecture/ARCHITECTURE.md, docs/02-architecture/DATA-DICTIONARY.md, docs/02-architecture/INTERFACE-SPEC.md, docs/02-architecture/SECURITY-PRIVACY.md, docs/02-architecture/adr/, docs/03-design/STEAM-1/tech-design.md, docs/03-design/PLAY-LOCK-01/tech-design.md, Cargo.toml, crates/runner/Cargo.toml, src-tauri/src/, crates/core/src/, crates/library/src/
