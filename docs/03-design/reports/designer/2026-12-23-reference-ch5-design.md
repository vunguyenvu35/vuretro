---
id: REF-CH5-DESIGN
status: draft
date: 2026-12-23
author-role: designer
sources: docs/03-design/UI.md; docs/03-design/SCREEN-INVENTORY.md; docs/03-design/*/screen-spec*.md (BASE-RETRY, DES-17, PC-QUICKEXIT-1, PLAY-LOCK-01, SET-13, STEAM-1, STO-18, UI-03, UI-06, UI-09, UI-10, UI-32, UI-39, UI-40, UI-LAUNCHCARD, UI-PCART, WIZ-ARCHIVE); docs/03-design/reports/designer/*.md; docs/assets/brand/README.md; docs/04-wbs/backlog.md (state column only); ui/src/app.css and ui/src/lib/systems.js (read only, to check two token claims); git log of main (read only). Tech-design files are not covered (the TA's chapter).
links: docs/03-design/UI.md, docs/03-design/SCREEN-INVENTORY.md, docs/assets/brand/README.md
---
# Chương 5 — Thiết kế giao diện

## 5.1 Phạm vi và cách đọc

Chương này tổng hợp tài liệu thiết kế giao diện của vuretro để đối chiếu: quy tắc chung, thương hiệu, danh mục màn hình, luồng điều hướng, và tóm tắt từng hạng mục đã có screen spec. Chương không thay thế tài liệu gốc; khi hai nơi khác nhau, tài liệu gốc của hạng mục (screen spec) là nguồn, và chỗ lệch được ghi ở mục cuối.

| Quy ước | Ý nghĩa |
|---|---|
| Id hạng mục | Theo `docs/04-wbs/backlog.md` (ví dụ `UI-09`, `STEAM-1`) |
| Id màn hình | `SC-` màn hình đầy đủ, `PN-` panel, `DL-` dialog, `OV-` overlay (theo SCREEN-INVENTORY) |
| Tiêu chí | Mã kiểm thị giác của từng spec (`V`, `VF`, `VS`, `VD`, `VW`, `VQ`, `VST`, `VW-PL`, `VW-BR`, `VW-PCART`, `VW-LC`, `C`/`T`) |
| `u` | Đơn vị thiết kế của Home: 1 px ở 1080p nhân với `--u` |
| Nhãn UI | Giữ nguyên tiếng Anh như trong app (ví dụ "Play Game", "Set up Steam…") |

Giới hạn chung của bằng chứng: mọi ảnh "real" là trang thật chạy trong Chrome headless với mock backend (`node scripts/ui-shots.mjs`), không phải cửa sổ Tauri thật; nhiều hạng mục còn chờ stakeholder xem trên máy thật. App chỉ có theme tối (`color-scheme: dark`).

Nguồn: docs/03-design/UI.md; docs/03-design/SCREEN-INVENTORY.md; docs/03-design/UI-09/screen-spec.md (mục 2, "Light theme")

## 5.2 Nguyên tắc thiết kế

| Nguyên tắc | Nội dung | Ví dụ áp dụng |
|---|---|---|
| Không thừa, không rối | Mỗi sự kiện chỉ xuất hiện một lần; không thêm thanh, badge hay mẹo khi thông tin đã có trên màn hình | Home: tiêu đề và "Last played" chỉ một lần; "Play from the start" chỉ trong menu "…" khi có save state (UI-09). Rail: không số đếm trên icon (UI-03) |
| Tự động, không cấu hình tay | Phát hiện máy và trạng thái rồi tự chọn; lựa chọn tay chỉ là override | Blur của Home tự tắt khi khung hình chậm hoặc reduced motion, không có công tắc trong Settings (UI-09) |
| Không dùng màu đơn độc cho trạng thái | Trạng thái luôn có hình hoặc chữ đi kèm | Blocked = icon khóa + "Unavailable"; tab chọn = đậm + nền + gạch chân; badge "Playing" = chấm + chữ (PLAY-LOCK-01) |
| Một vòng focus cho mọi thứ | Một quy tắc vòng focus; phần tử được focus cũng to lên, không chỉ có vòng | Khe tối `max(2px,3u)` rồi `max(3px,4u)` màu `--accent` (UI-09, UI-39) |
| Một nút Stop mỗi view | Không có hai điều khiển dừng game trên cùng màn hình | Home: pill "Stop game"; nơi khác: nút Stop của banner (PLAY-LOCK-01) |
| Hành động phá hủy ở vị trí focus mặc định phải hỏi trước | Xác nhận với tông danger, focus mặc định ở lựa chọn an toàn | "Keep playing" được focus trong hộp Stop (PLAY-LOCK-01); Cancel được focus trong hộp Remove/Clean (STO-18) |
| Không che Play | Thông báo về một lần chạy nằm ở chỗ phản hồi của lần chạy đó, giữ khi điều nó nói còn đúng, không che nút Play | Thẻ quick exit thay chỗ banner Playing (PC-QUICKEXIT-1) |
| Kệ chỉ xuất hiện khi có nội dung | Continue card, nhóm "Left behind…", nhóm Steam ở Disk space chỉ có khi có dữ liệu | STO-18, STEAM-1, PN-03 |
| Không sao chép sản phẩm khác | Sản phẩm tham chiếu chỉ để hiểu chức năng; logo Valve không dùng | STEAM-1 dùng glyph cửa hàng chung |

Nguồn: docs/03-design/UI.md; docs/03-design/UI-09/screen-spec.md; docs/03-design/UI-03/screen-spec.md; docs/03-design/PLAY-LOCK-01/screen-spec.md; docs/03-design/PC-QUICKEXIT-1/screen-spec.md; docs/03-design/STO-18/screen-spec.md; docs/03-design/STEAM-1/screen-spec.md

## 5.3 Quy tắc giao diện

### 5.3.1 Màu và token

| Token | Giá trị | Dùng cho |
|---|---|---|
| `--bg` | `#090B10` | Nền trang |
| `--surface` / `--surface-2` | `#0F121A` / `#131724` | Card, sidebar / nút, hàng active |
| `--border` | `#1C2130` | Viền, đường chia |
| `--text` / `--muted` / `--faint` | `#E8EAF0` / `#8B93A7` / `#737B94` | Chữ chính / mô tả / gợi ý (`--faint` 4.45:1 trên `--surface`, dưới 4.5) |
| `--text-2` | `#C4CAD8` | Chữ phụ trên ảnh nền Home (4.5:1 trên scrim tối nhất); `--muted` không đủ trên artwork |
| `--accent` | `#FFB347` | Nút chính, tab chọn, vòng focus, switch bật |
| `--hover` | 8 % `--text` trong `--surface` (rgb 32,35,43; 1.19:1) | Nền hover của sidebar (UI-10), khác nền active |
| `--ok` / `--bad` | `#9BE36B` / `#FF7A7A` | Pill "Saved" / khối cảnh báo đỏ, viền thông báo lỗi |
| `--brand-magenta` | `#FF4F8B` | Ô "picture look" trong Settings, cảnh thương hiệu |

Màu theo hệ máy (giống nhau ở Home, ô Library và rail): Neo Geo amber, PlayStation cyan `#5AD1FF`, SNES tím `#B79CFF`, GBA xanh lá `#9BE36B`, Windows xanh `#6EA8FE` (5.25:1 trên ô, 7.75:1 trên `--surface`; D16).

Nguồn: docs/03-design/UI.md ("Style"); ui/src/app.css (dòng 5-17, chỉ đọc); docs/03-design/UI-10/screen-spec.md; docs/03-design/UI-09/screen-spec.md (V88-V95)

### 5.3.2 Chữ

| Vai trò | Font | Quy tắc cỡ |
|---|---|---|
| Tiêu đề | Space Grotesk | Home: 40 design px; Settings heading 28 px |
| Thân | Inter | Home: 24 design px; desktop: 13-14 px |
| File, phím | JetBrains Mono | Kích thước, đường dẫn, phím tắt |
| Tên trên bìa | Press Start 2P | Tiêu đề trên cover |

Quy tắc đọc (sửa theo CD-016 Q3): từ 1920 x 1080 trở lên, chữ thân ít nhất 24 px ở 1080p (quy tắc TV); cửa sổ nhỏ hơn: chữ thân ít nhất 16 px, chữ nhỏ nhất ít nhất 14 px (CSS px tính toán). Font đóng gói sẵn, chạy offline. Các card desktop (setup card, wizard) giữ 12-14 px; đây là khoảng trống đã ghi (mục cuối).

Nguồn: docs/03-design/UI.md ("Style", "One scale number"); docs/03-design/UI-39/screen-spec.md (2.4); docs/03-design/UI-LAUNCHCARD/screen-spec.md (mục 7)

### 5.3.3 Bố cục, tỉ lệ và khoảng cách

| Quy tắc | Giá trị |
|---|---|
| Một số tỉ lệ cho màn 10-foot | `--u = clamp(floor, min(h/1080, w/1920), 2)`; floor 0.70 khi cửa sổ từ 1000 x 640, 0.5 dưới đó (zoom 200 %) |
| Lề an toàn | 5 % (`5vw` / `5vh`; 96 x 54 ở 1920 x 1080) cho mọi điều khiển; chỉ hero tràn mép |
| Ô Home | Vuông 184u, bước 212u, dải kệ 224u, ô hiện tại x1.12 (206u), khoảng trống tới ô kế ít nhất 8u |
| Sidebar desktop | 224 px (tối thiểu 180), rail 64 px, cột icon rail ở x 32 |
| Settings | Cột nội dung tối đa 860 px, căn giữa; padding trang 32 |
| Card nổi desktop | Card setup và tải core 350 px, toast tối đa 380 px, cách mép 20 / 20 |
| Dialog | Confirm 400 px; Steam dialog 480 px |
| Giới hạn cứng Home | Ô hiện tại tối đa 25 % chiều cao và 15 % chiều rộng; dải kệ tối đa 30 % chiều cao; scale focus tối đa 1.15 |

Nguồn: docs/03-design/UI.md; docs/03-design/UI-39/screen-spec.md (VF5, VF7); docs/03-design/DES-17/screen-spec.md; docs/03-design/SET-13/screen-spec.md; docs/03-design/UI-LAUNCHCARD/screen-spec.md; docs/03-design/STEAM-1/screen-spec.md

### 5.3.4 Trạng thái, tương tác và chuyển động

| Chủ đề | Quy tắc |
|---|---|
| Hover / active / focus sidebar | Ba trạng thái khác nhau: hover = nền `--hover`; active = chữ accent + thanh 3 px; focus = vòng 2 px `--accent` |
| Rail | Chỉ icon, không số; nhóm tách bằng đường 1 px; tooltip "tên · số" sau 400 ms rê chuột, ngay khi focus phím, Esc ẩn, không chặn click, không đẩy layout |
| Hover trong rail | Chỉ nền, không dịch 2 px (sidebar mở rộng vẫn dịch) |
| Điều hướng | Esc và nút B đi lên một cấp: Home → Library; Settings → Home nếu mở từ Home; ở Library Esc không làm gì (không vòng lặp) |
| Gamepad trên Home | Một đường focus: trái/phải dọc kệ, lên/xuống giữa vùng, nhớ ô cuối; Play một lần bấm |
| Chuyển động | 150-250 ms (ô 200, kệ 220, cross-fade hero 200, nhấn 150); chỉ `transform` và `opacity`; không chặn hay xếp hàng input; không chuyển động khi `prefers-reduced-motion`; không gì chuyển động khi rảnh |
| Blur | Hero blur 32u, vẽ trên canvas nhỏ; khi chậm hoặc reduced motion: không filter, ảnh tối, contain, pixelated, cùng scrim |
| Tương phản | Chữ trên artwork 4.5:1 với scrim; vòng focus ít nhất 3 px, 3:1 |

Nguồn: docs/03-design/UI.md; docs/03-design/UI-03/screen-spec.md; docs/03-design/UI-06/screen-spec.md; docs/03-design/UI-10/screen-spec.md; docs/03-design/UI-09/screen-spec.md (5.1-5.5); docs/03-design/SCREEN-INVENTORY.md (mục 3)

## 5.4 Thương hiệu

Ý tưởng: chữ **V** quay 90° thành nút play, hai nét bo tròn, nửa trên magenta, nửa dưới amber, gặp nhau ở mũi; khối trắng bo góc ở miệng như hộp băng đang cắm vào. Phẳng, hai màu cộng trắng, không glow. Tagline: **PLAY · SAVE · RESUME**.

| Màu | Hex | Dùng |
|---|---|---|
| Night top / bottom | `#1B1530` / `#0B0916` | Nền ô app (gradient dọc) |
| Magenta | `#FF4F8B` | Nét trên, chữ "Vu" trên nền tối |
| Amber | `#FFB93B` | Nét dưới |
| Mist | `#F4F1FF` | Khối, chữ "retro" trên nền tối |
| Magenta on light / Ink | `#E0316F` / `#150F26` | Logo trên nền sáng |

Quy tắc: khoảng trống quanh mark ít nhất bằng bề rộng khối; mark tối thiểu 24 px, dưới 48 px dùng `favicon.svg`; không đổi màu hai nét, không glow, không xoay, không viền; không dùng tên hay artwork của hãng console hoặc emulator. File: `logo-mark.svg` (+ PNG 1024/256), `logo-horizontal(-light).svg/.png`, `favicon.svg` (+ 16/64), `appicon.png`, `AppIcon.icns`; PNG sinh bằng `render.mjs`.

Cảnh thương hiệu (khi không có ảnh): gradient đêm `#1B1530` → `#0B0916`, ba quầng sáng magenta `#FF4F8B` / amber `#FFB93B`, mark phóng to bị cắt ở 15 % opacity, vignette góc; tô màu theo `colorOf(system)`; thuần SVG/CSS, tối đa 12 KB, không raster, không filter, không chuyển động. Biến thể B (lưới chân trời) và C (bụi pixel) nằm trong spec để người dùng chọn.

Nguồn: docs/assets/brand/README.md; docs/03-design/UI.md ("Brand background"); docs/03-design/UI-09/screen-spec.md (4.1)

## 5.5 Danh mục màn hình

SCREEN-INVENTORY (draft, 2026-12-15, chờ stakeholder duyệt) đếm 37 vị trí: 9 màn hình, 11 panel, 7 dialog, 10 overlay, đọc từ mã nguồn tại main 61526d7; app không được chạy khi lập. Cột "Trạng thái" dưới đây ghi trạng thái spec và build theo tài liệu.

| Id | Tên | Mục đích | Lối vào | Hạng mục / spec | Trạng thái |
|---|---|---|---|---|---|
| SC-01 | Home | Màn couch: kệ ô, hero, Play lớn | Mỗi lần mở app; hàng "Home screen"; `Ctrl/Cmd+Shift+H` | UI-09, UI-31, UI-39, UI-40, UI-32, UI-PCART | Đã build; UI-39, UI-40, UI-PCART chưa được stakeholder xem trên máy thật |
| SC-02 | Home, chưa có game (Welcome) | Lần đầu: nói phải làm gì | Home khi danh sách đã về và rỗng | UI-09 (R35, V63) | Đã build |
| SC-03 | Library | Danh sách desktop: sidebar, tìm, lọc, lưới/danh sách, chi tiết | Esc / "‹ Library" từ Home; hàng sidebar | Không có screen spec (UI.md "Library") | Đã build |
| SC-04 | Library, chưa có game | Welcome trên desktop | Library rỗng | UI.md, UI-09 R35 | Đã build |
| SC-05 | Programs | Chạy chương trình native (Road Rash port) | Hàng "Programs" | Không có | Đã build |
| SC-06 | Cores & BIOS | Core, BIOS, công tắc; thả file BIOS | Ô "Cores" | Không có (UI.md) | Đã build |
| SC-07 | Controls | Người chơi, tay cầm, gán nút, stick | Ô "Controls" | Không có (UI.md) | Đã build |
| SC-08 | Macros | Combo, turbo, chuỗi phím | Ô "Macros"; "Macros for this game..." | Không có | Đã build |
| SC-09 (.1-.6) | Settings: Display, Gameplay, Sound, Data, Shortcuts, Help | Cài đặt game theo phạm vi và cài đặt app | Ô "Settings"; icon trên Home; "Data and backup..." | SET-13, UI-10, STO-18 | Đã build, merged |
| PN-01 | Sidebar (mở rộng và rail) | Điều hướng | Mọi màn trừ Home; `Ctrl/Cmd+B` | UI-03, UI-06, UI-10, DES-17 | Đã build, Done (headless) |
| PN-02 | Panel chi tiết game | Một game: bìa, core, BIOS, giờ chơi, yêu thích… | Chọn game | UI.md, UI-PCART | Đã build |
| PN-03 | Thanh công cụ Library và thẻ Continue | Tìm, lọc, Sort, lưới/danh sách | Luôn có; thẻ Continue chỉ khi có game gần đây | UI.md, UI-PCART | Đã build |
| PN-04 | Thanh trên Home | "‹ Library", tab, System filter, tìm, settings, đồng hồ | Luôn trên Home | UI-09, UI-40 | Đã build |
| PN-05 | Kệ Home | Một hàng ô vuông, khung chọn cố định | Trái/phải, kéo | UI-09, UI-39, UI-32, UI-PCART | Đã build |
| PN-06 | Hero Home | Ảnh blur của game đang chọn hoặc cảnh thương hiệu | Theo ô | UI-09 | Đã build |
| PN-07 | Khối tiêu đề và panel tiến độ | Tên, hệ, lần chơi cuối; giờ chơi, save state | Theo ô | UI-09 | Đã build |
| PN-08 | Hành động Home | "Play Game" / "Resume" và nút "…" | Focus hoặc click | UI-09 | Đã build |
| PN-09 | Scope bar và editor | "Applies to": tất cả, một hệ, một game | Tab game của Settings, Controls, PN-02 | SET-13 | Đã build |
| PN-10 | Disk space | Dung lượng; nhóm "Left behind by a removed game" | Tab Data | STO-18 | Đã build |
| PN-11 | Backup and export | Sao lưu, khôi phục, xuất danh sách | Tab Data | SET-13 | Đã build |
| DL-01 | About | Phiên bản, kiểm tra cập nhật | Help, pill cập nhật, menu app | Không có | Đã build |
| DL-02 | Support | Cách ủng hộ dự án | Help, menu app | Không có | Đã build |
| DL-03 | Confirm | Có/không, khối cảnh báo đỏ và ghi chú xanh | Remove, Clean | STO-18; WIZ-ARCHIVE | Đã build |
| DL-04 | Rename (Home) | Đổi tên game trên Home | Menu game "Rename..." | UI-09 | Đã build |
| DL-05 | Core options | Tùy chọn một core | Một card Cores & BIOS | Không có | Đã build |
| DL-06 | Wizard cài game Windows | Cài từ installer, archive, đĩa; chọn renderer, engine | "Install a Windows game...", "+ Windows game", Welcome | WIZ-ARCHIVE | Phần lớn đã merged (xem 5.7.13) |
| DL-07 | Game settings (wizard, chế độ settings) | Đổi lựa chọn của game Windows đã có | "Program and Windows settings..." | WIZ-ARCHIVE | Đã build |
| OV-01 | Menu game | Play, yêu thích, đổi tên, gỡ… | Chuột phải; "…" trên Home | UI-09; BASE-RETRY, STEAM-1, PLAY-LOCK-01 thêm hàng | Đã build |
| OV-02 | Menu Add games | Nhập ROM, thư mục, cài game Windows, Data and backup | "Add games" và "…" ở sidebar | Không có (STEAM-1 thêm hàng) | Đã build |
| OV-03 | Menu hệ máy Home | Lọc Home theo hệ | Pill "System: All" | UI-40 | Đã build |
| OV-04 | Panel Sort | Sắp xếp theo recent, A-Z, hệ, dung lượng, đã chơi | Nút "Sort" | Không có | Đã build |
| OV-05 | Toast | Kết quả, lỗi | Mọi hành động | UI-09 (V104, V105) | Đã build |
| OV-06 | Banner tải core | Tiến độ tải core khi Play chờ | Play với core thiếu | UI-LAUNCHCARD | Đã build |
| OV-07 | Banner Playing | Game nào đang chạy, phím dừng | Khi một game chạy | UI-LAUNCHCARD, UI-09; PLAY-LOCK-01 đổi dòng thứ hai | Đã build; thay đổi PLAY-LOCK-01 chưa build |
| OV-08 | Thông báo cập nhật | Pill ở sidebar, toast trên Home | Kiểm tra thấy bản mới | UI-09 (V127-V138) | Đã build |
| OV-09 | Tooltip rail | Tên và số của mục rail | Rê chuột 400 ms hoặc focus | UI-03 | Đã build |
| OV-10 | Overlay thả file | Khung "Drop ROMs to add them to the library" | Kéo file vào Library | Không có | Đã build |

Vị trí đã có trong mã và spec nhưng chưa có trong SCREEN-INVENTORY (xem mục cuối):

| Vị trí | Mục đích | Lối vào | Hạng mục | Trạng thái |
|---|---|---|---|---|
| Steam dialog (`SteamDialog.svelte`) | Cài Steam: giới thiệu, năm bước, đăng nhập, sẵn sàng, lỗi | "Set up Steam…" trong menu Add games | STEAM-1 | Merged (slice 1) |
| Thẻ chờ Steam (`SteamWaitCard.svelte`) | "Starting Steam…", "Waiting for Steam sign-in…", "Starting {title}…" | Play một game Steam | STEAM-1 | Merged (slice 3) |
| Thẻ quick exit (`QuickExitCard.svelte`) | "{title} closed right after it started" | Game Windows tắt ngay sau khi mở | PC-QUICKEXIT-1 | Merged 8cb013c |
| Thông báo lỗi base step trong setup card | Lý do thêm thành phần Windows thất bại và cách thử lại | Setup thất bại | BASE-RETRY | Merged fb41290 |
| Hộp xác nhận Stop game (Home) | Hỏi trước khi dừng game đang mở | Pill "Stop game" | PLAY-LOCK-01 | Đã duyệt, chưa build |

![Home với kệ đã tải (mock data, 1280 x 800, chụp 2026-12-15)](docs/03-design/SCREEN-INVENTORY/real/home-open.png)

*Re-shoot pending: ảnh chụp 2026-12-15, ô game Windows còn icon màn hình chung, chưa có plate/monogram của UI-PCART (DOCREF-IMAGES-1).*

![Library với menu game đang mở (mock data, 1280 x 800)](docs/03-design/SCREEN-INVENTORY/real/library-menu-normal.png)

Nguồn: docs/03-design/SCREEN-INVENTORY.md (mục 1, 2, 4, 7); docs/04-wbs/backlog.md (cột trạng thái); ui/src/components (tên file, chỉ liệt kê); git log main

## 5.6 Bản đồ luồng

Năm sơ đồ nguồn ở `docs/assets/diagrams/screen-map-*.svg` (nguồn `.mjs` bên cạnh, không sửa `.svg` bằng tay). Tóm tắt bằng lời:

| Bản đồ | Luồng |
|---|---|
| 1. Toàn app | App mở trên Home. Home ↔ Library (Esc/B/"‹ Library" sang Library; hàng "Home screen" hoặc `Ctrl/Cmd+Shift+H` về Home). Từ Library, sidebar dẫn tới Programs, Cores & BIOS, Controls, Macros, Settings. Settings mở từ Home thì Esc trở về Home. Play từ Home hoặc Library mở cửa sổ game (không phải màn của vuretro) |
| 2. Từ Home | Library; Settings (Esc về Home); cửa sổ game khi Play; menu hệ máy; menu game ("…"); hộp Rename; xác nhận Remove. Không có game: Welcome, có nút mở wizard Windows. Toast cập nhật có thể xuất hiện |
| 3. Từ Library | Welcome khi rỗng; menu Add games; menu game; panel Sort; panel chi tiết; xác nhận Remove; wizard Windows và hộp settings của game Windows; Macros; cửa sổ game kèm banner tải core |
| 4. Settings | Một màn sáu tab: Display, Gameplay, Sound (game), Data, Shortcuts, Help (app). Data mở xác nhận trước khi Clean thư mục bị bỏ lại. Help mở About và Support |
| 5. Màn thiết lập | Cores & BIOS mở Core options và nhận file BIOS thả vào. Controls ghi phím tại chỗ. Programs hỏi chương trình nào khởi động game khi thư mục có nhiều. Macros mở từ sidebar và từ panel chi tiết |

Luồng bổ sung sau 2026-12-15 (chưa có trong sơ đồ):

| Luồng | Mô tả |
|---|---|
| Steam (STEAM-1) | Menu Add games → "Set up Steam…" → Steam dialog (intro → năm bước → đăng nhập trong cửa sổ Steam → "Steam is ready" hoặc lỗi). Sau đó hàng đổi thành "Open Steam". Play game Steam → thẻ chờ (Library: góc dưới trái 350 px; Home: ô banner) → game tự mở sau khi đăng nhập. Settings > Data > Disk space → "Remove Steam…" → xác nhận |
| Quick exit (PC-QUICKEXIT-1) | Play game Windows → game tắt ngay → thẻ thông báo ở chỗ banner Playing; đóng bằng X, Esc/B, lần chạy kế tiếp hoặc quick exit mới hơn. Trên Home, Esc/B đầu tiên đóng thẻ, lần sau về Library |
| Đang có game mở (PLAY-LOCK-01, chưa build) | Play game khác bị khóa, có lý do. Trên Home: bấm game khác → focus về ô game đang mở; pill "Stop game" → hộp xác nhận (focus "Keep playing"). Library: nút của game đang mở là "Playing" (không làm gì); Play game khác → một toast |
| Thử lại thành phần Windows (BASE-RETRY) | Setup thất bại → thông báo trong setup card (tự ẩn sau 12 s) → menu game "Retry Windows components" → chạy lại với setup card |

Thứ tự ưu tiên Esc: menu, dialog, wizard, ghi phím hoặc ô tìm trên Home đang mở nhận Esc trước.

Nguồn: docs/03-design/SCREEN-INVENTORY.md (mục 3); docs/assets/diagrams/screen-map-*.mjs (chỉ liệt kê); docs/03-design/STEAM-1/screen-spec.md (2.1-2.7); docs/03-design/PC-QUICKEXIT-1/screen-spec.md (2); docs/03-design/PLAY-LOCK-01/screen-spec.md (4); docs/03-design/BASE-RETRY/screen-spec.md (2-4)

## 5.7 Tóm tắt từng hạng mục thiết kế

Mỗi hạng mục: vấn đề, quyết định, ví dụ tiêu chí đo được (phần tử, thuộc tính, giá trị, dung sai) và trạng thái. Danh sách tiêu chí đầy đủ chỉ nằm trong spec.

### 5.7.1 UI-09 Home (màn couch) và UI-31 (màn mở app)

| Mục | Nội dung |
|---|---|
| Vấn đề | Cần cách mở game kiểu console: một màn toàn cửa sổ, điều khiển bằng gamepad, bàn phím hoặc chuột, không cấu hình. Mục tiêu: từ khởi động lạnh, "A" trên ô đầu rồi "A" trên Play mở game chơi gần nhất |
| Quyết định | Không sidebar; hero tràn viền (blur 32u, tối .32, scrim trên .64, dưới .90); từ trên xuống: thanh trên, một hàng ô vuông ngay dưới, khối tiêu đề, dải trống chỉ thấy hero, rồi Play/Resume và "…" bên trái, panel tiến độ và gợi ý phím (`A Play`, `B Back`) bên phải. UI-31 (CD-007): app luôn mở trên Home; Welcome chỉ khi danh sách đã về và rỗng; khi tải hiện cảnh thương hiệu và 8 ô phẳng, dữ liệu về thì không gì dịch chuyển. D1-D16 người dùng duyệt 2026-12-08 |
| Tiêu chí mẫu | V14: mọi ô 184u x 184u, +/- 1. V15: bước 212u, +/- 1. V16: đúng một ô scale 1.12, +/- 0.005. V17: ô hiện tại cách mép an toàn 8.96u, +/- 1. V45: chữ trên ảnh trắng tinh vẫn đạt 4.5:1. V107-V126: khung đầu tiên khi khởi động. V127-V138: toast cập nhật (CD-009 B, CD-011) |
| Số tiêu chí | V1-V138 |
| Trạng thái | Spec approved-for-build; đã build và merged (2026-12-08/09, Tester PASS headless). Mockup PNG vẽ trước UI-39 (ô 216, u 0.85); số trong spec thắng |

Nguồn: docs/03-design/UI-09/screen-spec.md; docs/03-design/reports/designer/2026-12-09-designer-UI-31.md; docs/03-design/reports/designer/2026-12-09-designer-UI-31-update-toast.md; docs/04-wbs/backlog.md

### 5.7.2 UI-39 Khung chọn cố định và tỉ lệ nhỏ hơn

| Mục | Nội dung |
|---|---|
| Vấn đề | Người dùng (2026-12-11): kệ quá to trên desktop, game được chọn không đọc ra là được ghim |
| Quyết định (CD-016) | Một khung chọn cố định (206u) ở ô trái, ngoài dải di chuyển, luôn hiện với mọi input; ô trong khung sáng 100 % và x1.12, ô khác 78 % (overlay, không filter); khi kéo mọi ô 1.00. Floor 0.70, ô 184u, bước 212u, dải 224u; quy tắc đọc sửa (5.3.2) |
| Tiêu chí mẫu | VF1: đúng một phần tử `[data-frame]`, lớp trong `max(2px,3u)` `#090b10`, lớp ngoài `max(3px,4u)` `#ffb347`. VF3: ô không sáng 0.78 +/- 0.03 so với ô sáng. VF5: khoảng ring tới ô kế 9.96u, đạt nếu ít nhất 8u. VF7: giới hạn cứng 25 % / 15 % / 30 % / 1.15 |
| Số tiêu chí | VF1-VF19 |
| Trạng thái | Spec approved-for-build (rev 7); merged 8e5dfb6; chưa Done tới khi stakeholder xem trên màn hình thật |

Nguồn: docs/03-design/UI-39/screen-spec.md; docs/03-design/reports/designer/2026-12-11-spec-fix-ui-39.md; docs/04-wbs/backlog.md

### 5.7.3 UI-40 Lọc Home theo hệ máy

| Mục | Nội dung |
|---|---|
| Vấn đề | Người dùng cần lọc Home theo hệ (PC, Neo Geo…) |
| Quyết định (CD-017) | Pill "System: All" đầu nhóm phải của thanh trên (trước Search); menu các hệ có game, cùng tên và thứ tự như sidebar, có số; một hệ hoặc All; chỉ trong phiên; thu hẹp tab, tìm và Continue cùng lúc; ẩn khi dưới hai hệ có game; trạng thái chọn = tên + nền + dấu tích |
| Tiêu chí mẫu | VS1: mép phải nút cách Search 8u (5.6). VS2: cao 39.2, bán kính 28u, cỡ chữ 16.8 +/- 0.3; rộng "System: All" 134 +/- 3. VS7: menu rộng 280, mép phải trùng nút, top = đáy thanh + 5.6 |
| Số tiêu chí | VS1-VS18 |
| Trạng thái | Spec approved-for-build (rev 2); merged 55d0f22; chưa Done tới khi stakeholder xem trên màn hình thật |

Nguồn: docs/03-design/UI-40/screen-spec.md; docs/04-wbs/backlog.md

### 5.7.4 UI-32 Kéo kệ Home bằng chuột

| Mục | Nội dung |
|---|---|
| Vấn đề | Người dùng muốn kéo kệ sang ngang như cảm ứng |
| Quyết định (CD-008) | Ngưỡng 6 CSS px (không phải u); kệ theo 1:1; thả thì bám ô gần nhất (hòa thì về phía đầu), trượt 220 ms; không quán tính; rubber band tối đa 106u (nửa bước); wheel và phím bị bỏ qua khi kéo; con trỏ `grab` / `grabbing`; không vẽ gợi ý |
| Tiêu chí mẫu | VD4: di 5 px không kéo (offset 0 +/- 0.5), di 6 px thì offset 6 +/- 1. VD5: ngưỡng không đổi ở u 0.5 và 1.0. VD7: kéo 40 px rồi về 0, không có click |
| Số tiêu chí | VD1-VD43 |
| Trạng thái | Spec draft (số cập nhật cho UI-39); Done 2026-12-09 (PASS r3); mockup cũ ở u 0.85, bước 244, không vẽ lại |

Nguồn: docs/03-design/UI-32/screen-spec-drag.md; docs/03-design/reports/designer/2026-12-11-spec-fix-ui-39.md; docs/04-wbs/backlog.md

### 5.7.5 UI-PCART Ô của game Windows

| Mục | Nội dung |
|---|---|
| Vấn đề | Người dùng (2026-12-14): mọi ô PC cùng một icon màn hình xanh chung, "xấu quá" |
| Quyết định (CD-019) | Không có bìa tay: icon exe của game, nếu không thì monogram sinh ra, trong một plate 96u bo 22u (trái/trên 44u) trên ô xanh Windows; một dòng tiêu đề 22u ở top 146u. Icon từ 96 px: mượt, contain; 32-95 px: pixelated theo hệ số nguyên; dưới 32 px hoặc gần rỗng: monogram (cặp màu từ hash FNV của tên, chữ trắng ít nhất 4.5:1). Crossfade 150 ms khi icon về |
| Tiêu chí mẫu | VW-PCART-1: ô 184u x 184u, bán kính 16u, +/- 0.5u. VW-PCART-2: plate trái 44u, trên 44u, 96u x 96u, chênh trái/phải 0 +/- 1 px. VW-PCART-4: khoảng chip tới plate 2u, không giao nhau |
| Số tiêu chí | VW-PCART-1 đến 25 |
| Trạng thái | Spec draft (hướng đã duyệt 2026-12-14); bước 1-6 merged; chưa Done tới khi stakeholder xem trên máy thật. Màn Library: spec mục 9 là bảng lựa chọn A/B/C chờ stakeholder (đề xuất B) |

Nguồn: docs/03-design/UI-PCART/screen-spec.md; docs/03-design/UI.md; docs/04-wbs/backlog.md

### 5.7.6 UI-03 + UI-05 Rail: không số trần, tooltip trên mọi icon

| Mục | Nội dung |
|---|---|
| Vấn đề | Trong rail số đếm của heading Systems hiện như một số lạc giữa các icon; icon không có tên truy cập, `title` gốc chậm và không hiện khi focus phím |
| Quyết định | Phương án A: không số trong rail, số nằm trong tooltip ("Nintendo 64 · 32 games"); heading Systems thành đường kẻ 1 px cao 9 px; tooltip riêng (400 ms, ngay khi focus, Esc ẩn, kẹp trong cửa sổ) |
| Tiêu chí mẫu | C1: 0 phần tử chỉ chứa số hiển thị trong `aside.rail`. C2: logo, icon, nút fold cùng tâm x = 32 +/- 1. C3: hàng phân cách cao 9 +/- 1, đường 36 px +/- 1. T3: mép trái tooltip cách mép rail 8 +/- 1. T5: không đổi layout (0 px) |
| Trạng thái | Spec reviewed; Done (PASS r2, headless) |

![Tooltip của rail khi rê chuột (trang thật, headless)](docs/03-design/UI-03/real/after/rail-tip-hover.png)

*Re-shoot pending: rail trong ảnh chưa có hàng "Home screen" (ảnh trước UI-09 W3b); tooltip vẫn đúng (DOCREF-IMAGES-1).*

Nguồn: docs/03-design/UI-03/screen-spec.md; docs/04-wbs/backlog.md

### 5.7.7 UI-06 Rail: bỏ dịch chuyển khi hover

| Mục | Nội dung |
|---|---|
| Vấn đề | Dịch 2 px khi hover kéo icon rail ra x 34, lệch cột x 32 |
| Quyết định | Người dùng chọn A: rail chỉ đổi nền khi hover; sidebar mở rộng giữ dịch 2 px |
| Tiêu chí mẫu | C1: tâm x icon khi hover = khi nghỉ, +/- 1 (nghỉ 31.5 +/- 1). C2: hộp nút không đổi, +/- 0.5. C6: hàng mở rộng vẫn dịch 2 px +/- 0.5 |
| Trạng thái | Spec draft (rev 2); Done (PASS 2026-12-08) |

Nguồn: docs/03-design/UI-06/screen-spec.md; docs/04-wbs/backlog.md

### 5.7.8 UI-10 Nền hover của sidebar

| Mục | Nội dung |
|---|---|
| Vấn đề | Nền hover `--surface-2` chỉ 1.05:1, gần như không thấy, và trùng nền hàng active |
| Quyết định | Token mới `--hover` = 8 % `--text` trong `--surface` (1.19:1), chỉ cho ba selector của sidebar; số đếm khi hover chuyển `--muted` (5.11:1) |
| Tiêu chí mẫu | C1: nền hover rgb(32,35,43) +/- 2 mỗi kênh. C2: tương phản với sidebar 1.19 +/- 0.03. C3: so với nền active ít nhất 1.10. C10: số đếm khi hover đạt ít nhất 4.5:1 |
| Trạng thái | Spec draft; Done (PASS r2), merged |

Nguồn: docs/03-design/UI-10/screen-spec.md; docs/04-wbs/backlog.md

### 5.7.9 DES-17 Nút gập sidebar

| Mục | Nội dung |
|---|---|
| Vấn đề | Nút tròn 22 px trên mép sidebar đụng góc bo của trang |
| Quyết định (r6, người dùng chọn A) | Nút 28 x 28 luôn hiện, góc trên phải hàng thương hiệu (cách viền phải 4 px); trong rail là một hàng dưới logo; glyph panel + vạch chia + chevron theo icon tham chiếu của người dùng. r7: scrollbar danh sách chỉ hiện khi cuộn, không chiếm bề rộng |
| Tiêu chí mẫu | Hộp nút kết thúc 3-8 px trước mép trong bên phải sidebar (224 và 180 px, nghỉ và hover); trong rail logo, icon, nút và glyph cùng tâm x trong 1 px; danh sách giữ chỗ 0 px cho scrollbar |
| Trạng thái | Spec draft; Done (PASS r7, headless) |

Nguồn: docs/03-design/DES-17/screen-spec.md; docs/04-wbs/backlog.md

### 5.7.10 SET-13 Settings sáu tab

| Mục | Nội dung |
|---|---|
| Vấn đề | Settings quá dài; dữ liệu của vuretro cần tab riêng |
| Quyết định | Sáu tab: Display, Gameplay, Sound (có scope bar, pill "Saved", reset theo tab), rồi khoảng cách 22 px, Data, Shortcuts, Help (không scope). Tab list WAI-ARIA kích hoạt tay; nhớ tab cuối trong `localStorage` |
| Tiêu chí | L1-L8 (kiểm nhìn so với mockup) và số bố cục mục 3 (heading 28 px, tab padding 10 16 12, card bán kính 16, scroller 628 px ở 1280 x 800); không có mã tiêu chí số |
| Trạng thái | Spec draft (viết sau khi build); merged 2ea5b59. Khác biệt mở: REQ-SET-04 không đạt ở Display, Gameplay, Shortcuts ở 1280 x 800 |

![Settings, tab Display (trang thật, 1280 x 800)](docs/03-design/SET-13/real/display.png)

*Re-shoot pending: sidebar trong ảnh là bản cũ (chưa có hàng "Home screen" và nút gập); phần Settings vẫn đúng (DOCREF-IMAGES-1).*

Nguồn: docs/03-design/SET-13/screen-spec.md; docs/04-wbs/backlog.md

### 5.7.11 STO-18 Gỡ game Windows và thư mục bị bỏ lại

| Mục | Nội dung |
|---|---|
| Vấn đề | Người gỡ game Windows phải biết trước save cũng mất; thư mục cũ vẫn chiếm chỗ |
| Quyết định | Khối cảnh báo đỏ (`--bad`) trong hộp Remove và Clean; nhóm "Left behind by a removed game" ở Disk space, chỉ khi có thư mục |
| Tiêu chí | L1-L4 (nhìn) và số mục 3: hộp 400 px, khối cảnh báo padding 11 14, bán kính 12, chữ 13 px, cách 18 phía trên; không có mã tiêu chí số |
| Trạng thái | Spec draft; Tester PASS r1b, đã có trên main |

Nguồn: docs/03-design/STO-18/screen-spec.md; git log main (2489990)

### 5.7.12 UI-LAUNCHCARD-TEXT Chữ của setup card

| Mục | Nội dung |
|---|---|
| Vấn đề | Card hiện nguyên banner winetricks (hash dài không ngắt dòng) |
| Quyết định | Card 350 px (không mở rộng); dòng trạng thái là một câu người đọc được, thay chứ không nối thêm; không phần trăm, đường dẫn, dòng thô; mọi chữ `overflow-wrap: anywhere` |
| Tiêu chí mẫu | VW-LC-3: rộng 350 +/- 1 ở 1280, 260 ở 300. VW-LC-5: banner winetricks thành "Setting up Windows components for this game". VW-LC-16: cách đáy và trái 20 / 20 +/- 1 |
| Số tiêu chí | VW-LC-1 đến 17 |
| Trạng thái | Spec draft; merged 2026-12-14 (PASS headless); footnote đã được BASE-RETRY thay |

Nguồn: docs/03-design/UI-LAUNCHCARD/screen-spec.md; docs/04-wbs/backlog.md

### 5.7.13 WIZ-ARCHIVE Archive trong wizard cài PC

| Mục | Nội dung |
|---|---|
| Vấn đề | Wizard chỉ nhận installer; nhiều game đến dưới dạng zip, 7z, rar |
| Quyết định | Bước Requirements nhận `.zip`, `.7z`, `.rar`, không thêm bước. Khi giải nén: một working card (spinner, thanh 8 px, "X GB of N GB" chỉ từ số byte thật); Cancel đổi thành "Cancel unpacking" (từ 2 GB hỏi trước); kết quả: card "Installer found" / "Installed game found" / "Disc image found", danh sách radio tối đa 5 hàng, hoặc khối thông báo viền `--bad` |
| Tiêu chí mẫu | VW1: cột nội dung 602 px +/- 1 ở 1000 x 640 và 1280 x 800. VW3: nút "Choose a file…" cách đoạn trên 12 +/- 1. VW5: spinner 18 px, padding trái 12 +/- 1 |
| Số tiêu chí | VW1-VW49 |
| Trạng thái | Spec approved-for-build; các bước 0, 1, 1b, 3a, 4a, 5a, 4a-fix đã merged, định dạng archive bật hiển thị (9eec646); 5b và 3b còn chờ |

Nguồn: docs/03-design/WIZ-ARCHIVE/screen-spec.md; docs/03-design/UI.md; docs/04-wbs/backlog.md

### 5.7.14 BASE-RETRY Thử lại thành phần Windows

| Mục | Nội dung |
|---|---|
| Vấn đề | Game cài lại runtime ở mỗi lần chạy, và chữ setup hứa "after that it starts at once" không đúng |
| Quyết định (CD-024) | Hàng menu "Retry Windows components" ngay sau "Program and Windows settings…", chỉ khi có lỗi được ghi; thông báo không chặn trong setup card (icon cảnh báo, một dòng lý do, cách thử lại, X, ẩn sau 12 s); footnote mới "The first time can take a few minutes." |
| Tiêu chí mẫu | VW-BR-1: thứ tự hàng menu đúng. VW-BR-2: không lỗi thì không có trong DOM. VW-BR-4: padding 7 / 10 px, chữ 13 px, cao bằng hàng kế, +/- 1. VW-BR-5: trên Home 56 px, 24 px |
| Số tiêu chí | VW-BR-1 đến 32 |
| Trạng thái | Spec draft; Tester PASS r2, merged fb41290; chưa Done tới khi chạy BlazBlue thật |

Nguồn: docs/03-design/BASE-RETRY/screen-spec.md; docs/04-wbs/backlog.md

### 5.7.15 PC-QUICKEXIT-1 Thông báo "closed right after it started"

| Mục | Nội dung |
|---|---|
| Vấn đề | Game Windows tắt sau 4-5 s, không cửa sổ, app không nói gì |
| Quyết định (CD-025, CD-026) | Một thẻ thay chỗ banner Playing (Library: dưới phải 20/20, 380 px; Home: ô banner, đáy = đỉnh Play - 24u). Chip cảnh báo, tiêu đề, một thân câu theo nguyên nhân (không rõ / file OnlineFix / Steam client), nhãn log, "Show in folder", đường dẫn mono chọn được. Không hẹn giờ; một thẻ một lúc; không lấy focus; nền `--surface` đặc, không blur |
| Tiêu chí mẫu | VQ-1: cách phải và đáy 20 / 20 +/- 1. VQ-2: rộng 380 +/- 1. VQ-3: 380 / 360 / 260 ở 720 / 400 / 300 px. VQ-5: bán kính 12 px, viền 1 px, `backdrop-filter: none` |
| Số tiêu chí | VQ-1 đến VQ-46 |
| Trạng thái | Spec approved-for-build; merged 8cb013c; review thiết kế tìm một lỗi (stack toast không nâng lên trên thẻ, VQ-13/14) |

Nguồn: docs/03-design/PC-QUICKEXIT-1/screen-spec.md; docs/03-design/reports/designer/2026-12-21-review-pc-quickexit-1.md; docs/04-wbs/backlog.md

### 5.7.16 STEAM-1 Tích hợp Steam (macOS)

| Mục | Nội dung |
|---|---|
| Vấn đề | Chơi game Steam (Windows, qua Wine) từ vuretro mà người không dùng Steam không thấy gì thêm |
| Quyết định (CD-028, CD-029, duyệt 2026-12-21) | Một lối vào: hàng "Set up Steam…" trong menu Add games (glyph cửa hàng chung, không logo Valve), sau setup đổi thành "Open Steam". Dialog 480 px: intro ba sự kiện ("Vuretro never sees your password", khoảng 5 GB, thời gian), năm bước, đăng nhập chỉ trong cửa sổ Steam, sẵn sàng, lỗi. Game Steam = game Windows, đánh dấu bằng chữ `PC (Windows) · Steam`, không badge; game đang tải lần đầu không liệt kê. Menu riêng có "Uninstall in Steam…". Thẻ chờ Steam (Library 350 px dưới trái; Home ô banner). "Remove Steam…" ở Disk space. Không ô nhập mật khẩu, không output thô, không URL |
| Tiêu chí mẫu | VST-1: chưa setup thì không chữ "Steam" nào hiện, trừ hàng menu. VST-2: hàng Steam là `menuitem` thứ 4, sau "Install a Windows game…". VST-4: hover nền `--accent` 12 % trên `--surface-2` |
| Số tiêu chí | 85 (VST-1 đến 72 và các mã phụ; VST-18 hoãn) |
| Trạng thái | Spec approved-for-build; slice 1-3 đã merged vào main; review thiết kế slice 1-3: không có lỗi chặn merge; mục 12.3 (chữ so với REQ-STEAM-20) còn mở cho BA |

![Steam dialog, bước giới thiệu (trang thật, mock backend)](docs/03-design/STEAM-1/real/steam-intro.png)

Nguồn: docs/03-design/STEAM-1/screen-spec.md; docs/03-design/reports/designer/2026-12-22-review-steam1-slice1.md, -slice2.md, -slice3.md; git log main

### 5.7.17 PLAY-LOCK-01 Trạng thái khóa khi một game đang mở

| Mục | Nội dung |
|---|---|
| Vấn đề | Khi một game đang mở, người dùng vẫn bấm Play game khác rồi nhận lỗi; nút Play của chính game đang chạy vẫn sáng |
| Quyết định (CD-036, P-01 đến P-09, Q-07 = A) | Game khác vẫn hiện và duyệt được; chỉ việc khởi động bị vô hiệu. Bìa khác mờ 60 % sau 300 ms; game đang mở có badge "Playing"; nút khóa ghi "<title> is open". Trên Home pill của game đang mở là "Stop game" (nền `--surface-2`, viền 2 px `--bad`, ô vuông `--bad`, không bao giờ amber) và hỏi trước; trong Library là "Playing" (không làm gì). Banner chỉ ghi phím dừng ("⌘⌥Q stops it from anywhere") |
| Tiêu chí mẫu | VW-PL-1: opacity bìa không chọn 0.6 +/- 0.02 sau 300 ms. VW-PL-4: 0 icon khóa mới. VW-PL-5: badge "Playing" cách trái 6, đáy 6 +/- 1, chấm 7 x 7 `--accent` |
| Số tiêu chí | VW-PL-1..38, WP-1..9, WP-B1..14, VST-62h, WP-N1..3, WP-R1..10, WP-D1..6, WP-W1..5 |
| Trạng thái | Spec approved (thiết kế và stakeholder 2026-12-23), sẵn sàng build, chưa build |

![PLAY-LOCK-01, phương án B: pill "Stop game" trên Home (mockup)](docs/03-design/PLAY-LOCK-01/mockup/while-playing-b.png)

Nguồn: docs/03-design/PLAY-LOCK-01/screen-spec.md; docs/03-design/reports/designer/2026-12-23-review-play-button-while-playing.md

## 5.8 Cách kiểm tiêu chí thị giác

| Bước | Cách làm |
|---|---|
| Ảnh trang thật | `node scripts/ui-shots.mjs --item <ID> <scenario>` trên `ui/dist` đã build, Chrome headless, mock backend, mặc định 1280 x 800; `--size` cho 1000 x 640, 720 x 800, 1920 x 1080 |
| Đo | `getBoundingClientRect`, `getComputedStyle`; tương phản tính theo công thức WCAG; một số bước đo pixel bằng ImageMagick |
| Mockup | HTML trong thư mục hạng mục, render ra `mockup/*.png`; sửa script rồi render lại, không sửa ảnh bằng tay |
| Ai tuyên bố PASS | Chỉ Tester; Designer chỉ review ảnh trước/sau so với mockup và ghi khác biệt |
| Chưa kiểm | Cửa sổ Tauri (WebKit) thật, máy Retina thật, theme sáng (không có), gamepad thật |

Nguồn: docs/03-design/SCREEN-INVENTORY.md (mục 4, 7); docs/03-design/DES-17/screen-spec.md (mục 7, 8); docs/03-design/reports/designer/2026-12-21-review-pc-quickexit-1.md (mục 1)

## Điểm lệch và khoảng trống

Chỉ ghi lại, không sửa tài liệu khác. Thứ tự: từ ảnh hưởng nhiều tới ít.

| # | Điểm lệch | Nơi A | Nơi B |
|---|---|---|---|
| 1 | Trạng thái STEAM-1: UI.md ghi "approved for build 2026-12-21, not built"; slice 1-3 đã merged vào main (8ceb5d5; 35150c3; 6e20cfb) | docs/03-design/UI.md ("Steam") | docs/04-wbs/backlog.md (STEAM-1); git log main |
| 2 | Trạng thái WIZ-ARCHIVE: UI.md ghi "not built"; backlog ghi các bước 0-5a và 4a-fix đã merged, định dạng hiển thị (9eec646) | docs/03-design/UI.md ("PC install wizard") | docs/04-wbs/backlog.md (WIZ-ARCHIVE) |
| 3 | Trạng thái BASE-RETRY: UI.md và spec ghi "draft, awaiting approval"; backlog ghi Tester PASS r2, merged fb41290 | docs/03-design/UI.md; docs/03-design/BASE-RETRY/screen-spec.md | docs/04-wbs/backlog.md (BASE-RETRY) |
| 4 | Home: UI.md ghi "the design is a draft that the user has not approved" và "When it is built, this section gets the real screenshot"; spec UI-09 approved-for-build, D1-D16 duyệt 2026-12-08, Home đã build, phần Home trong UI.md vẫn chưa có ảnh thật | docs/03-design/UI.md ("Home") | docs/03-design/UI-09/screen-spec.md (front matter, mục 9) |
| 5 | UI.md ghi `--text-2` "not in `app.css` yet" và còn "Pending Engineer notes" (thêm `windows: '#6ea8fe'`); cả hai đã có trong mã | docs/03-design/UI.md ("Style", cuối "Home") | ui/src/app.css dòng 12; ui/src/lib/systems.js dòng 34 |
| 6 | UI-PCART màn Library: UI.md ghi "Library screens await the stakeholder (options A/B/C)", spec mục 9 vẫn là bảng lựa chọn; SCREEN-INVENTORY ghi Library đã vẽ `ArtPlate` (phương án B). Không tìm thấy quyết định cho B trong các file đã đọc (CD-018, CD-019) | docs/03-design/UI.md; docs/03-design/UI-PCART/screen-spec.md (mục 9) | docs/03-design/SCREEN-INVENTORY.md (SC-03, PN-02, PN-03) |
| 7 | Số tiêu chí trong UI.md thấp hơn spec: WIZ-ARCHIVE "VW1-VW44" so với VW1-VW49; UI-PCART "1..24" so với 1..25; BASE-RETRY "1..30" so với 1..32 | docs/03-design/UI.md | docs/03-design/WIZ-ARCHIVE/screen-spec.md (8b); docs/03-design/UI-PCART/screen-spec.md; docs/03-design/BASE-RETRY/screen-spec.md |
| 8 | SCREEN-INVENTORY (2026-12-15, 37 vị trí) thiếu Steam dialog, thẻ chờ Steam, thẻ quick exit, thông báo lỗi BASE-RETRY và các hàng menu mới; sơ đồ luồng chưa có các luồng này | docs/03-design/SCREEN-INVENTORY.md | ui/src/components/SteamDialog.svelte, SteamWaitCard.svelte, QuickExitCard.svelte; các spec STEAM-1, PC-QUICKEXIT-1, BASE-RETRY |
| 9 | SCREEN-INVENTORY mục 7 ghi "UI-39 và UI-40 vẫn ghi not built yet" trong UI.md; UI.md hiện ghi cả hai đã build và merged (phát hiện đã cũ) | docs/03-design/SCREEN-INVENTORY.md (mục 7) | docs/03-design/UI.md |
| 10 | Ảnh `home-open.png` của inventory (nói là mã tại 61526d7, gồm UI-PCART bước 6) vẫn hiện icon màn hình chung trên ô Windows, không phải plate/monogram; `ui/dist` build 2026-12-14 22:28 có thể cũ hơn. Ảnh không chứng minh UI-PCART | docs/03-design/SCREEN-INVENTORY/real/home-open.png; SCREEN-INVENTORY.md (mục 4) | docs/03-design/UI-PCART/screen-spec.md |
| 11 | Theme sáng: nhiều spec ghi app chỉ có theme tối; UI-LAUNCHCARD VW-LC-12/13 đòi tương phản "light and dark" | docs/03-design/UI-09/screen-spec.md (mục 2); UI-06, UI-10, BASE-RETRY | docs/03-design/UI-LAUNCHCARD/screen-spec.md (mục 7) |
| 12 | Trạng thái spec không theo kịp build: UI-06, UI-10, DES-17, SET-13, STO-18, UI-LAUNCHCARD, UI-32, BASE-RETRY còn `draft` dù đã merged hoặc Done | các screen-spec tương ứng | docs/04-wbs/backlog.md |
| 13 | DES-17, SET-13, STO-18 có `author-role: engineer`, trong khi screen spec thuộc Designer | docs/03-design/DES-17/screen-spec.md; SET-13; STO-18 | AGENT.md ("Hard rules") |
| 14 | STO-18 trong backlog vẫn ghi "Built on branch …, awaiting the Tester"; báo cáo PASS r1b (2489990) đã trên main | docs/04-wbs/backlog.md (STO-18) | git log main |
| 15 | UI-09 spec vẫn có trạng thái và mockup `settings-1280.png` cho tab Settings thứ bảy "Home"; UI.md ghi tab này không build, Settings giữ sáu tab | docs/03-design/UI-09/screen-spec.md (mục 2, 5.6) | docs/03-design/UI.md ("Home", "Settings") |
| 16 | Mockup cũ: mockup UI-09 vẽ ở ô 216, u 0.85; mockup UI-32 ở bước 244; chưa vẽ lại cho UI-39 | docs/03-design/UI-09/mockup/; docs/03-design/UI-32/mockup/drag-frames-1280.png | docs/03-design/UI-39/screen-spec.md |
| 17 | SET-13 và STO-18 chỉ có kiểm nhìn L1-L8, không có tiêu chí số có dung sai; SET-13 REQ-SET-04 (vừa màn hình) không đạt ở Display, Gameplay, Shortcuts và còn chờ PM/người dùng | docs/03-design/SET-13/screen-spec.md (mục 7, 8); STO-18 (mục 7) | .claude/agents/designer.md (tiêu chí phải có phần tử, thuộc tính, giá trị, dung sai) |
| 18 | 11 vị trí không có screen spec: Library, Cores & BIOS, Controls, Macros, Programs, About, Support, menu Add games, panel Sort, Core options, overlay thả file; UI-31 chỉ có tech design, tiêu chí nằm trong UI-09 | docs/03-design/SCREEN-INVENTORY.md (mục 7) | — |
| 19 | Quy tắc đọc chưa áp cho card desktop: wizard 14 / 12 px cố định, gợi ý `--faint` 4.45:1; setup card 13 / 12 px | docs/03-design/UI.md ("Known gap"); UI-LAUNCHCARD (mục 7) | docs/03-design/UI-39/screen-spec.md (2.4) |
| 20 | Ba báo cáo Designer đặt dòng `Role: designer` trước front matter (front matter không ở đầu file) và còn `status: draft` | docs/03-design/reports/designer/2026-12-22-review-steam1-slice2.md, -slice3.md, 2026-12-23-review-play-button-while-playing.md | AGENT.md ("Conventions") |
| 21 | Hai màu amber: accent UI `#FFB347` và amber thương hiệu `#FFB93B`; UI.md ghi "magenta + amber" mà không nói lý do hai giá trị | docs/03-design/UI.md ("Style") | docs/assets/brand/README.md ("Palette") |

Nguồn: docs/03-design/UI.md; docs/03-design/SCREEN-INVENTORY.md; docs/03-design/*/screen-spec*.md; docs/03-design/reports/designer/*.md; docs/assets/brand/README.md; docs/04-wbs/backlog.md; ui/src/app.css; ui/src/lib/systems.js; git log main
