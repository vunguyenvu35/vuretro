---
id: REF-CH7-IMPLEMENTATION
status: draft
date: 2026-12-23
author-role: engineer
sources: [docs/08-implementation/DEVELOPMENT.md, docs/08-implementation/RELEASE.md, docs/08-implementation/templates/handoff-report.md, docs/08-implementation/templates/implementation-plan.md, docs/08-implementation/reports/engineer/, Makefile, Cargo.toml, package.json, src-tauri/Cargo.toml, src-tauri/tauri.conf.json, src-tauri/tauri.bundle.conf.json, .github/workflows/ci.yml, CHANGELOG.md, docs/09-user-guide/USAGE.md, docs/09-user-guide/PC-INSTALL.md, docs/09-user-guide/MACROS.md, docs/09-user-guide/NETPLAY.md, docs/09-user-guide/TROUBLESHOOTING.md, THIRD-PARTY-NOTICES.md, docs/04-wbs/backlog.md]
links: [docs/08-implementation/DEVELOPMENT.md, docs/08-implementation/RELEASE.md, docs/09-user-guide/USAGE.md, THIRD-PARTY-NOTICES.md]
---

# Chương 7 — Triển khai, phát hành và hướng dẫn sử dụng

Chương này tổng hợp các tài liệu nền của khâu triển khai (Engineer) và của hướng dẫn người dùng để làm bản đối chiếu. Đây là bản tóm lược, không thay thế tài liệu gốc: mọi con số, lệnh và trạng thái được chép từ tệp nêu ở dòng "Nguồn" cuối mỗi mục. Khi tài liệu gốc mâu thuẫn nhau, chương này không chọn bên nào mà ghi lại ở mục cuối "Điểm lệch và khoảng trống". Chương này không chạy lệnh build, test hay phát hành nào; trạng thái kiểm chứng là trạng thái mà các báo cáo đã ghi.

## 7.1 Công nghệ và cấu trúc kho mã

### Ngăn xếp công nghệ

| Lớp | Công nghệ | Phiên bản khai báo |
|---|---|---|
| Lõi và runner | Rust, workspace `resolver = "2"`, `edition = "2021"` | Rust stable (không ghim phiên bản cụ thể) |
| Vỏ ứng dụng desktop | Tauri 2 (`tauri`, `tauri-plugin-dialog`, `tauri-plugin-global-shortcut`, `tauri-plugin-updater`) | `version = "2"` |
| Giao diện | Svelte 5, Vite 6, `@sveltejs/vite-plugin-svelte` 5 | `svelte ^5.57.3`, `vite ^6.4.6` |
| CLI Tauri | `@tauri-apps/cli` | `^2.12.5` |
| Phông chữ đóng gói | Inter, JetBrains Mono, Space Grotesk, Press Start 2P (Fontsource) | `^5.3.0` |
| Kiểm thử UI | `node --test` (danh sách tệp test trong `package.json` `scripts.test`), ảnh chụp trang thật bằng `scripts/ui-shots.mjs` (Chrome/Brave headless) | Node 20+ theo `make setup`; CI dùng Node 22 |
| Mô phỏng console | Core libretro (fbneo, pcsx_rearmed, snes9x, mgba và các core khác) tải từ buildbot libretro | nightly, không ghim |
| Game Windows trên macOS | Wine (Wine Staging của Gcenx; Wine 10.0 Sikarugir), renderer `wined3d`, `dxvk`, `dxvk9`, `dxmt`, `d3dmetal` | xem mục 7.8 |

Phiên bản hiện tại của sản phẩm: **0.1.7** (đồng nhất trong `Cargo.toml` `[workspace.package]`, `package.json`, `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json`). Giấy phép của dự án: MIT. Định danh ứng dụng `dev.vuvn.vuretro`, tên hiển thị `Vuretro`.

### Các crate của workspace

| Crate (thư mục) | Tên gói | Vai trò (theo `description`) |
|---|---|---|
| `crates/core` | `vuretro-core` | Mô hình miền, use case và port; không có I/O riêng |
| `crates/library` | `vuretro-library` | Adapter cho các port của core: quét ROM, BIOS, lưu trữ, tiến trình, Wine |
| `crates/runner` | `vuretro-runner` | Runner chơi game: nạp một core libretro và chơi một game |
| `crates/play` | `vuretro-play` | Quy tắc và vòng lặp khung hình của một phiên chơi, sau các port |
| `crates/settings` | `vuretro-settings` | Thiết lập game dùng chung giữa runner và app |
| `crates/controls` | `vuretro-controls` | Cấu hình điều khiển dùng chung: thiết bị theo người chơi, phím gán |
| `crates/procon` | `vuretro-procon` | Đọc tay cầm Nintendo Switch Pro (và bản sao) trên macOS |
| `crates/libretro-sys` | `libretro-sys` | Kiểu FFI tối giản viết tay cho API libretro |
| `crates/test-core` | `vuretro-test-core` | Core libretro giả để kiểm thử runner (sọc màu và âm 440 Hz) |
| `src-tauri` | `vuretro-app` | Ứng dụng desktop Tauri; có `Cargo.lock` riêng, không nằm trong `members` của workspace gốc |

`[patch.crates-io]` thay `minifb` bằng bản vendored có vá ở `vendor/minifb`.

### Bố cục kho mã

| Đường dẫn | Nội dung |
|---|---|
| `crates/` | Mã Rust của workspace (bảng trên) |
| `crates/library/data/*.json` | Dữ liệu: công thức game PC `pc_games.json`, bản sửa đã biết `game_fixes.json`, danh sách cửa sổ `game_windows.json`, `game_desktops.json` |
| `src-tauri/` | Vỏ Tauri: lệnh, menu, cấu hình gói (`tauri.conf.json`, `tauri.bundle.conf.json`) |
| `ui/` | Mã Svelte (`ui/src/components`, `ui/src/lib`); Vite đặt `root: 'ui'`; `package.json` và `package-lock.json` nằm ở gốc kho |
| `scripts/` | `setup.sh`, `prepare-sidecar.sh`, `smoke.sh`, `ui-shots*.mjs`, `build-road-rash.sh`, `docs-linkcheck.mjs` |
| `cores/` | Script tải core (`fetch-cores.sh`, `fetch-offline.sh`, `fetch-downloads.sh`); core tải về vào `cores/bin/` |
| `vendor/` | Mã vendored (chỉ `minifb`) |
| `.github/workflows/` | `ci.yml`, `release.yml`, `audit.yml` |
| `.githooks/` | Hook pre-commit (`cargo fmt --all --check`) |
| `docs/` | Tài liệu đánh số theo vòng đời công việc (00 đến 09, không có 07) |

Nguồn: Cargo.toml, crates/*/Cargo.toml, src-tauri/Cargo.toml, src-tauri/tauri.conf.json, package.json, Makefile, scripts/setup.sh, .github/workflows/ci.yml, THIRD-PARTY-NOTICES.md, AGENT.md

## 7.2 Thiết lập môi trường phát triển

### Yêu cầu theo hệ điều hành

| Hệ điều hành | Yêu cầu ghi trong DEVELOPMENT.md | Ghi chú đối chiếu |
|---|---|---|
| macOS | Rust stable (`rustup update`), Xcode Command Line Tools | Makefile tự đặt `CXXFLAGS=-isystem <SDK>/usr/include/c++/v1` khi Command Line Tools thiếu header C++ (lỗi build `unrar_sys` "'new' file not found") |
| Windows | Rust stable (toolchain MSVC), Git Bash hoặc MSYS2 để chạy `make` và `fetch-cores.sh` | Makefile nhận diện MINGW/MSYS, dùng đuôi `.dll` |
| Linux | Rust stable và `sudo apt install libasound2-dev libudev-dev libx11-dev libxkbcommon-dev` | Job `app` của CI còn cài `libwebkit2gtk-4.1-dev libxdo-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev` (xem mục cuối) |

Node.js 20+ được `scripts/setup.sh` kiểm tra (không tự cài). Khóa ký cập nhật không cần cho phát triển.

### Cài trên máy mới

```bash
git clone git@github.com:vunguyenvu35/vuretro.git && cd vuretro
make setup    # Rust, kiểm tra Node 20+ và Xcode CLT (macOS), bật git hook pre-commit
make cores    # tải core fbneo, pcsx_rearmed, snes9x, mgba vào cores/bin/
make dev      # mở app; lần đầu biên dịch vỏ Tauri mất vài phút
```

Sau một `git pull` làm đổi `package-lock.json` hoặc `Cargo.lock`, `make dev` tự lấy phần mới (đích `node_modules` phụ thuộc `package.json`).

Những thứ không nằm trong kho, phải tự mang sang máy khác:

| Thứ gì | Ở đâu | Cách mang |
|---|---|---|
| Game và BIOS của người dùng | Nơi người dùng giữ; BIOS còn ở `<data dir>/system/` | Sao chép thư mục |
| Thư viện (yêu thích, thời gian chơi, tên, ảnh bìa, save) | `<data dir>` | Backup trong app (Settings), Restore trên máy kia |
| Khóa ký cập nhật | `~/.tauri/vuretro.key` trên máy đã tạo | Chỉ cần khi ký bản phát hành thủ công |

`<data dir>`: macOS `~/Library/Application Support/dev.vuvn.vuretro`, Windows `%APPDATA%\vuvn\vuretro\data`, Linux `~/.local/share/vuretro`. Đường dẫn Windows và Linux được suy từ quy ước thư viện `directories`, chưa chạy thử (TROUBLESHOOTING, câu hỏi mở 1).

### Biến môi trường dành cho phát triển và chẩn đoán

| Biến | Tác dụng |
|---|---|
| `VURETRO_RUNNER` | Chỉ định runner cho app; `make dev` mặc định đặt `target/release/vuretro-runner` |
| `RUST_LOG=debug` / `trace` | Log chi tiết; `trace` cho thấy lời gọi môi trường mà core dùng nhưng chưa được hỗ trợ |
| `VURETRO_WINEDEBUG` | Kênh debug của Wine cho lần chạy installer (mặc định `err+all`) và game (mặc định `-all`); log vào `logs/install-*.log` |
| `VURETRO_CORES_OFFLINE` | Thư mục chứa zip core để cài không cần mạng |
| `TAURI_SIGNING_PRIVATE_KEY` | Khóa ký gói cập nhật; khi có, `make app-build` tạo cả gói cập nhật đã ký |

### Gỡ lỗi thường gặp khi phát triển

- Cổng 1420 bận: một dự án Vite khác đang chạy (app dùng cổng dev cố định).
- Core không nạp: kiểm tra đuôi tệp đúng hệ điều hành (`.dylib`/`.dll`/`.so`) và kiến trúc (arm64 hay x86_64).
- Lỗi `load_game`: hầu như luôn do thiếu BIOS; chạy `make scan`.
- Không có ROM và màn hình (CI/SSH): `make screenshot`.
- Ảnh chụp UI cho cổng thiết kế: `npm run build`, rồi `node scripts/ui-shots.mjs --item <ITEM>` (UI thật đã build với backend giả, Chrome hoặc Brave headless, 1280x800; tự mở và đóng trình duyệt với hồ sơ tạm).

Nguồn: docs/08-implementation/DEVELOPMENT.md, Makefile, scripts/setup.sh, .github/workflows/ci.yml, docs/09-user-guide/TROUBLESHOOTING.md

## 7.3 Các lệnh chính

Mọi lệnh thông dụng nằm trong `Makefile`; gõ `make` để liệt kê (đích mặc định `help`). Biến có thể ghi đè: `ROM`, `CORE` (mặc định `fbneo`; nhận `fbneo|pcsx|snes|gba`), `SCALE` (mặc định 2), `ROMS` (mặc định `~/Games/roms`), `DIR`, `ARGS`.

| Lệnh | Việc làm (theo Makefile) |
|---|---|
| `make setup` | `scripts/setup.sh` rồi `make hooks` |
| `make hooks` | `git config core.hooksPath .githooks`: commit có Rust chưa format bị chặn (bỏ qua một lần bằng `--no-verify`) |
| `make dev` | Build runner bản release và test-core, rồi `npx tauri dev --additional-watch-folders crates` |
| `make dev-debug` | Như `dev` nhưng runner bản debug (build nhanh, chơi chậm) |
| `make app-build` | `prepare-sidecar.sh` rồi `npx tauri build --config src-tauri/tauri.bundle.conf.json`; không có khóa ký thì tắt gói cập nhật |
| `make demo` | Runner với core giả, không UI, không ROM; thoát bằng `Esc` |
| `make play ROM=… [CORE=…] [SCALE=…]` | Chơi game thật bằng runner release; `make run` là bí danh |
| `make options CORE=… ROM=…` | In mẫu tùy chọn core (`--list-options`) |
| `make cores` | Tải fbneo, pcsx_rearmed, snes9x, mgba vào `cores/bin/` |
| `make cores-offline [ARGS=--all]` | Lưu zip core vào `cores/offline/` để cài không mạng |
| `make downloads-offline` | Lưu bản Wine, DXVK, cnc-ddraw, winetricks (đã đối chiếu SHA-256) vào `cores/offline/downloads/` |
| `make check-bios DIR=…` | Cho biết mỗi tệp BIOS trong thư mục là gì |
| `make scan ROMS=…` | Quét thư mục ROM, in JSON game và trạng thái BIOS |
| `make build` / `make release` | `cargo build --workspace` (debug / release); không phải bước đóng gói |
| `make test` | `cargo test --all` |
| `make fmt` | `cargo fmt --all` |
| `make lint` | `cargo fmt --all --check` và `cargo clippy --all-targets -- -D warnings` |
| `make check` | `lint` + `test` |
| `make smoke` | Kiểm thử khói với core giả: video, save state, SRAM, tùy chọn core |
| `make screenshot` | Chạy 120 khung hình headless, ghi `target/shot.ppm` |
| `make ci` | `check` + `smoke` |
| `make clean` | `cargo clean` |

Lệnh UI (từ gốc kho): `npm test`, `npm run build`, `npm run check` (svelte-check), `npm run dev`.

Ví dụ chơi game thật:

```bash
make cores
cp neogeo.zip "<data dir>/system/"
make play ROM=~/Games/roms/neogeo/mslug.zip
make play CORE=pcsx ROM=~/Games/roms/psx/crash.chd SCALE=4
make scan ROMS=~/Games/roms
make options CORE=gba ROM=~/Games/roms/gba/metroid.gba > "<data dir>/config/mgba_libretro.cfg"
```

Phạm vi kiểm thử theo quy trình (CD-006): chỉ chạy các kiểm tra bao phủ tệp đã đổi. Rust: `cargo fmt --all --check` cộng clippy và test của crate đổi và các crate phụ thuộc trực tiếp; UI: test của thành phần đã chạm và `npm run build`; tài liệu: không chạy cargo hay npm. Bộ đầy đủ chỉ chạy khi người dùng yêu cầu "test all".

Nguồn: Makefile, package.json, docs/08-implementation/DEVELOPMENT.md, AGENT.md

## 7.4 Build và đóng gói

| Thành phần | Cách làm | Nguồn ghi |
|---|---|---|
| Sidecar runner | `scripts/prepare-sidecar.sh <triple>` build `vuretro-runner` bản release và đặt vào chỗ `externalBin` của Tauri mong đợi (`binaries/vuretro-runner`); macOS ghép arm64 và x86_64 bằng `lipo` | RELEASE.md mục 1 |
| Cấu hình gói | `tauri.conf.json` (`bundle.targets: "all"`) cộng `tauri.bundle.conf.json` (sidecar, danh mục Game, `createUpdaterArtifacts: true`) | Hai tệp cấu hình |
| Build cục bộ | `make app-build`: một gói cài đặt cho hệ điều hành đang chạy; thiếu `TAURI_SIGNING_PRIVATE_KEY` thì tắt gói cập nhật | Makefile |
| Build phát hành | Workflow `release.yml`: macOS `universal-apple-darwin`, Windows `x86_64-pc-windows-msvc`, Ubuntu 22.04 `x86_64-unknown-linux-gnu` | RELEASE.md mục 1 |

Gói đầu ra theo hệ điều hành (tên tệp lấy từ CHANGELOG 0.1.4 đến 0.1.7):

| Hệ điều hành | Tệp | Ký số |
|---|---|---|
| macOS (Apple Silicon và Intel) | `Vuretro_X.Y.Z_universal.dmg` | Chỉ ký và notarize khi có secret `APPLE_CERTIFICATE`; mọi bản đến 0.1.7 ghi "unsigned" |
| Windows | `Vuretro_X.Y.Z_x64-setup.exe`, `Vuretro_X.Y.Z_x64_en-US.msi` | Workflow không có bước ký Windows |
| Linux | `Vuretro_X.Y.Z_amd64.AppImage`, `.deb`, `.rpm` | Không có manifest Flatpak |

Cập nhật tự động: app chỉ cài gói khớp khóa công khai `plugins.updater.pubkey` trong `tauri.conf.json`; nguồn cập nhật là `releases/latest/download/latest.json` trên GitHub, chỉ tồn tại khi bản phát hành đã được publish (bản nháp thì mọi bản cài đều trả lời "đã là bản mới nhất"). Khóa riêng là secret `TAURI_SIGNING_PRIVATE_KEY`, không có mật khẩu.

```bash
export TAURI_SIGNING_PRIVATE_KEY="$(cat ~/.tauri/vuretro.key)"   # ký trên máy, không qua CI
make app-build
npx tauri signer generate -w ~/.tauri/vuretro.key                 # đổi khóa: bản đã cài sẽ từ chối cập nhật ký bằng khóa mới
```

CI (`ci.yml`, kích hoạt khi push lên `main` và khi có pull request) gồm hai job trên ma trận macOS, Windows, Ubuntu 22.04: job Rust (`cargo fmt --all --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --all`, kiểm thử khói runner) và job `app` (`npm ci`, `npm test`, `npm run build`, `cargo check --manifest-path src-tauri/Cargo.toml`). Theo chỉ thị thường trực của người dùng từ 2026-12-07, CI trên GitHub đang **tắt** cho đến khi người dùng yêu cầu build; mọi kiểm tra hiện chạy cục bộ.

Nguồn: docs/08-implementation/RELEASE.md, docs/08-implementation/DEVELOPMENT.md, Makefile, src-tauri/tauri.conf.json, src-tauri/tauri.bundle.conf.json, .github/workflows/ci.yml

## 7.5 Quy trình phát hành

### Ai quyết định

Số phiên bản, tag, đóng gói và publish là quyết định của người dùng (stakeholder). PM chuẩn bị checklist và ghi chú, không tự tag hay publish. RELEASE.md là bản PM đọc tệp trong kho ngày 2026-12-15, **Tester chưa kiểm**, và không có lần build, tag hay publish nào được chạy để viết nó.

### Lược đồ phiên bản

- Dạng `0.MINOR.PATCH`, tag `vX.Y.Z` (tag có chú thích). Đến nay chỉ số thứ ba tăng; chưa có quy tắc khi nào tăng số thứ hai hay lên 1.0.
- Phiên bản nằm ở `package.json`, `src-tauri/tauri.conf.json`, `src-tauri/Cargo.toml`, `Cargo.toml` gốc (`[workspace.package]`) và các lockfile (`Cargo.lock`, `src-tauri/Cargo.lock`, `package-lock.json`).
- Commit phát hành có tiêu đề `Release X.Y.Z: bump versions, changelog`; tag đặt trên commit đó.
- Updater chỉ cài phiên bản **cao hơn** bản đang cài.

### Checklist phát hành (tóm tắt RELEASE.md mục 3)

| Bước | Nội dung |
|---|---|
| A. Trước khi tăng phiên bản | Người dùng chọn số phiên bản và ngày; không còn hạng mục "In progress" thuộc bản này, không lỗi chặn hay lỗi nặng trên `main`; mục "Unreleased" của CHANGELOG chỉ gồm thay đổi đã merge sau PASS của Tester, mỗi dòng nói rõ cái gì đã và chưa kiểm; trạng thái mốc trong PLAN.md khớp thực tế |
| B. Kiểm tra Tester phải qua | Bản phát hành là một trạng thái của `main`, nên PM hỏi người dùng có chạy bộ đầy đủ không: `cargo test --workspace`, `cargo fmt --all --check`, `cargo clippy --all-targets -- -D warnings`; test và clippy của `src-tauri`; `npm test` và `npm run build`; `make smoke`; `cargo audit` khi `Cargo.toml`/`Cargo.lock` đổi |
| C. Tăng phiên bản và tag | Sửa các tệp phiên bản, đổi "Unreleased" thành `## X.Y.Z`, commit, PM push sau PASS; `git tag vX.Y.Z && git push origin vX.Y.Z` chỉ khi người dùng đồng ý và CI được bật để build |
| D. Đóng gói | `release.yml` build ba bộ tệp (bảng ở mục 7.4) |
| E. Ký và cập nhật | Gói cập nhật ký bằng `TAURI_SIGNING_PRIVATE_KEY`; ký macOS chỉ khi có `APPLE_CERTIFICATE`; chưa có ghi nhận đã thử cập nhật từ N lên N+1 |
| F. Sau khi build | Kiểm bản nháp có đủ ba bộ tệp và `latest.json`; cài thử một gói mỗi hệ điều hành với tới được; dán ghi chú phát hành; người dùng publish; PM cập nhật CHANGELOG, PLAN, backlog |

### Rollback

- Trước khi publish: xóa bản nháp; xóa tag nếu người dùng đồng ý (`git push origin :refs/tags/vX.Y.Z`, `git tag -d vX.Y.Z`).
- Sau khi publish: updater không hạ phiên bản; cách sửa là một bản vá mới cao hơn làm từ `main`, không viết lại lịch sử.
- Mất khóa ký: không ký được cập nhật nào nữa, mọi bản đã cài phải thay bằng tay.
- Chưa từng thực hiện hay thử rollback.

### Lịch sử phát hành

| Phiên bản | Ngày tag | Tóm tắt (theo CHANGELOG) |
|---|---|---|
| 0.1.0, 0.1.1 | 2026-11-18 | Bản đầu khi dựng workflow phát hành; 0.1.1 là bản đầu có gói macOS |
| 0.1.2 | 2026-11-18 | 21 hệ máy, cài core trong app, nhiều core mỗi hệ, slot save, rewind, CRT, cheat, tùy chọn core, nhận diện DAT, bộ sưu tập, ảnh bìa, UI điều khiển bằng tay cầm, thiết lập theo hệ máy và theo game. Chỉ SNES và GBA chơi được với ROM thử; gói chưa ký |
| 0.1.3 | 2026-11-18 | Như 0.1.2; app mang tên "Vuretro" ở cửa sổ, menu, Dock, trình cài |
| 0.1.4 | 2026-11-18 | Backup/restore, xuất CSV, nhận BIOS khi import, ảnh xem trước tốt hơn, sửa crash core arcade (MAME 2003-Plus) |
| 0.1.5 | 2026-11-19 | Xu arcade khi bấm Start, chế độ BIOS Neo Geo, tua nhanh và chậm, chơi tiếp chỗ cũ, toàn màn hình, lưới LCD, phím tắt tay cầm và rung, vá ROM (IPS, UPS, BPS) |
| 0.1.6 | 2026-11-19 | Scale2x, "Use the recommended look" theo hệ máy |
| 0.1.7 | 2026-11-19 | Help, About, Support (Ko-fi); chỉ mở liên kết của dự án |
| Unreleased | chưa tag | Hệ PC (Windows) qua Wine và các renderer, game native, trang Disk space, Home, wizard cài với file nén, bản sửa đã biết; theo CHANGELOG hiện tại còn có Steam (Set up Steam, thư viện Steam, Play qua Steam) và các bản sửa đến STEAM-KEYFOCUS-1 |

Việc tag nào đã thành bản phát hành được publish trên GitHub, kèm tệp nào, không được ghi trong kho (câu hỏi mở 5 của RELEASE.md).

### Câu hỏi mở cho người dùng (RELEASE.md)

1. Có tăng số thứ hai cho một mốc tính năng (như phần PC/Windows) không, và khi nào lên 1.0.
2. Secret `TAURI_SIGNING_PRIVATE_KEY` đã đặt chưa, và có bản sao khóa trong trình quản lý mật khẩu không.
3. Có tài khoản Apple Developer và chứng chỉ ký Windows không, hay chấp nhận gói chưa ký; kế hoạch Flatpak hoặc cửa hàng.
4. Có được xóa tag chỉ đẩy lên để thử một build hỏng không.
5. Tag nào có bản phát hành đã publish, kèm tệp nào.
6. Cổng phát hành là bộ đầy đủ hay kiểm tra theo phạm vi cộng một lần cài thử mỗi hệ điều hành.
7. Khi bật CI để phát hành, PM có được tự khởi động workflow hay người dùng tự đẩy tag.

Nguồn: docs/08-implementation/RELEASE.md, docs/08-implementation/DEVELOPMENT.md, CHANGELOG.md

## 7.6 Quy trình làm việc của Engineer

### Mẫu tài liệu

| Mẫu | Dùng khi | Các mục bắt buộc |
|---|---|---|
| `templates/implementation-plan.md` (id `SDP-<ID>`) | Cấp 2 (tính năng), trước khi code | 1. Phạm vi: yêu cầu, quy tắc, ADR, màn hình; 2. Cách làm: module chạm tới; thay đổi API, định dạng lưu trữ hay IPC (không có nếu chưa có ADR Accepted); 3. Thứ tự và ước lượng; 4. Test: test sẵn có cần chạy, test mới viết trước (đỏ); 5. Rủi ro, điểm cần spike; 6. Điều kiện bàn giao |
| `templates/handoff-report.md` (id `HANDOFF-<ID>-rN`) | Mỗi vòng bàn giao cho Tester | Dòng đầu nhánh, commit head, môi trường; dòng "Clean handoff (PRO-34)": `git status --porcelain` rỗng và kết quả test theo phạm vi trên bản `git archive` sạch của head; 1. Đã làm (theo yêu cầu); 2. Lệnh build, chạy, kiểm (sao chép được); 3. Kết quả tự kiểm: test, fmt, clippy (không phải xác nhận PASS); 4. Khoảng trống và mâu thuẫn của spec (không đổi giá trị mong đợi); 5. Chưa làm, giới hạn, chưa kiểm chứng (cái gì không chạy, trên hệ điều hành nào), rủi ro; 6. Vòng sửa lỗi |

Quy tắc cốt lõi: không spec thì không code; test viết trước và commit ở trạng thái đỏ, rồi mới tới code; `fmt` và `clippy -D warnings` sạch; Engineer không tuyên bố xong hay PASS, không merge, không sửa spec, thiết kế của TA hay ADR đã chấp nhận; lỗi ngoài phạm vi ghi vào backlog cho PM.

### Kho báo cáo Engineer

Thư mục `docs/08-implementation/reports/engineer/` có 82 tệp (trước chương này): 67 báo cáo bàn giao (handoff), 14 kế hoạch triển khai (plan) và 1 báo cáo spike. Kế hoạch có cho: UI-32, UI-PCART (3 bước), WIZ-ARCHIVE (bước 1, 3a, 4a, 5a), BASE-RETRY, PC-QUICKEXIT-1, STEAM-1 (3 lát cắt), STEAM-KEYFOCUS-1.

Nguồn: docs/08-implementation/templates/implementation-plan.md, docs/08-implementation/templates/handoff-report.md, docs/08-implementation/reports/engineer/, AGENT.md

## 7.7 Trạng thái triển khai theo hạng mục

Bảng dưới lấy từ báo cáo bàn giao mới nhất của mỗi hạng mục (ngày theo tên tệp). Cột "Trạng thái backlog" chép rút gọn cột State của `docs/04-wbs/backlog.md` ngày 2026-12-23; khi backlog không có dòng riêng thì ghi "không có dòng". Các báo cáo đều ghi "không phải xác nhận PASS"; chỉ Tester tuyên bố PASS.

### Thư viện, lưu trữ, thiết lập

| Hạng mục | Bàn giao cuối | Đã thay đổi | Chưa kiểm chứng | Trạng thái backlog |
|---|---|---|---|---|
| DEF-012 | 2026-12-07 r1 | `remove_one` yêu cầu installer xóa thư mục `native/pc/<id>` cho mọi game hệ Windows (cả game từ file nén hay ảnh đĩa) | Chưa thử trên game thật hay app thật; xóa game đang chạy không xử lý; hai mục cùng stem dùng chung một thư mục | Ghi "chờ Tester" (xem mục cuối) |
| STO-01 | 2026-12-07 r2 | DEF-001: từ chối dọn `engine-copies` khi một game đang chạy bằng các bản sao đó; DEF-002: nhãn "wine (fetched by the app)", thanh tỷ lệ kẹp 0–100%; DEF-003: thêm test | Trang chưa được xem trong cửa sổ; chỉ thử với tiến trình `sh` giả; Windows/Linux chỉ nhờ CI | Done (PASS r2) |
| STO-18 | 2026-12-07 r1 | Hộp xóa game Windows có cảnh báo save bị xóa theo; nhóm "Left behind by a removed game" với nút Clean | Chưa chạy trên thư mục dữ liệu thật; nhận biết "đang chạy" qua dòng lệnh tiến trình (`ps`); Windows/Linux chưa chạy | Ghi "chờ Tester" (xem mục cuối) |
| SET-13 | 2026-12-07 r1 | Settings tách sáu tab (`settingsTabs.js`), chỉ dựng tab đang mở, dải tab cố định | Trang thật chưa xem (bố cục, 1280x800, 720 px, vòng focus); gamepad, Tauri trên ba hệ điều hành; `svelte-check` không chạy | Merged (PASS tĩnh); các ca cần nhìn chưa kiểm |
| UI-12, UI-13 | 2026-12-08 r1 | `GameMeta.added_at` (0 = chưa biết), ghi một lần khi import; game native ghi `last_played`, `play_secs` | Chưa import thật, chưa thấy `library.json` thật; chỉ macOS; thời gian chơi native theo đồng hồ tường chưa có test | Done (merged sau PASS) |

### Giao diện: thanh bên, Home, công cụ thiết kế

| Hạng mục | Bàn giao cuối | Đã thay đổi | Chưa kiểm chứng | Trạng thái backlog |
|---|---|---|---|---|
| DES-16 | 2026-12-07 r1 | Cổng thiết kế trong `process.md`; công cụ `scripts/ui-shots.mjs` (+ `ui-shots.lib.mjs`, test) | Chỉ chụp vùng nhìn thấy; chỉ Chrome trên macOS, không phải cửa sổ Tauri (WebKit) | Selected |
| DES-17 | 2026-12-08 r7 | Nút gập thanh bên luôn hiện trong hàng thương hiệu; thanh cuộn phủ (`.navthumb`) để cột biểu tượng không lệch | Cửa sổ Tauri/WebKit chưa chạy; thanh cuộn phủ chưa được nhìn bằng mắt; cuộn bằng bàn phím chưa thử | Done (PASS r7), người dùng cần xem trong Tauri |
| UI-03, UI-05 | 2026-12-08 r2 | Rail ẩn số đếm trơ; tooltip cho mọi biểu tượng (`railtip.js`); DEF-002 căn tooltip theo phần nhìn thấy | Chưa chạy Tauri/WebKit, không có trình đọc màn hình, một máy | Done (PASS r2) |
| UI-06 | 2026-12-08 r1 | Bỏ hiệu ứng dịch 2 px khi hover trong rail | Chỉ Chrome headless; chưa Windows/Linux | Done (PASS) |
| UI-10 | 2026-12-08 r2 | Màu hover `--hover` (8% chữ trên nền); màu số đếm khi hover | Chỉ Chrome trên macOS; `color-mix()` trong WebKit chưa kiểm | Done (PASS r2) |
| UI-09 | 2026-12-09 (W3c r3) | Màn Home kiểu console: các module thuần W1–W2, `gameMenu.js` nối vào Library (W3a), vỏ điều hướng (W3b), Home thật với kệ, thanh trên, khối thông tin (W3c), pipeline ảnh hero (W4) | WKWebView/WebView2/WebKitGTK; Windows, Linux; GPU, tay cầm, ảnh bìa thật; VoiceOver; giao diện sáng | Selected |
| UI-15 | 2026-12-08 r1 | `MIN_COLOURS` 16→32, `MIN_MEAN_LUMA` 8→11 trong `homeHero.js` theo 172 ảnh thật | DEF-W4-02 (ảnh mềm tương phản thấp) chưa giải quyết do không có dữ liệu | Done (PASS) |
| UI-28 | 2026-12-09 r1 | Không đổi mã: thư viện người dùng không có ROM Game Boy, NES, Master System nên không đo được | Toàn bộ phép đo | New (chờ quyền người dùng) |
| UI-31 | 2026-12-09 r1 | App mở vào Home; toast cập nhật một lần; nền tối ngay khung đầu | Cửa sổ Tauri thật; Windows, Linux; tay cầm; cập nhật thật | Selected |
| UI-32 | 2026-12-09 r2 | Kéo kệ Home bằng chuột (`homeDrag.js`, `Shelf.svelte`) | Bắt con trỏ trong webview thật, Ctrl+click macOS, cảm ứng, 60 fps trên GPU thật | Selected |
| UI-39 | 2026-12-11 r1 | Khung chọn cố định, hằng số `TILE 184`, `PITCH 212`, `FOCUS_SCALE 1.12`, tỷ lệ tối thiểu 0.70 | Chi phí trên GPU yếu; Retina và không Retina | Selected; merged `8e5dfb6` |
| UI-40 | 2026-12-14 | Bộ lọc theo hệ máy trên Home; số "All" khớp kệ (chỉ thêm test ghim) | `tauri dev` chưa chạy; tay cầm thật; trình đọc màn hình; độ tương phản VS16 | Selected |
| UI-LAUNCHCARD-TEXT | 2026-12-14 | Thẻ thiết lập hiện câu dễ hiểu (`stepText`) thay cho đầu ra thô của winetricks | Không có cửa sổ thật, không chụp ảnh; giới hạn 3 dòng chưa làm | không có dòng State riêng |
| APP-IMPORTS-1 | 2026-12-22 r1 | `App.svelte` import `onPreparing`, `onPrepared`; test `appImports.test.js`; `ui-shots` báo lỗi khi trang có ngoại lệ chưa bắt | Chưa chạy app Tauri thật; tay cầm thật; chỉ macOS | Done (merged `fc1c461`) |
| DOC-14 | 2026-12-09 r1 | `docs/` chuyển sang bố cục đánh số | Văn bản nhắc tệp chỉ bằng tên trần chưa viết lại; chỉ macOS | Selected |

### Game Windows (Wine), cài đặt và file nén

| Hạng mục | Bàn giao cuối | Đã thay đổi | Chưa kiểm chứng | Trạng thái backlog |
|---|---|---|---|---|
| WIN-41 (GGST) | 2026-12-10 r2 | Điều tra cửa sổ GGST, dừng trước khi sửa | Hành vi nhảy giữa/góc chưa chụp được | In progress (merge một phần) |
| KC Ultimate Masters | 2026-12-11 (bổ sung r2) | `game_desktops.json`; mục KC trong `game_windows.json` với `"args": ["-win"]`; `OwnWindow.args` | Nút Play của chính app; nội dung cửa sổ dạng `-win`; lỗi crash ngắt quãng **chưa sửa** (2 trên 3 lần chạy) | không có dòng riêng |
| ZIP-ZSTD (BlazBlue zip) | 2026-12-14 r2 | Bật tính năng `zstd` của crate `zip`; test zip zstd tổng hợp | Chưa giải nén file thật 17,4 GB; zstd-sys chưa biên dịch trên Windows, Ubuntu; không chạy app, Wine | Merged `b7d3c1c`, mở cho tới khi người dùng giải nén thật |
| WIZ-ARCHIVE | 2026-12-14 (bước 0/1, 1b, 3a, 4a, 4a-fix, 5a, bật cờ) | Wizard PC nhận `.zip`, `.7z`, `.rar`: kiểm chỗ trống, tiến trình, giải nén an toàn và dừng được vào thư mục staging, quyết định installer/thư mục game/ảnh đĩa, UI wizard, `ARCHIVE_FORMATS_VISIBLE = true` | File nén thật; rar không có fixture nên vòng đọc header chưa chạy; Windows, Ubuntu; Wine và winetricks thật; hộp thoại chọn file macOS | Selected; bước 0/1 và 1b merged |
| UI-PCART | 2026-12-15 (bước 4/4a, bước 6 UI) | Biểu tượng game PC lấy từ exe (`tile_icon.rs` `judge`, `get_pc_icons`, `generate_pc_icons`); `ArtPlate.svelte` với biểu tượng hoặc chữ lồng | Không có cửa sổ thật; chưa ai nhìn biểu tượng game thật; game native không có trong API | Selected |
| BASE-RETRY | 2026-12-15 r1 (+ fmt) | Ghi lỗi từng verb winetricks, không chạy lại mỗi lần mở; log `native/pc/<game>/winetricks.out` (≤256 KiB); mục menu "Retry Windows components" | Wine, winetricks, cabextract thật; giới hạn 900 s mỗi verb trên mạng chậm | PASS r2, merged `fb41290`, chưa Done (chờ chạy BlazBlue thật) |
| Chẩn đoán cài đặt | 2026-12-16 r1 | Cài thất bại giữ log `logs/install-<id>-<time>.log`; installer chạy với `WINEDEBUG=err+all`; giới hạn thời gian theo tiến độ (600 s không đổi, tối đa 6 giờ) | Nguyên nhân gốc chưa biết; không chạy cài thật | không có dòng riêng |
| Engine và kênh debug | 2026-12-16 r1 | `VURETRO_WINEDEBUG` áp dụng cho lần chạy installer; phát hiện dòng crash trong log Wine | Không chạy installer hay Wine thật | không có dòng riêng |
| wineserver env | 2026-12-16 r1 | `wineserver` chạy với môi trường của engine; chờ `system.reg` tới 10 s | Không chạy Wine/Sikarugir thật | không có dòng riêng |
| Dòng engine | 2026-12-17 r1 | Dòng tiến trình đầu tiên nói engine Wine nào được dùng | Không cài thật | không có dòng riêng |
| Sparking ZERO D3D11 | 2026-12-17 r1 | Thử nghiệm: `args: ["-dx11"]`, dòng log renderer khi Play | Không chạy gì; chưa biết stub có chuyển `-dx11` | không có dòng riêng |
| PC-QUICKEXIT-1 | 2026-12-21 r1 | Game Windows tự thoát trong 15 s thì hiện thẻ giải thích (OnlineFix, Steam API, không rõ); dòng `[vuretro]` trong `native.log` | Không chạy Wine, game hay app; chỉ một máy Mac | Selected, cấp 2 |

### Steam

| Hạng mục | Bàn giao cuối | Đã thay đổi | Chưa kiểm chứng | Trạng thái backlog |
|---|---|---|---|---|
| STEAM-1 lát 1 | 2026-12-22 r2 | `core::steam`, adapter `steam` (chỉ macOS), sáu lệnh Tauri, `SteamDialog`, nhóm Steam trong Disk space; dừng được giữa lúc tải và trong bước Wine | Không chạy với Wine, Steam, CDN thật; hook thoát Cmd+Q chưa thử trên Mac thật | Selected |
| STEAM-1 lát 2 | 2026-12-22 r7 | Game Steam vào thư viện (khóa `steam:<appid>`), gỡ qua Steam, sự kiện `steam-games-changed`, ảnh bìa | Các điểm nối chờ lát 1 khi merge | Selected |
| STEAM-1 lát 3 | 2026-12-22 r10 | Play qua Steam (`steam_play`), nhận diện tiến trình game, Stop, `steam.log` xoay vòng | CPU trong game, thời gian dò tiến trình cần Steam và Spacewar chạy thật; Play qua app thật chưa thử | Selected; lát 3 merged theo git |
| STEAM-KEYFOCUS-1 | 2026-12-23 r1 | `src-tauri/src/front.rs`: nhường quyền kích hoạt cho Wine (macOS 14+), tối đa 250 ms | Không chạy game, Wine, Steam hay app; không có máy macOS 13; Windows/Linux chưa biên dịch | Awaiting test (merged, chờ người dùng nghiệm thu) |
| Spike ADR-012 (winemac) | 2026-12-23 | Build lại `winemac.so` từ wine-10.0 với bản vá Dock/tray (bước 1–4) | Không chạy gì (không Wine, Steam, tray, Dock); một máy Mac; tệp đang có chỉnh sửa chưa commit | thuộc STEAM-TRAY-1 (Selected) |

### Mẫu số chung của "chưa kiểm chứng"

Qua các bàn giao, những điểm lặp lại: (1) UI chỉ được kiểm bằng Chrome headless với backend giả, chưa trong cửa sổ Tauri thật (WKWebView, WebView2, WebKitGTK); (2) phần Wine/Steam chỉ thử với engine giả hoặc fake, chưa chạy trên game thật; (3) chỉ một máy macOS, Windows và Linux chưa build vì CI đang tắt; (4) chưa có tay cầm thật hay trình đọc màn hình.

Nguồn: docs/08-implementation/reports/engineer/ (các tệp `*-handoff-*.md`, `*-plan-*.md`, `2026-12-23-spike-winemac.md`), docs/04-wbs/backlog.md, CHANGELOG.md

## 7.8 Hướng dẫn sử dụng rút gọn

vuretro không kèm ROM hay BIOS và không tải chúng; người dùng tự nhập bản của mình. Theo USAGE.md, app hiện chạy từ bản checkout mã nguồn (`make setup`, `make cores`, `make dev`).

### Màn hình và thêm game

- App luôn mở vào **Home** (kệ ô game, nút **Play Game**/**Resume**, không thanh bên). `Esc` hoặc **B** trên tay cầm, hoặc **‹ Library**, để sang Library; quay lại Home bằng hàng **Home screen**, mục menu, hay `⌘⇧H`/`Ctrl+Shift+H`.
- Thêm game: kéo thả; **File ▸ Import Games…** (`⌘O`), **Import Folder…** (`⌘⇧O`); **Link ROM Folder…** đọc tại chỗ không sao chép. Game được **sao chép** vào thư viện, tệp gốc không bị đổi.
- Nhận diện hệ máy: tên thư mục thắng; rồi đuôi tệp riêng một hệ; `.zip`, `.7z`, `.rar` cần chọn hệ trong thanh bên trước khi import hoặc để trong thư mục mang tên hệ.
- Vá ROM IPS/UPS/BPS: chuột phải ▸ **Apply patch…** tạo bản sao đã vá, bản gốc giữ nguyên (chỉ game cartridge).

### Console: BIOS, chơi và phím tắt

| Hệ máy | Core | BIOS |
|---|---|---|
| Neo Geo | fbneo | `neogeo.zip` (bắt buộc) |
| PlayStation | pcsx_rearmed | `scph5501.bin`, `scph5500.bin`, `scph5502.bin` (tùy chọn) |
| Arcade (MAME) | mame2003_plus và khác | `pgm.zip` chỉ cho game PGM |
| SNES | snes9x | không |
| Game Boy Advance | mgba | `gba_bios.bin` (tùy chọn) |

BIOS thêm trong **Cores & BIOS**, nhận theo MD5. Core được tải lần đầu khi game cần; không có mạng thì dùng `make cores-offline`. Một lúc chỉ chạy một game. Hệ 3D (N64, PSP, GameCube, PS2, 3DS) tắt mặc định và **phiên bản này chưa vẽ được 3D**.

| Phím trong cửa sổ game | Tác dụng |
|---|---|
| `Esc` | Hỏi thoát; `Esc` lần nữa để thoát |
| `P`/`F3` | Tạm dừng |
| `F5`/`F7`, `F6` | Lưu/nạp state, đổi slot (10 slot) |
| `F2` | Reset |
| Giữ `Tab`, `F1`, `Shift+F1` | Tua nhanh, bật/tắt tua nhanh, chậm |
| Giữ `Backspace` | Rewind (khi bật trong Settings) |
| `F4`, `Shift+F4`, `Shift+F9` | CRT, lưới LCD, Scale2x |
| `F9`/`F10`, `Alt+Enter` | Thu/phóng cửa sổ, toàn màn hình |
| `F11`, `F12`, `F8` | Đổi đĩa, chụp màn hình, tắt tiếng |

Tay cầm: giữ **Select** rồi bấm nút khác (Start thoát, R1/L1 lưu/nạp, R2 tua nhanh, L2 rewind…). Game arcade cần xu (`5` hoặc `Right Shift`); tùy chọn **Insert a coin when Start is pressed** tắt mặc định. Rung hoạt động trên Windows và Linux, macOS chưa hỗ trợ.

Settings có sáu tab: Display, Gameplay, Sound, Data, Shortcuts, Help; ba tab đầu có hộp **Applies to** (mọi game, một hệ, một game). Tab Data có Backup (zip, không bao giờ gồm game, BIOS, core), Restore (lưu bản trước khi khôi phục vào `backups/`), Export CSV và Disk space.

### Game Windows (Wine, macOS)

- Ảnh đĩa `.iso` đặt trong thư mục `pc` (hay `windows`) được liệt kê là **PC (Windows)**. Play lần đầu tải Wine (khoảng 230 MB, đối chiếu SHA-256) và dựng game trong vài phút. Trên Mac Apple Silicon cần Rosetta 2. Save state, rewind và macro của vuretro không tác động tới game này.
- Wizard cài game Windows (bảy bước theo phần "What was built"): Introduction, Agreement (hỏi một lần mỗi máy), Advanced (phiên bản Windows, chế độ cửa sổ, renderer, phụ thuộc, engine), Requirements, Destination, Install+Configure, Summary. Nhận installer (`setup.exe`, `.msi`), ảnh đĩa `.iso` hoặc file nén `.zip`, `.7z`, `.rar`.
- File nén: cần chỗ trống khoảng bằng kích thước giải nén cộng max(5%, 500 MB); từ 2 GB có cảnh báo và hỏi trước khi hủy; `.rar` chỉ dừng được giữa các tệp. Không hỗ trợ: có mật khẩu, nhiều phần, chứa file nén khác, ảnh đĩa không phải `.iso`.
- Renderer gợi ý cho game Direct3D 10/11: chip Apple → `dxmt` (cần macOS 14+, chạy bằng engine Sikarugir); Mac GPU AMD/Intel → `wined3d`. Direct3D 9 giữ `wined3d`. D3DMetal không bao giờ được tải hay đóng gói; app tự tìm Game Porting Toolkit người dùng đã có và nhập vào.
- Xóa một game Windows xóa luôn Windows riêng của nó cùng save (hộp xác nhận nói rõ, không hoàn tác); installer, file nén hay ảnh đĩa gốc không bị đụng.
- Game native (như bản port Road Rash) nằm ở **Native games**, chạy như chương trình riêng.

### Steam (macOS)

Theo CHANGELOG (Unreleased) và PC-INSTALL: **Add games ▸ Set up Steam…** dựng Steam bản Windows tự động; người dùng đăng nhập trong cửa sổ của Steam; game Steam vào thư viện; Play qua Steam. Vấn đề đã biết: menu trên thanh menu của Steam không đóng được (STEAM-TRAY-1; cách tạm: bấm một mục menu, hoặc thoát Steam); tab Store báo "We are unable to reach the server" trên một số mạng (đặt DNS `1.1.1.1`, `8.8.8.8` trong System Settings; vuretro không tự đổi DNS).

### Macro và chiêu thức

- Loại macro: **Combo** (giữ để bấm nhiều nút cùng lúc), **Turbo** (2–30 lần/giây), **Sequence** (chuỗi bước, có **● Record**), **Move** (chỉ cho Neo Geo).
- Move viết theo ký hiệu game đối kháng: hướng là số bàn phím số khi nhân vật quay phải (`236P`, `623P`, `[4]6A`, `j.D`, `cr.B`); `,` là link, `>` là cancel; `x3` lặp lại.
- Ba cấp: mọi game Neo Geo, một game (kèm hồ sơ nhân vật), mọi game; một hồ sơ nhân vật được dùng tại một thời điểm.
- Macro nạp **khi game khởi động**: sửa xong phải đóng và mở lại game. Phím kích hoạt không được là `Esc`, `Tab`, `Backspace`, `P`, `F1`–`F12`.
- Phím chéo (Diagonal keys) trong Controls cho bàn phím không có numpad.

### Chơi mạng (netplay)

NETPLAY.md là **kế hoạch, chưa có mã**. Cách làm: rollback kiểu GGPO dùng crate `ggrs`; v1 là phòng 2 người trong LAN cho core 2D qua được kiểm tra tất định (dự kiến Neo Geo, SNES, NES, Genesis, GBA); ngoài phạm vi v1: Internet, 3–4 người, khán giả, vào giữa trận, 3D và PS1. Cổng dự kiến TCP 7845 (bắt tay), UDP 7846 (nút mỗi khung), UDP 7847 (quảng bá phòng). Sáu pha P0–P5, ước lượng khoảng 16 ngày công (chưa kiểm chứng). Các quyết định còn chờ: bắt đầu bằng P0, PIN mặc định, số người chơi, giao vận Internet (Steam hay WebRTC).

### Xử lý sự cố: các vấn đề hay gặp

| Hiện tượng | Cách xử lý |
|---|---|
| BIOS missing | Thêm BIOS trong Cores & BIOS; `make check-bios DIR=<thư mục>` cho biết từng tệp là gì |
| Core … not installed | Bấm **Install** trên thẻ hệ máy, hoặc `make cores` |
| Game không chạy, không thông báo | Đọc cuối `logs/runner.log` (thường thiếu BIOS hoặc tệp hỏng) |
| `.zip` không được thêm ("cannot tell which system") | Chọn hệ trong thanh bên rồi import lại |
| Game runner not found | `make build` rồi khởi động lại app |
| "Some Windows components were not added" | Game vẫn chạy thiếu thành phần; kết nối mạng rồi dùng **Retry Windows components**; log ở `<data>/native/pc/<game>/winetricks.out` |
| Game Windows đóng ngay sau khi mở | Thẻ nêu nguyên nhân (OnlineFix, không tới được Steam client, không rõ); log `<data>/logs/native.log` (bị ghi đè ở lần chạy sau) |
| Game Direct3D 10/11 không chạy trên Mac GPU AMD/Intel | App tự chọn `wined3d`; có thể đổi renderer trong chi tiết game |
| Thư mục ẩn `native/pc/.arc-<job>` sau crash khi giải nén | Giới hạn đã chấp nhận; đóng app, chuyển thư mục ra ngoài `native/pc/` |
| Tiếng rè, giật | Bật **Smooth motion**; chạy với `RUST_LOG=debug` |

Đặt lại an toàn: thoát app, sao lưu `saves/`, **đổi tên** tệp cần đặt lại (ví dụ `settings.json` thành `settings.json.old`) thay vì xóa; không xóa cả thư mục dữ liệu. Báo lỗi qua **Help ▸ Report an Issue…**, kèm phiên bản, hệ điều hành, chip, game, và cuối `runner.log` hoặc `native.log`; không đính ROM, BIOS hay thông tin có mật khẩu.

Nguồn: docs/09-user-guide/USAGE.md, docs/09-user-guide/PC-INSTALL.md, docs/09-user-guide/MACROS.md, docs/09-user-guide/NETPLAY.md, docs/09-user-guide/TROUBLESHOOTING.md, CHANGELOG.md

## 7.9 Giấy phép bên thứ ba

THIRD-PARTY-NOTICES.md là **bản nháp chờ người dùng duyệt**, lập từ manifest và lockfile ngày 2026-12-15; không phải ý kiến pháp lý và chưa gom đủ văn bản giấy phép.

| Nhóm | Tóm tắt |
|---|---|
| Dự án | vuretro (mọi crate workspace và `vuretro-app`) 0.1.7, MIT (CD-022) |
| Mã vendored | `minifb` 0.27.0, MIT OR Apache-2.0, có một bản vá ở `src/native/macosx/MacMiniFB.m` |
| Crate Rust | 678 cặp tên–phiên bản trong hai lockfile; nhóm lớn nhất `MIT OR Apache-2.0` (268), `MIT` (143); **78 crate chưa xác định giấy phép** (mã nguồn không có trong cache offline, chủ yếu phụ thuộc Windows/Linux/Android của Tauri) |
| Cần chú ý | `MPL-2.0` (5 crate, copyleft theo tệp); `MIT OR Apache-2.0 OR LGPL-2.1-or-later` (2, chọn nhánh permissive); `CDLA-Permissive-2.0` (1, dữ liệu chứng chỉ gốc); `unrar`/`unrar_sys` biên dịch mã UnRAR có giấy phép riêng |
| npm đóng gói vào UI | 6 gói: bốn phông Fontsource (OFL-1.1), `@tauri-apps/api` và `@tauri-apps/plugin-dialog` (MIT/Apache-2.0); 101 gói công cụ build không đóng gói |
| Tải lúc chạy, không đóng gói | Core libretro (nightly, không ghim, giấy phép từng core chưa ghi, có core GPL hoặc phi thương mại); Wine Staging 11.21 (ghim SHA-256, giấy phép chưa ghi trong kho); DXVK macOS v1.10.3 (zlib); DXMT v0.80 (zlib); cnc-ddraw v7.1.0.0 (MIT); winetricks 20240105 (LGPL); cabextract 1.12 do dự án build; Sikarugir Wine 10.0 (LGPL); thư viện Wineskin (chưa xác định); bản port Road Rash (chưa xác định) |
| Không bao giờ tải hay đóng gói | Game Porting Toolkit của Apple (D3DMetal), ROM, BIOS |
| UnRAR | Tính năng `rar` bật mặc định; giấy phép UnRAR cấm dùng mã để làm trình nén tương thích RAR; vuretro chỉ đọc RAR. Có tắt được bằng `--no-default-features`. Việc phát hành dưới MIT có ổn không còn mở (LIC-UNRAR, LIC-UNRAR-NOTE) |

Hạng mục còn mở: DOC-16.9a (gom văn bản giấy phép và dòng bản quyền), DOC-16.9b (giải 78 giấy phép chưa biết bằng `cargo metadata` có mạng), kiểm tra giấy phép các thành phần tải về và Wine với nguồn gốc, LIC-UNRAR.

Nguồn: THIRD-PARTY-NOTICES.md, docs/08-implementation/reports/engineer/2026-12-14-handoff-blazblue-zip-r2.md

## Điểm lệch và khoảng trống

Các điểm dưới đây chỉ được ghi lại, không sửa tài liệu gốc. Mỗi dòng nêu đường dẫn hai phía.

### Giữa DEVELOPMENT.md, Makefile, CI và tệp gói

| # | Điểm lệch | Đường dẫn |
|---|---|---|
| 1 | Hướng dẫn phát hành chỉ nêu tăng `version` ở `package.json` và `tauri.conf.json`; thực tế bản 0.1.7 đổi thêm `src-tauri/Cargo.toml`, `Cargo.toml` gốc và ba lockfile. RELEASE.md đã ghi nhận DEVELOPMENT.md lỗi thời ở điểm này | docs/08-implementation/DEVELOPMENT.md ("Releasing"); docs/08-implementation/RELEASE.md mục 2 |
| 2 | Mục "Play a real game" ghi `make cores` chỉ tải fbneo + pcsx_rearmed; Makefile và bảng lệnh nói bốn core (thêm snes9x, mgba) | docs/08-implementation/DEVELOPMENT.md; Makefile (`cores`) |
| 3 | Save state được ghi `<rom>.state1..4`; USAGE và TROUBLESHOOTING nói 10 slot (`.state1` … `.state10`) | docs/08-implementation/DEVELOPMENT.md ("Saves and core options"); docs/09-user-guide/USAGE.md mục 9; docs/09-user-guide/TROUBLESHOOTING.md mục 1 |
| 4 | Yêu cầu Linux chỉ liệt kê `libasound2-dev libudev-dev libx11-dev libxkbcommon-dev`; job `app` của CI cần thêm `libwebkit2gtk-4.1-dev libxdo-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev` để build app Tauri; bảng Setup cũng không nhắc Node | docs/08-implementation/DEVELOPMENT.md ("Setup"); .github/workflows/ci.yml (job `app`) |
| 5 | Mục CI nói CI chạy `fmt`, `clippy`, `test`, smoke và `make ci` "same as GitHub Actions"; `ci.yml` còn có job `app` (`npm test`, `npm run build`, `cargo check` của `src-tauri`) mà `make ci` không chạy. DEVELOPMENT.md cũng không nói CI đang tắt (RELEASE.md có) | docs/08-implementation/DEVELOPMENT.md ("CI", bảng lệnh); Makefile (`ci`); .github/workflows/ci.yml; docs/08-implementation/RELEASE.md |
| 6 | Bảng lệnh lặp lại `CORE=fbneo|pcsx|snes|gba` hai lần ở dòng `make play` và ghi `[CORE=fbneo\|pcsx]`; thiếu `make setup`, `make run`, `make downloads-offline`, `make check-bios` có trong Makefile | docs/08-implementation/DEVELOPMENT.md ("Command reference"); Makefile |
| 7 | Node: `setup.sh` và DEVELOPMENT yêu cầu Node 20+; CI và release dùng Node 22 (không mâu thuẫn trực tiếp, nhưng chưa có phiên bản Node ghim chung) | scripts/setup.sh; .github/workflows/ci.yml; .github/workflows/release.yml |
| 8 | Quick start mô tả `make dev` là "the app: Library, Cores & BIOS, Controls", trong khi app hiện mở vào Home (UI-31) | docs/08-implementation/DEVELOPMENT.md ("Quick start"); docs/09-user-guide/USAGE.md mục 1 |
| 9 | `.PHONY` của Makefile thiếu `hooks`, `check-bios`, `dev-debug` (vô hại về hành vi, chỉ là vệ sinh mã) | Makefile |

### Giữa RELEASE.md, CHANGELOG và hướng dẫn người dùng

| # | Điểm lệch | Đường dẫn |
|---|---|---|
| 10 | USAGE nói app "is run from a source checkout for now", trong khi RELEASE.md và CHANGELOG liệt kê gói cài đặt cho ba hệ điều hành từ 0.1.1/0.1.4; việc gói nào đã được publish thì không ghi trong kho | docs/09-user-guide/USAGE.md mục 1; docs/08-implementation/RELEASE.md mục 3D, 7 |
| 11 | Bảng lịch sử của RELEASE.md (2026-12-15) tóm tắt "Unreleased" không có Steam; CHANGELOG hiện tại đã có Steam và các bản sửa sau đó | docs/08-implementation/RELEASE.md mục 7; CHANGELOG.md |

### Trong và giữa các tài liệu hướng dẫn người dùng

| # | Điểm lệch | Đường dẫn |
|---|---|---|
| 12 | USAGE nói winetricks dùng bản trên máy và hướng dẫn `brew install winetricks`; TROUBLESHOOTING và CHANGELOG nói công cụ trợ giúp được app tự tải, "no manual install, no Homebrew"; THIRD-PARTY-NOTICES nói winetricks 20240105 được ghim và tải, bản của người dùng được dùng trước nếu có | docs/09-user-guide/USAGE.md ("PC (Windows) games"); docs/09-user-guide/TROUBLESHOOTING.md mục 3; THIRD-PARTY-NOTICES.md mục 4 |
| 13 | USAGE nói công thức dùng `"renderer": "dxvk"` cho game Direct3D 10/11; PC-INSTALL nói DXVK không vẽ được Direct3D 10/11 trên Mac (MoltenVK không có geometry shader) và gợi ý `dxmt` hoặc `wined3d` | docs/09-user-guide/USAGE.md ("PC (Windows) games"); docs/09-user-guide/PC-INSTALL.md ("Renderers") |
| 14 | PC-INSTALL ghi "Game stores and their clients (Steam, …): out of scope" ở mục Not goals, nhưng cùng tệp có mục "Steam" và STEAM-1 đã được triển khai (CD-027) | docs/09-user-guide/PC-INSTALL.md ("Goal and non-goals", "Steam"); docs/04-wbs/backlog.md (STEAM-1) |
| 15 | PC-INSTALL: "What was built" nói wizard có bảy bước, bảng "The wizard" vẫn liệt kê tám bước; tiêu đề `### Installers` rỗng (nội dung file nén chen vào giữa) | docs/09-user-guide/PC-INSTALL.md |
| 16 | USAGE không có mục Steam; hướng dẫn Steam cho người dùng chỉ có trong PC-INSTALL (một tệp mở đầu bằng "Plan") và CHANGELOG | docs/09-user-guide/USAGE.md; docs/09-user-guide/PC-INSTALL.md ("Steam") |
| 17 | Bảng phím của USAGE mục 5 bị một dòng trống cắt trước `F11`, nên hai dòng `F11`, `F12` không còn thuộc bảng khi hiển thị; mục 8 lặp lại dòng "Game sound and Volume" | docs/09-user-guide/USAGE.md mục 5, 8 |
| 18 | NETPLAY nằm trong thư mục hướng dẫn người dùng nhưng là kế hoạch chưa có mã; mục 1 ghi `ggrs` 0.13.0, mục 18 ghi lần tra sau chỉ thấy 0.12.0 (tài liệu tự đánh dấu mâu thuẫn) | docs/09-user-guide/NETPLAY.md mục 1, 18 |
| 19 | Đường dẫn dữ liệu Windows/Linux chỉ suy từ quy ước, chưa chạy; TROUBLESHOOTING còn nêu khả năng khác `%APPDATA%\dev.vuvn.vuretro` | docs/09-user-guide/TROUBLESHOOTING.md (câu hỏi mở 1); docs/08-implementation/DEVELOPMENT.md |

### Giữa báo cáo bàn giao, backlog và git

| # | Điểm lệch | Đường dẫn |
|---|---|---|
| 20 | Backlog ghi DEF-012 và STO-18 "awaiting the Tester" trên nhánh worktree, trong khi git có commit báo cáo test PASS (`ccaf1ab` DEF-012, `ef0b500`/`2489990` STO-18) và PC-INSTALL mô tả cả hai như đã có; cả hai commit PASS đều nằm trong lịch sử của `main` (`git merge-base --is-ancestor`). Trạng thái backlog của hai dòng này lỗi thời | docs/04-wbs/backlog.md; docs/09-user-guide/PC-INSTALL.md ("What was built") |
| 21 | Tệp `2026-12-21-handoff-pc-quickexit-1.md` có `id: HANDOFF-PC-QUICKEXIT-1-r2` nhưng tiêu đề "r1"; một số bàn giao (BlazBlue zip, UI-40 all-count, wiz-archive-flag, zip-picker, launchcard, base-retry-fmt, engine-line, sparking-dx11) không có front matter, trái với quy ước tài liệu | docs/08-implementation/reports/engineer/ |

### Những gì chương này không kiểm chứng

- Không chạy lệnh `make`, `cargo`, `npm` hay workflow nào; mọi trạng thái build, test, phát hành là trạng thái các tài liệu nguồn đã ghi.
- Không đối chiếu nội dung từng bàn giao với mã hiện tại trên `main`; cột "Trạng thái backlog" chép từ backlog, không kiểm với git (trừ điểm 20).
- Bàn giao được đọc qua front matter, tiêu đề và các mục "Done"/"Not verified"; không đọc đầy đủ cả 82 tệp.
- `docs/08-implementation/reports/engineer/2026-12-23-spike-winemac.md` có chỉnh sửa chưa commit; chương này chỉ đọc bản trên đĩa và không đụng vào tệp đó.

Nguồn: docs/08-implementation/DEVELOPMENT.md, docs/08-implementation/RELEASE.md, Makefile, package.json, scripts/setup.sh, .github/workflows/ci.yml, .github/workflows/release.yml, CHANGELOG.md, docs/09-user-guide/USAGE.md, docs/09-user-guide/PC-INSTALL.md, docs/09-user-guide/NETPLAY.md, docs/09-user-guide/TROUBLESHOOTING.md, THIRD-PARTY-NOTICES.md, docs/04-wbs/backlog.md, docs/08-implementation/reports/engineer/
