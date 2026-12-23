Role: domain-expert

---
id: REF-CH3-DOMAIN-2026-12-23
status: draft
date: 2026-12-23
author-role: domain-expert
sources: >
  docs/01-business-analysis/reports/domain-expert/ (all eleven reports, 2026-12-10 to 2026-12-23);
  docs/01-business-analysis/spec/steam.md, pc-quickexit.md, keyfocus.md, wiz-archive.md;
  crates/library/data/pc_games.json, game_fixes.json, game_windows.json, game_desktops.json, steam_hidden.json;
  crates/core/data/systems.json; crates/library/src/adapters/engines.rs (engine_for), wine_installer.rs (pins, BASE_VERBS, env);
  docs/09-user-guide/PC-INSTALL.md, TROUBLESHOOTING.md, USAGE.md; docs/02-architecture/adr/ADR-006, ADR-008..ADR-012;
  docs/02-architecture/reports/ta/2026-12-23-winemac-metal-table-ruling.md; docs/02-architecture/DATA-DICTIONARY.md (section 17);
  docs/04-wbs/backlog.md (GFX-09, WIN-03, WIN-41, WIN-42, PFX-WINVER-1, STEAM-1, STEAM-TRAY-1, STEAM-DNS-1, STEAM-KEYFOCUS-1,
  WINE-STAGING-METAL-1, RULE-WINE-RENUM-1); docs/06-governance/decisions/CD-027, CD-035, CD-037;
  project memory notes project-nfs-lag-porting-kit and project-sparking-zero-igruha-experience (outside the repository).
  Read only on 2026-12-23. Nothing was run for this chapter: no Wine, no game, no Steam.
links: docs/01-business-analysis/spec/ (domain-wine.md does not exist yet; RULE-WINE-RENUM-1); reference document, one chapter per role
---

# Chương 3 — Kiến thức miền và quy tắc kỹ thuật

## Phạm vi và cách đọc

Chương này tổng hợp kiến thức miền của vuretro: cách chạy game console qua libretro, cách chạy game Windows trên macOS qua Wine, các quy tắc tự phát hiện và tự thiết lập, các bản sửa theo game có trong file dữ liệu, Steam trên Wine, và các giới hạn còn mở. Chương không thêm quy tắc mới; mọi quy tắc đều lấy từ báo cáo, spec, file dữ liệu và hướng dẫn đã có.

Nhãn bằng chứng dùng trong chương:

| Nhãn | Nghĩa |
|---|---|
| xác nhận (chạy) | Đã thấy trên máy thật, có lần chạy ghi lại |
| xác nhận (đọc) | Đọc mã của repo, chuỗi trong binary, file trên máy hoặc mã nguồn Wine; chưa chạy để thấy hiệu quả |
| xác nhận (quyết định) | Do người dùng quyết định (CD-NNN) hoặc là quy tắc dự án |
| tài liệu | Kiến thức từ nguồn công khai, không đọc lại khi viết, không chạy |
| giả thuyết | Chưa được chứng minh |

Máy thật đã dùng: (1) MacBook Intel i9-9880H, AMD Radeon Pro 5500M, macOS 26 (đến 2026-12-07); (2) Apple M5 Pro, macOS 26 (từ 2026-12-07, máy của mọi lần chạy Steam và BlazBlue). Chỉ có hai máy này; không có kết quả nào trên Linux hay Windows cho phần Wine.

Nguồn: docs/01-business-analysis/reports/domain-expert/2026-12-22-g1-results.md, docs/09-user-guide/PC-INSTALL.md, docs/09-user-guide/USAGE.md

## Máy console: libretro, core và BIOS

### Cách chạy

- Mỗi hệ máy chạy bằng một core libretro, do "runner" của vuretro nạp. Core được tải về lần đầu một game cần nó (hoặc cài trong **Cores & BIOS**, hoặc `make cores`; có gói offline qua `make cores-offline`). Core không được commit vào repo vì kích thước, khác nhau theo OS/CPU, và giấy phép của một số core không cho phân phối lại.
- `crates/core/data/systems.json` khai báo 32 hệ máy. Một hệ có một core mặc định; một game có thể chọn core riêng (**Core ▸ Runs on**), ví dụ Arcade có `mame2003_plus`, `mame2003`, `mame`; PlayStation có `pcsx_rearmed` (mặc định, vẽ bằng CPU), `mednafen_psx_hw` và `swanstation` (vẽ bằng GPU, độ phân giải 2×-16×).
- Hệ 3D (N64, PSP, GameCube, PS2, 3DS) tắt mặc định và **bản hiện tại chưa vẽ được 3D**: game vẫn bị khoá dù bật hệ.
- Save state thuộc về core đã tạo ra nó; state của core PlayStation này không nạp được ở core khác.

### BIOS do người dùng cung cấp

vuretro không kèm và không tải ROM hay BIOS. Người dùng thả file vào **Cores & BIOS**; file được nhận theo MD5 nên đổi tên vẫn đúng. BIOS lẫn trong bộ game nhập vào cũng được nhận.

| Hệ máy (core) | BIOS | Bắt buộc? |
|---|---|---|
| Neo Geo (`fbneo`) | `neogeo.zip` | Bắt buộc; chế độ AES nếu bộ có BIOS AES, không thì Universe BIOS |
| PlayStation (`pcsx_rearmed`) | `scph5501.bin`, `scph5500.bin`, `scph5502.bin` | Tuỳ chọn (core có BIOS dựng sẵn, kém tương thích hơn) |
| Arcade (`mame2003_plus`) | `pgm.zip` | Chỉ cho game PGM |
| Game Boy Advance (`mgba`) | `gba_bios.bin` | Tuỳ chọn |
| NES (`fceumm`), PC Engine, Atari 7800, Lynx, NDS (`melonds`), Saturn (`yabause`), Dreamcast (`flycast`), Amiga (`puae`) | theo `systems.json` (ví dụ `disksys.rom`, `syscard3.pce`, `bios7.bin`/`bios9.bin`/`firmware.bin`, `dc/dc_boot.bin`, `kick*.A500`) | Theo hệ; hướng dẫn người dùng chỉ liệt kê năm hệ đầu |
| PS2 | BIOS trong `system/pcsx2/bios` | Cần khi 3D được hỗ trợ |

Đã thử trên máy thật: Road Rash (PlayStation) trên MacBook Intel với Beetle PSX HW vẽ đúng; SwanStation OpenGL vẽ texture trắng, phải đặt renderer `Software` (xác nhận (chạy), USAGE.md). Các hệ còn lại không có bằng chứng chạy trong tài liệu miền.

Nguồn: docs/09-user-guide/USAGE.md, crates/core/data/systems.json, docs/09-user-guide/TROUBLESHOOTING.md

## Game Windows trên macOS: các thành phần

### Engine Wine

| Engine | Nguồn và ghim | Dùng khi | Trạng thái |
|---|---|---|---|
| Wine Staging 11.21 (mặc định, "the one the app fetches") | Bản Gcenx, `wine-staging-11.21-osx64.tar.xz`, ghim SHA-256, khoảng 230 MB | Mặc định cho mọi game không nói khác | Chạy BBCF 7312 s (xác nhận (chạy)); crash installer Inno của bản Igruha (stack overflow) (xác nhận (chạy)); cửa sổ đăng nhập Steam đen (xác nhận (chạy)) |
| Sikarugir 10.0 (`sikarugir-10.0`, engine của Porting Kit, dựng trên Wine của CrossOver) | Engine và thư viện Wineskin, cả hai ghim SHA-256, tải lần đầu cần | Game chọn DXMT mà không nêu engine; Steam (luôn luôn, ADR-008); người dùng chọn trong bước Advanced | Steam vẽ được form đăng nhập và thư viện (xác nhận (chạy)); cài được bản Igruha (xác nhận (chạy)) |
| Engine người dùng thêm | Thư mục có Wine, được liên kết vào `<data>/native/engines/` | Người dùng chọn | Không có lần chạy nào được ghi |

Quy tắc chọn engine (`engine_for`, xác nhận (đọc)): engine game nêu tên thì dùng engine đó; nếu không nêu (hoặc nêu `default`) và renderer là `dxmt` thì dùng Sikarugir; còn lại là Wine Staging. Bản sao engine cho DXMT là một bản clone APFS (gần như không tốn chỗ), engine gốc không bị sửa.

Sikarugir cần `DYLD_FALLBACK_LIBRARY_PATH` trỏ vào `lib` và `lib/external`; mọi trình bọc nằm trong `/usr/bin` (`nohup`, `timeout`) bị SIP xoá biến `DYLD_*` và `wineserver` hỏng (RULE-WINE-21, RULE-WINE-52, xác nhận (chạy)). Lỗi này đã sửa trong app ở c04a1d2 theo ghi chú bộ nhớ.

Nguồn: crates/library/src/adapters/engines.rs, crates/library/src/adapters/wine_installer.rs, docs/09-user-guide/PC-INSTALL.md, docs/02-architecture/adr/ADR-008-steam-shared-setup-and-supervisor.md, docs/01-business-analysis/reports/domain-expert/2026-12-21-spike-steam-games.md, docs/01-business-analysis/reports/domain-expert/2026-12-23-steam-handoff-app-prefix.md

### Renderer và khi nào chọn

| Renderer | Làm gì | Khi nào được chọn | Bằng chứng |
|---|---|---|---|
| `wined3d` | Direct3D của Wine, qua OpenGL (macOS dừng ở OpenGL 4.1) | D3D9 trở xuống; D3D10/11 trên Mac GPU AMD/Intel | BBCF, Spacewar chạy (xác nhận (chạy)); NFS khoảng 5 fps trên MacBook Intel (xác nhận (chạy), ghi chú bộ nhớ) |
| `dxvk` | D3D10/11 qua Vulkan/MoltenVK | Không còn được gợi ý cho D3D10/11 trên Mac | MoltenVK không có geometry shader (`geometryShader: 0`), game kiểm tra D3D10 dừng (xác nhận (chạy), PC-INSTALL) |
| `dxvk9` | D3D9 qua DXVK 1.10.3 | Chỉ chọn tay | Hỏng trên Mac AMD: `VK_ERROR_FEATURE_NOT_PRESENT`, "Metal does not support buffer robustness" (xác nhận (chạy), một máy) |
| `dxmt` | D3D10/11 thẳng lên Metal (3Shain/dxmt v0.80 bản "builtin", ghim SHA-256) | D3D10/11 trên chip Apple, macOS 14+ | NFS Most Wanted 2012 qua được kiểm tra D3D10 trên M5 Pro, tốc độ chưa đo (xác nhận (chạy)); Sparking ZERO vẽ được với `-dx11` (ghi chú bộ nhớ) |
| `d3dmetal` | D3D11/12 qua D3DMetal của Apple (Game Porting Toolkit) | Chương trình import `d3d12.dll` trên chip Apple, khi toolkit đã được nhập | **Chưa thử với GPTK thật** (bố cục lấy từ tài liệu Apple, test dùng thư mục giả) |

Hai điều kiện để DXMT chạy, app tự làm (xác nhận (chạy) cho NFS 2012): DLL của DXMT phải nằm trong `lib/wine` của bản sao engine (đặt trong prefix thì Wine nạp `d3d11` của chính nó và game báo "a DirectX 10 or better graphics card is required"); và `winemac.drv` phải xuất các symbol mà chỉ bản Wine kiểu CrossOver có (Wine Staging báo "Failed to create metal view ... no exported symbols needed by DXMT").

Gợi ý theo import của chương trình (`pe_info::suggest`, đọc header, không chạy): `ddraw` → cửa sổ `frame` với cnc-ddraw; `d3d8`/`d3d9` → `wined3d`, cửa sổ `zoom`; `d3d10`/`d3d11` → `dxmt` trên chip Apple, `wined3d` trên Mac AMD/Intel; `d3d12` → `d3dmetal` nếu có toolkit, không thì không gợi ý và nói lý do. Đây chỉ là lựa chọn đầu; người dùng ghi đè được.

Nguồn: docs/09-user-guide/PC-INSTALL.md, docs/09-user-guide/TROUBLESHOOTING.md, crates/library/src/adapters/wine_installer.rs, docs/01-business-analysis/reports/domain-expert/2026-12-21-diag-blazblue-cross-tag.md

### Rosetta và biến môi trường

- Các engine Wine là x86_64; trên Mac chip Apple cần Rosetta 2 (USAGE.md).
- App nhận diện chip qua tên GPU (`system_profiler`), không qua kiến trúc của chính app, vì bản build x86_64 chạy dưới Rosetta vẫn báo `x86_64` (xác nhận (đọc) và ghi chú bộ nhớ).
- `ROSETTA_ADVERTISE_AVX=1` chỉ đặt trên chip Apple khi tiến trình thật sự được Rosetta dịch; `WINEMSYNC=1` chỉ đặt trên chip Apple với Sikarugir. `env` của recipe hay profile luôn thắng (xác nhận (đọc), `wine_installer.rs`).
- Một lệnh `wine` vào prefix có wineserver chạy với `WINEMSYNC=1` phải mang cùng bộ biến; thiếu chúng thì launcher crash SIGFPE, exit 136 (RULE-WINE-50, xác nhận (chạy) cho cả bộ; biến gây lỗi cụ thể là giả thuyết).
- Rosetta ảnh hưởng âm thanh: reverb của NFS Most Wanted 2012 làm tiếng giật (xem bảng sửa lỗi).

Nguồn: docs/09-user-guide/USAGE.md, docs/09-user-guide/PC-INSTALL.md, crates/library/src/adapters/wine_installer.rs, docs/01-business-analysis/reports/domain-expert/2026-12-23-steam-handoff-app-prefix.md

### Game Porting Toolkit: không phân phối

D3DMetal thuộc Game Porting Toolkit của Apple, có điều khoản riêng; vuretro không bao giờ tải, kèm hay chạy nó (xác nhận (quyết định), AGENT.md và PC-INSTALL câu hỏi 3). Trước khi một game cần nó khởi động, app tìm toolkit ở các chỗ người ta thường để (image mount trong `/Volumes`, file `.dmg` tên giống của Apple trong Downloads hoặc Desktop), mount chỉ đọc, chép phần Direct3D vào `<data>/native/gptk/lib`, rồi detach; không chạy gì trong đó. Không tìm thấy thì bước Advanced đề nghị **Import the .dmg…** hoặc một thư mục. Game đòi `d3dmetal` khi chưa nhập toolkit, hoặc trên máy không có chip Apple, bị từ chối kèm lý do. Toàn bộ luồng này **chưa thử với toolkit thật**.

Nguồn: docs/09-user-guide/PC-INSTALL.md, AGENT.md

## Quy tắc phát hiện và thiết lập tự động

Nguyên tắc dự án: người dùng không phải cấu hình tay; app phát hiện máy và game rồi tự thiết lập, lựa chọn tay chỉ để ghi đè.

### Nguồn game và loại installer

| Đầu vào | Quy tắc | Trạng thái |
|---|---|---|
| Ảnh đĩa `.iso`, thư mục trong `pc/` | Chép cả đĩa, chạy chương trình trong `autorun.inf` hoặc chương trình duy nhất; đĩa khớp recipe thì làm theo recipe | Road Rash, Mega Man X8 có recipe (xác nhận (đọc)) |
| Installer | Nhận loại bằng chữ ký đầu file, không chạy: Setup Factory chạy nguyên; InstallShield+MSI `/s /v"/qn"`; Inno `/VERYSILENT /SUPPRESSMSGBOXES /NORESTART`; NSIS `/S`; không rõ thì chạy trong cửa sổ. Chạy im lặng mà không có gì mới thì chạy lại trong cửa sổ | Mã test với Wine giả; **chưa có installer thật nào qua wizard trên màn hình** |
| Kết quả cài | So sánh chương trình trước và sau (`programs_under`, `choose_installed`) | Xác nhận (đọc) |
| Archive `.zip`/`.7z`/`.rar` | Bốn dạng: (i) installer kèm dữ liệu, (ii) thư mục game đã cài, (iii) ảnh đĩa bên trong, (iv) installer kèm `.bin` ngoài (FitGirl, GOG). Phân loại theo tên file và magic byte, không chạy, không mount (RULE-WINE-T01, RULE-WIZA-01 đã sửa) | (i), (ii) xác nhận (chạy/đọc, BlazBlue AnkerGames); (iii), (iv) tài liệu |
| File rác trong archive | Bỏ qua `.url`, `.txt`, `.nfo`, `.diz`, `.bat`, `.sfv`; không bao giờ chạy hay đọc `.bat`, `.cmd`, `.url`, `.lnk`, `.vbs`, `.ps1`; không bao giờ chọn thư mục `Crack`/`Fix`/`keygen` (RULE-WINE-AR-02, AR-03, T05) | AR-02 xác nhận (thấy); còn lại quy tắc an toàn |
| Redistributable | Không chạy `_CommonRedist`/`Redist` dưới Wine; dùng winetricks khi game cần (RULE-WINE-AR-05) | Tài liệu |
| Bảo vệ đĩa | Đọc (không chạy) dấu hiệu SafeDisc, SecuROM, StarForce; chỉ báo, không chặn; không bao giờ đưa crack hay no-CD | Xác nhận (quyết định) |

Nguồn: docs/09-user-guide/PC-INSTALL.md, docs/01-business-analysis/reports/domain-expert/2026-12-10-torrent-handover.md, docs/01-business-analysis/reports/domain-expert/2026-12-14-wiz-archive-domain-rules.md, crates/library/data/pc_games.json

### Prefix, runtime và phiên bản Windows

| Quy tắc | Trạng thái |
|---|---|
| Mỗi game có prefix riêng `<data>/native/pc/<id>/prefix`, file `ready` ghi việc đã làm, `profile.json` ghi lựa chọn; ưu tiên recipe < profile | Xác nhận (đọc) |
| Game từ đĩa nhận `corefonts` và `vcrun2015` (`BASE_VERBS`); game từ installer hoặc thư mục đã cài mang dấu `nobase`, không nhận | Xác nhận (đọc) |
| Thư mục đã cài (dạng ii) không có installer nào mang runtime vào; có thể thiếu `vcruntime140`, `d3dx9_43` (RULE-WINE-AR-04) | Giả thuyết; BBTAG link tĩnh runtime nên không bị |
| winetricks là bản app tải về, ghim `20240105` | Xác nhận (đọc) |
| `vcrun2015` để prefix báo **Windows 7** (`winecfg -v win7`) và giữ nguyên (RULE-WINE-22, PFX-WINVER-1) | Xác nhận (chạy) cho Steam trong bản sao prefix BBTAG; ảnh hưởng tới game chưa đo |
| Prefix do app tạo không có ổ `Z:` và không liên kết thư mục người dùng (`host_access: false`); chương trình ngoài prefix phải chép vào `drive_c` (RULE-WINE-23) | Xác nhận (chạy) |
| Thư mục installer được gắn thành ổ `I:` | Xác nhận (đọc) |
| Wine không phải sandbox; bỏ `Z:` chỉ đóng cửa mặc định | Tài liệu và quy tắc dự án |
| Proxy `winmm.dll` trong thư mục game được nạp không cần override `winmm=n,b` trên Staging 11.21 (RULE-WINE-03) | Xác nhận (chạy, `loaddll`) |

Nguồn: docs/09-user-guide/PC-INSTALL.md, docs/01-business-analysis/reports/domain-expert/2026-12-21-diag-blazblue-cross-tag.md, docs/01-business-analysis/reports/domain-expert/2026-12-14-wiz-archive-domain-rules.md, docs/04-wbs/backlog.md (PFX-WINVER-1)

### Cửa sổ

| Chế độ | Khi nào | Trạng thái |
|---|---|---|
| `frame` (mặc định) | Game DirectDraw, vẽ qua cnc-ddraw v7.1.0.0 (MIT, ghim SHA-256) trong cửa sổ có thanh tiêu đề Mac | Xác nhận (đọc); không tải được thì chạy trên desktop Wine |
| `desktop` | Desktop ảo của Wine (`explorer /desktop=...`); `game_desktops.json` liệt kê game không được chạy `frame` | Xác nhận (đọc) |
| `zoom` | Game chiếm cả màn hình (Mega Man X8 mở rộng 3024 point trên Retina) được phóng to sau khi mở; cần quyền **Accessibility** | Xác nhận (đọc) |
| Cửa sổ riêng | `game_windows.json`: game chạy thẳng trong cửa sổ của nó, có thể kèm tham số | GGST, KC Ultimate Masters đã merge, chờ người dùng kiểm trên màn hình (WIN-41, WIN-42) |
| DXMT | Cửa sổ game DXMT là desktop ảo do explorer chạy; kích thước cố định 1280×800 (WIN-03) | Xác nhận (đọc) |

Nguồn: docs/09-user-guide/USAGE.md, crates/library/data/game_windows.json, crates/library/data/game_desktops.json, docs/02-architecture/DATA-DICTIONARY.md, docs/04-wbs/backlog.md (WIN-03, WIN-41, WIN-42)

### Log và thoát nhanh

| Quy tắc | Trạng thái |
|---|---|
| Mặc định `WINEDEBUG=-all`; `logs/native.log` khi đó không giải thích được lần thoát im lặng; chẩn đoán cần `VURETRO_WINEDEBUG` (ví dụ `err+all,+seh,+loaddll`) (RULE-WINE-05) | Xác nhận (chạy) |
| Khởi động trực tiếp `wine <program>`: mã thoát của `wine` là byte thấp của mã Windows (`c0000409` → 9) (RULE-WINE-07) | Xác nhận (chạy) |
| Khởi động qua `explorer /desktop=...`: mã thoát là của explorer (0) (RULE-WINE-08) | Giả thuyết (mã nguồn Wine) |
| Launcher thoát sau khi mở game thì app ngừng theo dõi và `wineserver -k` giết game (RULE-WINE-09) | Xác nhận (đọc mã); chưa thử game có launcher |
| Thông điệp Steam API `[S_API FAIL]` chỉ hiện khi bật kênh `seh` (RULE-WINE-10); thoát trong vài giây sau dòng đó là lỗi lớp Steam, không phải Wine (RULE-WINE-06) | Xác nhận (chạy) |
| Chỉ tên file có `OnlineFix` mới nhận diện bản OnlineFix; tên DLL proxy và `dlllist.txt` thì không (RULE-WINE-11) | Xác nhận (chạy) cho một bản |
| Thoát nhanh: game tự kết thúc dưới T = 15 s (DE đề nghị 15 s, khoảng chấp nhận 10-20 s; người dùng chọn) | Xác nhận (quyết định), REQ-QEXIT-01 |

Nguồn: docs/01-business-analysis/reports/domain-expert/2026-12-21-quickexit-answers.md, docs/01-business-analysis/reports/domain-expert/2026-12-21-diag-blazblue-cross-tag.md, docs/01-business-analysis/spec/pc-quickexit.md, docs/09-user-guide/TROUBLESHOOTING.md

## Bản sửa lỗi theo game và recipe trong file dữ liệu

Năm file dữ liệu được nhúng vào binary (`include_str!`). Bảng dưới tóm tắt toàn bộ nội dung hiện có. Cột "Bằng chứng" nói rõ bản sửa đã chạy trên game thật hay chưa.

| File | Game (chương trình) | Vấn đề | Bản sửa / công thức | Bằng chứng |
|---|---|---|---|---|
| `pc_games.json` (rev 3) | Road Rash 1996 (`ROADRASH.EXE`) | Cần driver Sound Blaster AWE32 và khoá registry của EA | Nhận đĩa theo `ROADRASH/ROADRASH.EXE`; chạy `D:\RoadRash\ROADRASH.EXE`, 640x480; stub `AWEMAN32.DLL`; khoá `Software\Electronic Arts\RoadRash 95` (HKCU và HKLM, view 32-bit: `Path`, `HiRes*`=1, `Inset`=0, `Intro`=0); đổi tiêu đề thành "Road Rash — Wine" | USAGE nói game được nhận và thiết lập; không có báo cáo chạy trong thư mục domain-expert |
| `pc_games.json` (rev 1) | Mega Man X8 (`Megaman X8.exe`) | Cửa sổ rộng cả màn hình (3024 point trên Retina); bản cài cần chạy `SetupReg.exe` (mục đích của nó không được ghi trong docs) | 800x600, `window: zoom`, chạy `SetupReg.exe` khi thiết lập | Commit 45b6023 "Mega Man X8 in a window of the right size"; không có báo cáo kiểm thử miền |
| `game_fixes.json` | Need for Speed: Most Wanted 2012 (`NFS13.exe`) | Reverb làm tiếng giật "như đĩa xước" khi chạy qua Rosetta | `config.NFS13Save`, mục `Sound`, `Reverb=0`, đặt một lần (dấu `fix:nfs13-reverb`) | Commit dbeb31c, CHANGELOG; backlog WIN-03 ghi "the lag was the reverb"; không tìm thấy báo cáo kiểm thử |
| `game_windows.json` | Guilty Gear -Strive- (`GGST-Win64-Shipping.exe`) | Trên desktop ảo không có thanh tiêu đề, nhảy vào góc | Chạy trong cửa sổ riêng; người dùng chọn Windowed một lần; app phóng cửa sổ | WIN-41: merge, Tester PASS mức mã; chưa kiểm trên màn hình |
| `game_windows.json` + `game_desktops.json` | Yu-Gi-Oh! Kaiba Corp Ultimate Masters (`KC Utimate Masters.exe`) | Nạp `ddraw` của Wine theo đường dẫn tuyệt đối nên cnc-ddraw vô dụng; đòi 800x600x16 mà Mac không có | Không chạy `frame`; tham số `-win` cho cửa sổ 800x600 có tiêu đề, macOS căn giữa | WIN-42: merge, Tester PASS mức mã; "NOT Done" |
| `game_windows.json` + `game_desktops.json` | DRAGON BALL Sparking ZERO (`SparkingZERO.exe`, `SparkingZERO-Win64-Shipping.exe`) | UE5 chọn D3D12, chết trên vkd3d/MoltenVK (`vkQueueSubmit`); bản Igruha kèm cnc-ddraw vô dụng | `-dx11` để dùng RHI D3D11 cho DXMT; không chạy `frame` | Dữ liệu ghi "EXPERIMENTAL, not run yet"; ghi chú bộ nhớ: vẽ được nhưng chết ở `steamclient64.dll` của FLT; người dùng đóng hồ sơ, coi game hỏng (2026-12-17) |
| `steam_hidden.json` | App ID không phải game: 228980, 250820, 1493710, 1070560, 1391110, 1628350 | Không được hiện trong thư viện | Danh sách loại trừ (REQ-STEAM-12) | 228980 xác nhận (chạy) ở G-1 (RULE-WINE-42); 250820 không có manifest ở G-1; còn lại tài liệu |

Đề xuất thêm vào file dữ liệu: **không có mục mới**. Không game nào trong các báo cáo được chạy với một bản sửa đã kiểm (BBCF chạy không cần sửa; BBTAG chết ở lớp Steam; Spacewar không cần gì). Ứng viên chỉ thêm sau khi chạy: (a) `OnlineFix.ini` `Language` cho BBTAG (ngôn ngữ là lựa chọn của người dùng; chỉ có ý nghĩa khi game chạy được); (b) override tắt overlay `gameoverlayrenderer64` cho một game Steam 64-bit nếu lần chạy cho thấy overlay gây lỗi (RULE-WINE-36, chưa chạy); (c) phiên bản Windows theo game nếu PFX-WINVER-1 đo thấy cần.

Nguồn: crates/library/data/pc_games.json, crates/library/data/game_fixes.json, crates/library/data/game_windows.json, crates/library/data/game_desktops.json, crates/library/data/steam_hidden.json, docs/02-architecture/DATA-DICTIONARY.md, docs/04-wbs/backlog.md, docs/01-business-analysis/reports/domain-expert/2026-12-21-steam-answers-g1-plan.md

## Steam trên Wine

### Phạm vi và kiến trúc đã quyết

| Điểm | Nội dung | Nguồn quyết định |
|---|---|---|
| Phạm vi | Steam (client Windows chạy dưới Wine) nằm trong phạm vi; các store client khác vẫn ngoài phạm vi; đăng nhập chỉ trong cửa sổ của Steam, vuretro không xử lý thông tin đăng nhập (RULE-WINE-18 sửa đổi) | CD-027 |
| Thiết lập | Một bộ Steam dùng chung cho mỗi tài khoản Mac, dưới `native/steam/`, chỉ chạy trên Sikarugir, prefix báo Windows 10 (đặt sau mọi bước winetricks) | ADR-008, spec steam.md REQ-STEAM-04 |
| Installer | `SteamSetup.exe` tải từ CDN của Valve, chỉ chạy khi SHA-256 nằm trong danh sách ghim; G-1 xác nhận ghim còn khớp bản hiện tại (2,380,800 byte) | ADR-009 |
| Game | Mục thư viện `steam:<appid>`, chạy bằng `-applaunch <appid>`, theo dõi tiến trình của game chứ không phải launcher; không `wineserver -k` khi game Steam kết thúc | ADR-010 |
| Nhận tiến trình | Một tiến trình thuộc prefix Steam khi nó giữ mở thư mục server Wine của prefix (`server-<hex dev>-<hex inode>`), đọc bằng `proc_pidinfo`; rồi phân loại theo đường dẫn chương trình Windows, không phân biệt hoa thường | ADR-011 |
| Dock và khay | Bản sao Sikarugir với `winemac.so` dựng lại từ wine-10.0 cộng bản vá nhỏ; người dùng chọn ẩn icon menu-bar của Steam, Steam chạy nền tới khi vuretro thoát | ADR-012 (Proposed, spike), CD-035, CD-037 |

Nguồn: docs/06-governance/decisions/CD-027.md, docs/06-governance/decisions/CD-035.md, docs/06-governance/decisions/CD-037.md, docs/02-architecture/adr/ADR-008-steam-shared-setup-and-supervisor.md, docs/02-architecture/adr/ADR-009-steam-installer-fetch.md, docs/02-architecture/adr/ADR-010-steam-games-library-and-play.md, docs/02-architecture/adr/ADR-011-steam-process-tie-by-wine-server-dir.md, docs/02-architecture/adr/ADR-012-patched-winemac-for-steam-dock-and-tray.md, docs/01-business-analysis/spec/steam.md

### Đã thấy trên máy thật (M5 Pro, Steam build 1797451042)

| Quan sát | Quy tắc |
|---|---|
| Trên Wine Staging 11.21 cửa sổ "Sign in to Steam" đen với mọi cờ CEF đã thử; desktop ảo và DXVK 1.10 làm tệ hơn | RULE-WINE-24 |
| Trên Sikarugir 10.0, prefix Windows 10, `steam.exe` không cờ: form đăng nhập vẽ được (2 lần chạy) | RULE-WINE-20 |
| Cùng các cờ CEF đưa tay trên Staging vẫn đen: nguyên nhân nằm trong engine, không ở cờ | RULE-WINE-26 (khác biệt xác nhận; cơ chế giả thuyết, ứng viên `dcomp.dll`, RULE-WINE-27) |
| Prefix Windows 7 khiến Steam lấy bản `steam_client_legacy_win64` và crash | RULE-WINE-15 |
| G-1 (2026-12-22): đăng nhập qua Steam Mobile App, vỏ client vẽ đủ; Spacewar (480) cài bằng `steam://install/480`, chạy bằng `-applaunch`, vẽ menu, chạy khoảng 36 s rồi bị dừng bằng PID | RULE-WINE-29, 31, 32, 41, 43 |
| `ActiveUser` khác 0 sau khi đăng nhập, về 0 khi thoát; `RunningAppID` = appid khi game chạy; manifest giữ `StateFlags 4` khi game chạy | RULE-WINE-29, 43 |
| Tiến trình Wine có PPID 1; tên tiến trình có thể khác hoa thường so với file; lần `-applaunch` đầu chạy `SteamService.exe /installscript` có đường dẫn thư mục game trong dòng lệnh | RULE-WINE-39, 40, 41 |
| `libraryfolders.vdf` `apps` có giá trị `0` (không phải kích thước); khoá `Universe` viết hoa; 228980 được cài kèm game đầu | RULE-WINE-42 |
| `LastOwner`, `AutoLoginUser` định danh tài khoản: không bao giờ ghi log hay lưu | RULE-WINE-44 |
| Tab Store và Community báo "We are unable to reach the server" vì DNS mạng trả `127.0.0.1` cho `store.steampowered.com`, `steamcommunity.com`; thư viện, tải, chơi vẫn chạy. Đổi DNS (`1.1.1.1`, `8.8.8.8`) sửa được trên một máy một mạng | RULE-WINE-45, STEAM-DNS-1 |
| Hand-off `steam.exe -- steam://...` sang Steam đang chạy kết thúc exit 0 trong 1 s | RULE-WINE-51 (một lần) |
| Menu từ icon menu-bar của Steam không đóng khi bấm ra ngoài hay Esc; bấm một mục thì đóng; thoát Steam mất khoảng 7 s | RULE-WINE-49, STEAM-TRAY-1 |

Nguồn: docs/01-business-analysis/reports/domain-expert/2026-12-21-diag-blazblue-cross-tag.md, docs/01-business-analysis/reports/domain-expert/2026-12-21-spike-steam-games.md, docs/01-business-analysis/reports/domain-expert/2026-12-22-g1-results.md, docs/01-business-analysis/reports/domain-expert/2026-12-22-steam-tray-menu.md, docs/01-business-analysis/reports/domain-expert/2026-12-23-steam-handoff-app-prefix.md, docs/09-user-guide/PC-INSTALL.md

### Đọc từ mã nguồn Wine và binary (chưa chạy)

- Mỗi tiến trình Wine khởi đầu không có icon Dock (`LSUIElement=1`), thành app Dock thường khi hiện cửa sổ đầu tiên và không quay lại; Steam có hai icon vì `steam.exe` và `steamwebhelper.exe` đều hiện cửa sổ (RULE-WINE-53).
- Bấm item menu-bar chỉ "kích hoạt trong 2 s" tiến trình sở hữu icon (`steam.exe`), trong khi menu do `steamwebhelper.exe` vẽ; menu thành foreground Windows mà app macOS không active, nên không nhận mất focus hay phím Esc (RULE-WINE-55, thay giả thuyết RULE-WINE-48).
- Item menu-bar là `NSStatusItem` tạo trong `explorer.exe`; mất khi chương trình xoá icon, cửa sổ chủ bị huỷ hoặc explorer kết thúc; không thiết lập Wine nào ẩn được nó (RULE-WINE-59..61). Không cờ Steam nào bỏ icon khay (RULE-WINE-62, giả thuyết).
- Trên macOS 14+, Wine chỉ xin các app Wine cùng `WINEPREFIX` nhường activation; launcher không phải Wine có thể giữ bàn phím (RULE-WINE-57). Đây là cơ sở của STEAM-KEYFOCUS-1 (vuretro nhường activation cho `org.winehq.wine`), đã merge, chờ người dùng nghiệm thu.
- `kernelbase.dll` của Sikarugir viết lại dòng lệnh `steamwebhelper.exe` (thêm `--no-sandbox --in-process-gpu --disable-gpu`), và launcher EasyAntiCheat của ELDEN RING, ARMORED CORE VI, đường dẫn launcher BG3, Witcher 3 (RULE-WINE-25, RULE-WINE-34; hiệu quả với game chưa chạy).

Nguồn: docs/01-business-analysis/reports/domain-expert/2026-12-23-steam-dock-and-tray-fix-paths.md, docs/01-business-analysis/reports/domain-expert/2026-12-23-steam-tray-icon-lifecycle.md, docs/01-business-analysis/reports/domain-expert/2026-12-21-steam-answers-g1-plan.md, docs/04-wbs/backlog.md (STEAM-KEYFOCUS-1)

### Bản phát hành có lớp Steam (không phải từ Steam)

| Loại | Quy tắc | Trạng thái |
|---|---|---|
| OnlineFix (`OnlineFix.dll`, proxy `winmm.dll`, `FakeAppId=480`) | Cần Steam đang chạy và đã đăng nhập; không có thì `SteamAPI_Init` hỏng và game thoát `c0000409` (RULE-WINE-01) | Xác nhận (chạy) cho BBTAG; cách chữa "chạy Steam cùng prefix" chưa kiểm (E2 hoãn) |
| Emulator độc lập (RUNE `steam_api.rne` + `steam_emu.ini`, kiểu Goldberg) | Không cần Steam client (RULE-WINE-02) | Xác nhận (chạy): BBCF 7312 s |
| Game cần Steam | Phải chạy cùng prefix, cùng wineserver với Steam đang chạy (RULE-WINE-14) | Giả thuyết (tài liệu) |
| Đưa emulator vào game sở hữu | Là vượt DRM; vuretro không kèm, không cấu hình (RULE-WINE-17) | Xác nhận (quyết định) |
| Anti-cheat kernel (EAC, BattlEye, EA Javelin, GameGuard, Xigncode, `*.sys`) | Nhận diện bằng dấu file; đề nghị báo, không chặn Play (RULE-WINE-35) | Tài liệu |

Nguồn: docs/01-business-analysis/reports/domain-expert/2026-12-21-diag-blazblue-cross-tag.md, docs/01-business-analysis/reports/domain-expert/2026-12-21-spike-steam-games.md, docs/01-business-analysis/reports/domain-expert/2026-12-21-steam-answers-g1-plan.md, docs/01-business-analysis/spec/pc-quickexit.md

## Sổ quy tắc RULE-WINE (đánh số hợp nhất)

Ba báo cáo ngày 2026-12-21 dùng trùng số 07..11. Câu trả lời Q-26 giữ nghĩa thoát nhanh cho 07..11 và chuyển các số trùng sang 22..26. Bảng dưới theo cách đánh số đó; `spec/domain-wine.md` (nơi bảng này phải sống) chưa được tạo.

| ID | Quy tắc (rút gọn) | Trạng thái |
|---|---|---|
| 01 | OnlineFix cần Steam đang chạy | Xác nhận (chạy) BBTAG; cách chữa chưa kiểm |
| 02 | Emulator độc lập không cần Steam | Xác nhận (chạy) |
| 03 | Proxy `winmm.dll` nạp không cần override (Staging 11.21) | Xác nhận (chạy) |
| 04 | BBCF/BBTAG là D3D9 32-bit: dùng wined3d | Xác nhận (đọc PE, BBCF chạy); BBTAG trên wined3d chưa kiểm |
| 05 | `-all` làm log vô dụng; cần `VURETRO_WINEDEBUG` | Xác nhận (chạy) |
| 06 | `[S_API FAIL]` rồi `c0000409` là lỗi lớp Steam | Xác nhận (chạy) |
| 07 | Mã thoát `wine` = byte thấp mã Windows | Xác nhận (chạy) |
| 08 | Qua explorer desktop, mã thoát là 0 | Giả thuyết |
| 09 | Launcher thoát thì `wineserver -k` giết game | Xác nhận (đọc mã) |
| 10 | `[S_API FAIL]` cần kênh `seh` | Xác nhận (chạy) |
| 11 | Chỉ tên `OnlineFix*` nhận diện bản OnlineFix | Xác nhận (chạy, một bản) |
| 12 | Verb winetricks `steam` (20240105): tắt `gameoverlayrenderer`, `libglesv2` cho webhelper | Xác nhận (đọc); hiệu quả chưa chạy |
| 13 | Preset Steam của Porting Kit: 32-bit, `renderer=gl`, `win10` | Xác nhận (đọc); hiệu quả chưa biết |
| 14 | Game cần Steam phải cùng prefix và wineserver | Giả thuyết |
| 15 | Steam hiện tại cần Windows 10+ | Xác nhận (chạy) |
| 16 | Bản SteamCMD chạy không cần client chỉ khi không có `.bind` và không thoát khi `SteamAPI_Init` hỏng | Giả thuyết; nửa BBTAG xác nhận |
| 17 | Không đưa emulator Steam vào game sở hữu | Xác nhận (quyết định) |
| 18 | Steam trong phạm vi; store khác ngoài; không xử lý credential | Xác nhận (quyết định, CD-027) |
| 19 | Không bỏ qua được cửa sổ đăng nhập bằng cờ | Giả thuyết |
| 20 | Steam vẽ được trên Sikarugir 10.0, Windows 10, không cờ | Xác nhận (chạy, 2 lần) |
| 21 | Sikarugir cần `DYLD_FALLBACK_LIBRARY_PATH`; trình bọc `/usr/bin` xoá nó | Xác nhận (chạy) |
| 22 | `vcrun2015` để prefix ở Windows 7 | Xác nhận (chạy) |
| 23 | Prefix của app không có `Z:` | Xác nhận (chạy) |
| 24 | Cửa sổ Steam đen trên Staging 11.21 | Xác nhận (chạy) |
| 25 | `kernelbase` của Sikarugir thêm cờ cho webhelper và launcher khác | Xác nhận (đọc) |
| 26 | Cùng cờ trên Staging vẫn đen: nguyên nhân ở engine | Xác nhận (khác biệt); cơ chế giả thuyết |
| 27 | `dcomp.dll` của Staging là bản thật, của Sikarugir là stub | Xác nhận (đọc); quan hệ nhân quả giả thuyết |
| 28 | Dòng log `login window painted` có cả khi cửa sổ đen | Xác nhận (đọc log) |
| 29 | `ActiveUser` khác 0 khi đã đăng nhập; `pid` không phải tín hiệu sống | Xác nhận (chạy) |
| 30 | File `.reg` trễ so với giá trị sống | Giả thuyết; chưa đo |
| 31 | Steam đăng ký `steam://`; `steam.exe` thứ hai hand-off rồi thoát | Xác nhận (chạy) cho `-applaunch`, `steam://install` |
| 32 | Game đủ khi `StateFlags` có bit 4; 228980 và tool không phải game | Xác nhận (chạy) |
| 33 | Bộ Steam 2.2 GB trước đăng nhập, cộng 0.96 GB engine | Xác nhận (đọc, một prefix) |
| 34 | `kernelbase` Sikarugir viết lại launcher EAC và vài game | Xác nhận (đọc); chưa chạy |
| 35 | Nhận anti-cheat kernel bằng dấu file | Tài liệu |
| 36 | Override overlay 64-bit phải nêu `gameoverlayrenderer64` | Xác nhận (đọc); chưa chạy |
| 37 | Môi trường tiến trình Wine không thấy qua `ps -E` | Xác nhận (chạy); phải viết lại (môi trường có trong `KERN_PROCARGS2`) |
| 38 | Tiến trình Wine giữ mở thư mục server của prefix | Xác nhận (chạy) |
| 39 | PPID của tiến trình Wine là 1 | Xác nhận (chạy) |
| 40 | Tên tiến trình khác hoa thường so với file | Xác nhận (chạy) |
| 41 | `-applaunch` lần đầu chạy `SteamService.exe /installscript` | Xác nhận (chạy) |
| 42 | `apps` = 0; `Universe`; 228980 có manifest riêng | Xác nhận (chạy) |
| 43 | `RunningAppID` là tín hiệu đang chạy | Xác nhận (chạy, một game) |
| 44 | Không log `LastOwner`, `AutoLoginUser` | Xác nhận (thấy) |
| 45 | DNS mạng chặn Store/Community, không phải lỗi Wine | Xác nhận (chạy) |
| 46 | Icon khay thành item menu-bar; không thiết lập nào tắt | Xác nhận (đọc binary) |
| 47 | Danh sách 18 tuỳ chọn Mac Driver của engine; không cái nào về khay | Xác nhận (đọc) |
| 48 | Menu không đóng vì tiến trình không active | Giả thuyết, thay bằng 55 |
| 49 | Esc không đóng menu; bấm mục thì đóng | Xác nhận (người dùng thử) |
| 50 | Lệnh `wine` phải mang cùng biến sync/Rosetta với wineserver | Xác nhận (chạy) cho bộ biến |
| 51 | Hand-off thành công: exit 0 trong 1 s | Xác nhận (chạy, một lần) |
| 52 | `/usr/bin/timeout` xoá `DYLD_*` | Xác nhận (chạy) |
| 53 | Một icon Dock cho mỗi tiến trình Wine đã hiện cửa sổ | Xác nhận (đọc nguồn) |
| 54 | Tuỳ chọn Mac Driver đặt được theo exe trong `AppDefaults` | Xác nhận (đọc nguồn) |
| 55 | Cơ chế menu khay không đóng (activation 2 s ở tiến trình sở hữu) | Xác nhận (đọc nguồn); webhelper vẽ menu là suy luận |
| 56 | Windows chỉ biết mất focus khi app Wine resign active | Xác nhận (đọc nguồn) |
| 57 | macOS 14+: chỉ app Wine cùng prefix được xin nhường | Xác nhận (đọc nguồn); tác động lên vuretro giả thuyết |
| 58 | `winemac.so` của Sikarugir khớp upstream | **Đã bị bác một phần**: spike thấy bảng `macdrv_functions` 25 mục cho Metal (ADR-012, phần sửa đổi) |
| 59..63 | Vòng đời item menu-bar; không thiết lập nào ẩn; bản vá có thể ẩn bằng đường `NIS_HIDDEN` | Xác nhận (đọc nguồn); 62 giả thuyết |

Chuỗi có tiền tố riêng: RULE-WINE-T01..T11 (tải torrent: phân loại bằng tên và magic byte, bỏ qua file không phải game, không chọn crack, quy tắc xoá bản tải) và RULE-WINE-AR-01..08 (archive). Ngoài ra các quy tắc RULE-WIZA-* của spec wiz-archive đã được DE sửa (RULE-WIZA-01, 03, 05, 07) hoặc xác nhận (08, 13).

Nguồn: docs/01-business-analysis/reports/domain-expert/2026-12-21-steam-answers-g1-plan.md (Q-26), docs/01-business-analysis/reports/domain-expert/2026-12-22-g1-results.md, docs/01-business-analysis/reports/domain-expert/2026-12-22-steam-tray-menu.md, docs/01-business-analysis/reports/domain-expert/2026-12-23-steam-dock-and-tray-fix-paths.md, docs/01-business-analysis/reports/domain-expert/2026-12-23-steam-tray-icon-lifecycle.md, docs/01-business-analysis/reports/domain-expert/2026-12-23-steam-handoff-app-prefix.md, docs/01-business-analysis/reports/domain-expert/2026-12-10-torrent-handover.md, docs/01-business-analysis/reports/domain-expert/2026-12-14-wiz-archive-domain-rules.md, docs/02-architecture/reports/ta/2026-12-23-winemac-metal-table-ruling.md

## Giới hạn đã biết và vấn đề miền còn mở

| Vấn đề | Đã biết | Chưa biết / bước tiếp |
|---|---|---|
| NFS chậm (khoảng 5 fps) | Thấy trên MacBook Intel + AMD 5500M, Staging 11.21, `wined3d` qua OpenGL 4.1; người dùng nói Porting Kit chạy mượt trên máy cơ quan; `dxvk9` hỏng trên GPU đó | Chưa đọc wrapper NFS của Porting Kit; chưa đo trên M5 Pro; các tài liệu ghi khác nhau về game nào và nguyên nhân (xem mục cuối) |
| WINE-STAGING-METAL-1 | `winemac.so` của Wine Staging không có bảng `macdrv_functions` mà DXMT cần, nên game DXMT trên Staging có thể không có Metal view (TA đọc binary) | Chưa chạy game nào; theo `engine_for` (đọc mã), game DXMT không nêu engine đã được đưa sang Sikarugir, nên trường hợp này cần xác định đường nào dẫn tới (yêu cầu tái hiện trước) |
| Bảng Metal trong bản `winemac.so` vá của Steam | Bản dựng lại từ upstream thiếu bảng 25 mục; Steam hiện chạy wined3d nên không bị ảnh hưởng | Chỉ thành vấn đề khi REQ-STEAM-21 đưa renderer Metal cho game Steam (CD-037 Q3, ràng buộc C-1) |
| PFX-WINVER-1 | Prefix game báo Windows 7 | Chưa đo ảnh hưởng trên BBCF, NFS, Sparking ZERO; thay mặc định là quyết định của người dùng |
| STEAM-TRAY-1 | Cơ chế đã đọc trong nguồn; người dùng chọn ẩn icon (CD-037) | Spike r2 chưa thử với người dùng; ADR-012 còn Proposed |
| STEAM-KEYFOCUS-1 | Đã merge | Chưa chạy trên máy thật với game Steam và game thường |
| Steam: game thật | Chỉ có Spacewar (SDK mẫu, D3D9, không `.bind`), chạy 36 s | Chưa có game thật chơi 3-5 phút; chưa thử `-silent`, cold `-silent -applaunch`, overlay, SteamStub, anti-cheat |
| Nguyên nhân Steam đen trên Staging | Khác biệt engine xác nhận | Lần chạy Staging với `dcomp=d` chưa làm |
| OnlineFix + Steam (E2) | BBTAG hỏng ở lớp Steam | Hoãn tới khi người dùng mang game lại |
| Sparking ZERO (Igruha) | Cài được trên Sikarugir; DXMT + `-dx11` vẽ; chết ở `steamclient64.dll` của FLT | Người dùng đóng hồ sơ; không mở lại nếu không được yêu cầu |
| DirectX 12 | Chỉ D3DMetal vẽ được; vkd3d qua MoltenVK chết | GPTK thật chưa thử |
| Installer thật qua wizard | Mã kiểm bằng Wine giả | Chưa có installer thật nào; `lavfilters`, `openal` chưa chạy |
| Thư mục đã cài thiếu runtime | Giả thuyết AR-04 | Chưa có game nào kiểm |
| Linux, Windows | Có mã | Chưa chạy |

Nguồn: docs/04-wbs/backlog.md (WINE-STAGING-METAL-1, PFX-WINVER-1, STEAM-TRAY-1, STEAM-KEYFOCUS-1, STEAM-1), docs/02-architecture/reports/ta/2026-12-23-winemac-metal-table-ruling.md, docs/06-governance/decisions/CD-037.md, crates/library/src/adapters/engines.rs, docs/09-user-guide/TROUBLESHOOTING.md, docs/09-user-guide/PC-INSTALL.md

## Điểm lệch và khoảng trống

Chỉ liệt kê; không sửa tài liệu nào khác trong việc này.

| # | Điểm lệch | Đường dẫn |
|---|---|---|
| 1 | `spec/domain-wine.md` chưa tồn tại, dù định nghĩa vai trò yêu cầu và mọi báo cáo DE từ 2026-12-21 trỏ tới nó; mục backlog RULE-WINE-RENUM-1 vẫn "New" | docs/01-business-analysis/spec/, docs/04-wbs/backlog.md |
| 2 | Số RULE-WINE trùng nghĩa: chẩn đoán BBTAG dùng 07..09, trả lời thoát nhanh dùng 07..11, spike dùng 10..11. `spec/steam.md` vẫn trích "RULE-WINE-07 (diagnosis)", "RULE-WINE-09 (diagnosis)", "RULE-WINE-11 (spike)" thay vì 22, 24, 26 | docs/01-business-analysis/spec/steam.md (dòng 73, 75), docs/01-business-analysis/reports/domain-expert/2026-12-21-diag-blazblue-cross-tag.md, docs/01-business-analysis/reports/domain-expert/2026-12-21-quickexit-answers.md |
| 3 | Q-26 nói chuỗi archive là RULE-WINE-AR-01..06; báo cáo archive định nghĩa AR-01..08 | docs/01-business-analysis/reports/domain-expert/2026-12-21-steam-answers-g1-plan.md, docs/01-business-analysis/reports/domain-expert/2026-12-14-wiz-archive-domain-rules.md |
| 4 | RULE-WINE-37 ("môi trường không thấy") được đề xuất ở mục 7 rồi chính báo cáo đó nói phải viết lại (môi trường có trong `KERN_PROCARGS2`); văn bản quy tắc chưa sửa | docs/01-business-analysis/reports/domain-expert/2026-12-22-g1-results.md |
| 5 | RULE-WINE-58 (winemac của Sikarugir khớp upstream) bị spike và ADR-012 sửa đổi bác (có bảng Metal 25 mục); báo cáo vòng đời icon khay vẫn dựa vào 58 | docs/01-business-analysis/reports/domain-expert/2026-12-23-steam-dock-and-tray-fix-paths.md, docs/01-business-analysis/reports/domain-expert/2026-12-23-steam-tray-icon-lifecycle.md, docs/02-architecture/adr/ADR-012-patched-winemac-for-steam-dock-and-tray.md |
| 6 | PC-INSTALL vẫn ghi store client (Steam) là non-goal và "clients of stores are not presets", trái CD-027; cùng file lại có mục Steam. Báo cáo archive (trước CD-027) cũng ghi "vuretro does not support the Steam client" | docs/09-user-guide/PC-INSTALL.md, docs/06-governance/decisions/CD-027.md, docs/01-business-analysis/reports/domain-expert/2026-12-14-wiz-archive-domain-rules.md |
| 7 | USAGE nói dùng winetricks trên máy (`brew install winetricks`); mã ghim winetricks `20240105` do app tải, TROUBLESHOOTING nói không cần Homebrew | docs/09-user-guide/USAGE.md, crates/library/src/adapters/wine_installer.rs, docs/09-user-guide/TROUBLESHOOTING.md |
| 8 | USAGE nói `"renderer": "dxvk"` cho game D3D10/11; PC-INSTALL nói DXVK không vẽ được D3D10/11 trên Mac và gợi ý `dxmt`/`wined3d`. Ngay trong PC-INSTALL, bảng "Settings that depend on what the program imports" vẫn ghi `d3d10`/`d3d11` → `dxvk` | docs/09-user-guide/USAGE.md, docs/09-user-guide/PC-INSTALL.md |
| 9 | Ba lời kể khác nhau về NFS chậm: ghi chú bộ nhớ (NFS Most Wanted / Underground 2, MacBook Intel, wined3d; Porting Kit ở máy cơ quan); TROUBLESHOOTING (NFS Most Wanted 2012, "on the owner's work Mac", không giải thích); backlog WIN-03 ("the lag was the reverb") | docs/09-user-guide/TROUBLESHOOTING.md, docs/04-wbs/backlog.md (WIN-03), ghi chú bộ nhớ project-nfs-lag-porting-kit |
| 10 | Bản sửa `fix:nfs13-reverb` không có báo cáo kiểm thử hay lần chạy ghi trong docs; bằng chứng chỉ là commit dbeb31c, CHANGELOG và một ghi chú backlog | crates/library/data/game_fixes.json, CHANGELOG.md |
| 11 | Mục Sparking ZERO trong `game_windows.json` ghi "EXPERIMENTAL, not run yet", trong khi ghi chú bộ nhớ ghi `-dx11` + DXMT đã vẽ được, và người dùng đã đóng hồ sơ coi game hỏng; dữ liệu cho một game đã đóng vẫn nằm trong binary | crates/library/data/game_windows.json, crates/library/data/game_desktops.json, ghi chú bộ nhớ project-sparking-zero-igruha-experience |
| 12 | Tên chương trình KC: dữ liệu dùng `KC Utimate Masters.exe`, backlog WIN-42 ghi `YGO KC Utimate Masters.exe`; khớp theo tên file nên một trong hai có thể sai (chưa kiểm file thật) | crates/library/data/game_windows.json, docs/04-wbs/backlog.md (WIN-42) |
| 13 | `steam_hidden.json` `about` còn ghi "not yet seen on real manifests; to be confirmed at G-1"; G-1 đã xác nhận 228980 và thấy 250820 không có manifest | crates/library/data/steam_hidden.json, docs/01-business-analysis/reports/domain-expert/2026-12-22-g1-results.md |
| 14 | PC-INSTALL "What vuretro has today" chỉ nêu `pc_games.json` và renderer `wined3d`, `dxvk`; không nhắc `dxvk9`, `dxmt`, `d3dmetal`, `game_fixes.json`, `game_windows.json`, `game_desktops.json`, `steam_hidden.json` | docs/09-user-guide/PC-INSTALL.md, docs/02-architecture/DATA-DICTIONARY.md |
| 15 | TROUBLESHOOTING câu hỏi mở 2 (native.log có được ghi cho game Wine không) đã có câu trả lời trong chẩn đoán BBTAG: `logs/native.log` chứa đầu ra Wine của lần chạy | docs/09-user-guide/TROUBLESHOOTING.md, docs/01-business-analysis/reports/domain-expert/2026-12-21-diag-blazblue-cross-tag.md |
| 16 | WINE-STAGING-METAL-1 nói game DXMT trên Staging "may get no Metal view", nhưng không nêu đường nào dẫn tới, trong khi `engine_for` đưa DXMT không nêu engine sang Sikarugir | docs/04-wbs/backlog.md, crates/library/src/adapters/engines.rs |
| 17 | Hướng dẫn BIOS trong USAGE chỉ liệt kê năm hệ; `systems.json` khai báo BIOS cho NES, PC Engine, Atari 7800, Lynx, NDS, Saturn, Dreamcast, Amiga | docs/09-user-guide/USAGE.md, crates/core/data/systems.json |
| 18 | Mục Steam trong PC-INSTALL ghi lỗi menu khay "no setting fixes it yet"; CD-037 đã chọn ẩn icon (chưa dựng xong), hướng dẫn chưa nhắc | docs/09-user-guide/PC-INSTALL.md, docs/06-governance/decisions/CD-037.md |

Khoảng trống bằng chứng: không có lần chạy nào cho D3DMetal, cho installer thật qua wizard, cho game Steam thật (ngoài Spacewar), cho Linux hay Windows; mọi kết quả Wine chỉ trên hai máy Mac đã nêu.

Nguồn: các đường dẫn trong bảng trên
