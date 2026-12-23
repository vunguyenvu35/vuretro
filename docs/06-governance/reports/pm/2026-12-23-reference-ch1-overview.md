---
id: REF-CH1-OVERVIEW
status: draft
date: 2026-12-23
author-role: pm
sources: docs/00-overview/CHARTER.md, docs/00-overview/PLAN.md, docs/00-overview/context.md, docs/04-wbs/backlog.md, docs/06-governance/PENDING-DECISIONS.md
links: docs/06-governance/reports/pm/2026-12-23-reference-ch8-governance.md, docs/04-wbs/backlog.md, docs/00-overview/PLAN.md
---
# Chương 1 — Tổng quan dự án và kế hoạch

Chương này tổng hợp các tài liệu nền về tầm nhìn, phạm vi, các bên liên quan, milestone và backlog của vuretro tại ngày 2026-12-23, để đối chiếu với bản gốc. Chương chỉ ghi lại những gì có trong tài liệu, không quyết định gì thay stakeholder. Ở chỗ tài liệu không nói đến, chương ghi "chưa có trong tài liệu". Ở chỗ các tài liệu nói khác nhau, chương nêu ra trong mục cuối, "Điểm lệch và khoảng trống".

## 1.1 Tầm nhìn và mục tiêu

| Hạng mục | Nội dung theo tài liệu |
|---|---|
| Sản phẩm | Ứng dụng chơi game retro đa nền tảng (Rust workspace + Tauri + Svelte). Console chạy qua libretro cores; game Windows chạy qua Wine trên macOS (renderer DXVK, DXMT, D3DMetal; engine và fix riêng cho từng game) |
| Mục tiêu trong PLAN | "a retro gaming app with a real UI, running on macOS, Windows and Linux" |
| Nguyên tắc sản phẩm | Người dùng không phải cấu hình gì bằng tay: ứng dụng tự nhận diện máy và game rồi tự thiết lập; chọn tay chỉ dùng để ghi đè |
| Đối tượng người dùng | Trước hết là công cụ cá nhân của stakeholder; được thiết kế để người hâm mộ retro khác và người chơi game PC trên Mac cũng dùng được mà không cần cấu hình (CHARTER mục 10, câu 1; phần "có thể mở rộng" được ghi là ý kiến, không có bằng chứng) |
| Phân phối | Hiện là công cụ cá nhân, không phân phối thương mại; phát hành công khai chỉ khi stakeholder yêu cầu (CHARTER mục 10, câu 4) |
| Tiêu chí thành công | Giữ tiêu chí "Verified by" của PLAN và quy tắc "spec, tests và Tester PASS trước khi merge"; hiện chưa có chỉ tiêu định lượng (CHARTER mục 6 và mục 10, câu 5) |
| Nền tảng phát triển | Phát triển trên macOS; CI nhắm macOS, Ubuntu, Windows nhưng GitHub CI đang tắt cho đến khi người dùng yêu cầu build (rủi ro R-01) |

CHARTER được stakeholder duyệt ngày 2026-12-15 ở mức "tailored-light". Năm câu hỏi mà tài liệu cũ chưa trả lời đã được chốt theo khuyến nghị của PM ("theo khuyến nghị của PM cho cả 5 câu"), ghi trong CD-021.

Nguồn: docs/00-overview/CHARTER.md, docs/00-overview/PLAN.md, docs/00-overview/context.md, docs/06-governance/decisions/CD-021.md

## 1.2 Phạm vi

### 1.2.1 Trong phạm vi (theo CHARTER mục 3)

| Mảng | Nội dung | Milestone trong PLAN |
|---|---|---|
| Chơi console qua libretro | Registry hệ máy dạng dữ liệu (32 hệ trong `crates/core/data/systems.json` ngày 2026-12-15), chọn core theo hệ máy, cài core trong app, core options, save slot có ảnh thu nhỏ, rewind, cheats, đổi đĩa, CRT scanlines | M1-M3 |
| Thư viện | Quét, nhận diện bằng DAT, collections, cover art (nguồn opt-in và ảnh của người dùng), điều hướng bằng gamepad | M4 |
| Game PC Windows qua Wine trên macOS | Recipe (`pc_games.json`), fix đã biết (`game_fixes.json`), chọn renderer và engine | chưa gắn milestone trong PLAN |
| Điều khiển | Bàn phím, gamepad, gán lại nút; kiểm tra và nhập BIOS | Phase 2, M2 |
| Gói cài đặt | macOS `.dmg`, gói Windows và Linux | M1 |
| Đã lên kế hoạch, chưa bắt đầu | RetroAchievements, netplay; bật core render phần cứng cho N64, PSP, GameCube, PS2, 3DS (đường OpenGL đã có trong runner, nhưng app khóa các hệ này bằng `HARDWARE_RENDERER = false`) | M5 |

Các phần phạm vi được thêm sau CHARTER (2026-12-15) qua quyết định của stakeholder:

| Thêm vào | Ngày | Căn cứ |
|---|---|---|
| Tải torrent từ magnet hoặc file `.torrent` do người dùng đưa vào (TOR-39) | 2026-12-10 | CD-012 (trước CHARTER, nhưng CHARTER không ghi) |
| Trình cài game PC nhận zip, 7z, rar (WIZ-ARCHIVE) | 2026-12-14 | backlog WIZ-ARCHIVE, ADR-004 |
| Steam bản Windows chạy dưới Wine trong vuretro (STEAM-1); chỉ macOS, Steam for Mac nằm ngoài phạm vi | 2026-12-21 | CD-027, CD-028 (Q-06, Q-07) |

### 1.2.2 Ngoài phạm vi (theo CHARTER mục 4 và các CD)

| Ngoài phạm vi | Căn cứ |
|---|---|
| Phát hành kèm ROM, BIOS hoặc Apple Game Porting Toolkit; người dùng tự nhập | AGENT.md "Non-negotiable", CHARTER mục 4 |
| Sao chép code từ dự án có giấy phép không tương thích | CHARTER mục 4, CD-004 Q3 |
| Đưa secret vào repository | CHARTER mục 4 |
| Hỗ trợ Wine trên Linux; game PC trên Windows chạy native, không qua tính năng Wine | CHARTER mục 10, câu 2 |
| Phân phối thương mại | CHARTER mục 10, câu 4 |
| Các store client khác (EA App, Ubisoft Connect, Origin, Epic, GOG Galaxy) | CD-027 mục 3 |
| Mọi thứ chưa có trong mục 3 của CHARTER cho đến khi stakeholder đưa vào backlog | CHARTER mục 4 |

### 1.2.3 Ràng buộc và giả định

| Ràng buộc / giả định | Nguồn |
|---|---|
| Hành vi Wine mới được kiểm chứng trên một máy (R-02) | CHARTER mục 5, risks.md |
| Đa số tính năng được kiểm chứng bằng test với fake; kiểm tra với game thật còn ít (chỉ SNES và GBA với ROM tổng hợp, theo PLAN 2026-11-18) | PLAN "Last updated" |
| Dự án một người, chạy Kanban kèm milestone; chỉ làm item ở trạng thái Selected | AGENT.md, CHARTER mục 5 |
| Nói với người dùng bằng tiếng Việt; code, docs, commit bằng tiếng Anh | AGENT.md "Conventions" |
| Giấy phép mã nguồn vuretro: MIT (CD-022); core FBNeo, snes9x, Genesis Plus GX có giấy phép phi thương mại, nên app phải miễn phí và core được tải lúc cài | CD-022, PLAN "Ordering and risks" |

Nguồn: docs/00-overview/CHARTER.md, docs/00-overview/PLAN.md, docs/06-governance/decisions/CD-012.md, docs/06-governance/decisions/CD-022.md, docs/06-governance/decisions/CD-027.md, docs/06-governance/decisions/CD-028.md, docs/04-wbs/backlog.md

## 1.3 Các bên liên quan và quyền quyết định

| Loại quyết định | Người quyết định |
|---|---|
| Yêu cầu mới, thay đổi yêu cầu, nghiệm thu | Người dùng (vuvn) |
| Phạm vi, độ ưu tiên, những gì hiển thị mặc định, phát hành, công bố | Người dùng |
| Kiến trúc (ADR) | Người dùng, theo đề xuất của TA |
| Production/release (tag phiên bản, gói, công bố) | Người dùng, khi được hỏi |
| Push lên `main` một thay đổi đã có PASS của Tester | PM (theo chỉ thị thường trực của người dùng ngày 2026-12-07) |

Người dùng là stakeholder duy nhất. Đội ngũ là các agent, mỗi agent một vai trò: PM, BA, Designer, TA, Engineer, Tester, domain expert. Quyền hạn của từng vai trò nằm ở Chương 8, mục 8.1. Ngoài stakeholder và các agent, tài liệu không nêu thêm bên liên quan nào khác (người dùng cuối khác, đối tác, pháp lý): chưa có trong tài liệu. Riêng CD-012 Q4 có ghi rằng một luật sư sẽ xem lại câu chữ cảnh báo torrent trước khi phát hành công khai.

Nguồn: AGENT.md, docs/00-overview/CHARTER.md, docs/06-governance/decisions/CD-012.md

## 1.4 Milestone và trạng thái

### 1.4.1 Bảng roadmap (PLAN, cập nhật lần cuối 2026-11-18)

| Giai đoạn | Phạm vi | Kiểm chứng bằng | Trạng thái trong PLAN |
|---|---|---|---|
| Phase 0 | Workspace, CI, fake core | `make ci` | Xong |
| Phase 1 | Runner chạy được game | `make dev`, `make play ROM=…` | Đang làm: thiếu kiểm tra game thật trên 3 OS (chuyển sang M1) |
| Phase 2 | Tauri UI | `make dev` | Đã có bản đầu; override theo hệ máy/game và kiểm tra cửa sổ trên Windows/Linux đã chuyển sang M1/M2 |
| M1 Nền tảng phát hành được | Kiểm tra game thật trên 3 OS, cài core trong app, bộ cài, updater | Cài từ gói, chơi không cần terminal | Đang làm: đã có cài core trong app, `.dmg` macOS chưa ký, workflow release; còn mở kiểm tra 3 OS, ký số, Flatpak, updater |
| M2 Trải nghiệm chơi | `wgpu`, shader, menu trong game, slot có ảnh, UI core options, rewind | Chơi thật | Đang làm: đã có core options, slot có ảnh, CRT scanlines, rewind, cheats; còn mở wgpu, menu Esc, một số tùy chọn điều khiển |
| M3 Thêm hệ máy | Registry dạng dữ liệu, wave 1 và 2, multi-disc | `make cores` + ROM | Đã đăng ký wave 1 và 2 (trừ Sega CD, DOS), có đổi đĩa; mới chơi thử SNES và GBA |
| M4 Thư viện phong phú | Nhận diện bằng hash, cover art, collections, UI điều khiển bằng gamepad | Thư mục ROM lớn | Đang làm: DAT, collections, cover art opt-in, điều hướng gamepad đã có; còn mở gom nhóm đĩa, ảnh người dùng (PLAN ghi ảnh người dùng ở cả "done" lẫn "open") |
| M5 Nâng cao | RetroAchievements, core render phần cứng, netplay | Theo từng tính năng | "not started"; riêng phần chặn an toàn cho hệ 3D và backup/restore thư viện đã được tick xong trong mục M5 |

### 1.4.2 Tiêu chí "Done when" của từng milestone

| Milestone | Done when |
|---|---|
| M1 | Trên máy sạch của mỗi OS: cài gói, cài core từ app, thêm ROM và chơi được; CI build được bộ cài; cập nhật từ phiên bản N lên N+1 chạy được |
| M2 | Game chạy toàn màn hình, đúng tỷ lệ, có CRT shader; Esc mở menu; slot có ảnh thu nhỏ; sửa core options trong app; rewind chạy ít nhất trên SNES |
| M3 | Mỗi hệ wave 1 chơi được một game thật; thêm hệ wave 2 chỉ đụng tới dữ liệu và test |
| M4 | Thư mục 1000+ ROM hiện đúng tên và cover cho phần lớn file; toàn bộ UI dùng được chỉ với gamepad |
| M5 | Theo từng tính năng: một game thật chạy được (mở khóa một achievement; một game N64 render được; hai máy chơi netplay được) |

Thứ tự trong PLAN: M1 trước; M2 và M3 song song; M4 sau M3; M5 chỉ khi có nhu cầu. Theo CD-021, M5 là roadmap chứ không phải cam kết.

### 1.4.3 Trạng thái thực tế so với milestone

Chưa milestone nào được ghi là đã đóng. Chưa có retrospective nào: trong repo chỉ có template `docs/06-governance/templates/retro.md`. Từ 2026-11-18, phần lớn công việc trong backlog (Home UI-09/UI-31/UI-32/UI-39/UI-40, trình cài từ archive WIZ-ARCHIVE, runtime cho game PC BASE-*, Steam STEAM-1, bộ tài liệu chuẩn DOC-16) không được gắn vào M1-M5 trong PLAN. Bản nháp MoSCoW và điểm cắt cho M1-M5 (PRO-24) đã được Selected nhưng xếp sau UI-09, và PLAN.md giữ nguyên cho đến khi người dùng duyệt bản nháp.

Nguồn: docs/00-overview/PLAN.md, docs/00-overview/CHARTER.md, docs/06-governance/decisions/CD-021.md, docs/04-wbs/backlog.md (PRO-24, DOC-16-PLANSTALE)

## 1.5 Tóm tắt backlog

### 1.5.1 Số lượng theo trạng thái

Backlog có 264 dòng item tại ngày 2026-12-23. Các trạng thái chuẩn là New → Triaged → Ready → Selected → In progress → Awaiting test → Done, cộng thêm Blocked và Cancelled. Trong thực tế, ô trạng thái thường bắt đầu bằng một từ rồi mô tả thêm tiến độ. Vì vậy bảng dưới nhóm theo tình trạng thực mà phần mô tả cho thấy, không theo từ đầu tiên (xem mục 1.7).

| Nhóm | Số item | Ghi chú |
|---|---|---|
| A. Selected, đang làm hoặc chờ bước tiếp | 19 | Gồm cả item đang tạm dừng (parked) hoặc bị chặn bởi một CD |
| B. Đã merge hoặc đã có PASS, chờ stakeholder nghiệm thu hoặc chờ Tester | 26 | Phần lớn "NOT Done until the stakeholder looks" |
| C. Done | 43 | |
| D. Đóng theo cách khác (Cancelled, Resolved, Answered, Decided, gộp vào item khác, spike xong) và Ready | 8 | |
| E. New (chưa Selected) | 168 | |
| Tổng | 264 | |

### 1.5.2 Nhóm A — Selected, đang làm

| ID | Tiêu đề (tóm tắt) | Level | Tình trạng theo backlog |
|---|---|---|---|
| STEAM-1 | Tích hợp Steam (client Windows dưới Wine) | 2 | Slice 1-3 đã merge (slice 3 là 35150c3); tiếp theo slice 4 (dọn dẹp, docs); không phát hành giữa chừng (CD-032) |
| STEAM-TRAY-1 | Menu tray của Steam không đóng, hai icon Dock | 2 (nâng từ 1, CD-035) | Spike `winemac.so` đã vá, đang build lại r2 theo CD-037; chờ stakeholder chạy thử; ADR-012 vẫn Proposed |
| PLAY-LOCK-01 | Khóa các game khác khi đã có một game đang mở | 2 (nâng từ 1, CD-036) | Spec và screen spec đã duyệt, tech design sẵn sàng; build bắt đầu sau khi slice 3 của STEAM-1 merge |
| WIZ-ARCHIVE | Trình cài PC nhận zip/7z/rar | 2 | Các bước 0, 1, 1b, 3a, 4a, 5a đã merge; 3b Selected và đang làm; 4b, 5b chưa bắt đầu |
| WIZ-ARCHIVE-5B3B | Bước 5b và 3b của WIZ-ARCHIVE | 2 | Pending; 3b FAIL ba lần do test chập chờn DEF-WIZA3B-04 (P-11) |
| BASE-CABEXTRACT | Cung cấp cabextract cho winetricks | 2 | Lần chạy thật đầu tiên thành công 2026-12-15; chưa Done: chưa xác nhận cửa sổ game, kiểm tra Gatekeeper, máy Intel |
| DOC-16 | Bộ tài liệu chuẩn (parent của DOC-16.1-16.13) | 2 | Selected 2026-12-15 (CD-020) |
| DOC-16.13 | Ma trận truy vết yêu cầu (RTM) | 2 | Selected, có thể bắt đầu, làm cuối; chủ sở hữu là Tester |
| UI-09 | Màn Home kiểu console ("Big picture") | 2 | W1, W2, W4 và W3 bước 1-5 đã merge; bước 6-7 và W5 chưa bắt đầu |
| TOR-39 | Tải game bằng torrent | 2 | Selected nhưng các slice S2, S3, S4, S5b, S6 bị chặn bởi CD-013 (mở từ 2026-12-10); ADR-003 vẫn Proposed |
| WIN-41 | Cửa sổ game PC căn giữa, có title bar | 2 | In progress: GGST đã merge một phần; còn mở việc căn giữa và CD-014 Q2 |
| WIN-42 | KC Ultimate Masters hiển thị toàn màn hình | 1 | In progress: đã merge cách khởi chạy `-win`; còn một số điểm chưa kiểm |
| WIN-43 | Văn bản hướng dẫn cho KC Ultimate Masters | 0 | Selected; nằm trên nhánh `win-44-reset-game-settings` đã park, chưa merge |
| WIN-44 | "Reset game settings" cho KC | 2 | Selected nhưng park từ 2026-12-14; nhánh có PASS, chưa merge |
| WIN-45 | KC Ultimate Masters crash ngẫu nhiên | 1 | Chỉ Selected bước 1 (domain expert điều tra) |
| GPT-01 | Lỗi thiết kế thẻ "Game Porting Toolkit / D3DMetal" trong wizard PC | 1 | Selected, chờ ảnh chụp hoặc mô tả của người dùng |
| DES-16 | Mọi item UI cần thiết kế để Tester đối chiếu | 1 | Selected (người dùng nêu) |
| PRO-24 | Bản nháp MoSCoW và điểm cắt cho M1-M5 | 1 | Selected 2026-12-09, xếp sau khi UI-09 hoàn tất |
| UI-23 | Ghi chú theo dõi W3 của UI-09 | 1 | Tracking (bên trong UI-09) |

### 1.5.3 Nhóm B — Đã merge hoặc có PASS, chờ nghiệm thu hoặc chờ Tester

| ID | Tiêu đề (tóm tắt) | Level | Tình trạng theo backlog |
|---|---|---|---|
| STEAM-KEYFOCUS-1 | Game mở từ vuretro nhận bàn phím ngay, không cần click | 2 | Merged 4c46fcb 2026-12-23 theo yêu cầu stakeholder, trước khi chạy thật; AC-01..03 chờ stakeholder kiểm trên bản build từ `main` |
| PC-QUICKEXIT-1 | Thông báo khi game PC tự thoát nhanh (OnlineFix) | 2 | Merged 8cb013c 2026-12-21 sau PASS r2; chưa chạy Wine hay game thật |
| BASE-RETRY | Game thêm từ thư mục cứ chạy lại "Installing Windows runtimes" | 2 | PASS r2, merged fb41290 2026-12-15; chỉ Done khi stakeholder chạy thật BlazBlue (T-01) |
| UI-PCART | Ảnh tile cho game PC từ icon của exe | 2 | Mọi bước đã merge; chờ stakeholder xem app thật |
| UI-39 | Home: khung chọn cố định, tỷ lệ nhỏ hơn | 2 | Merged 8e5dfb6 2026-12-11; chờ xem trên màn hình thật |
| UI-40 | Home: lọc theo hệ máy | 2 | Merged, PASS headless; chờ người dùng xem |
| SET-13 | Settings chia sáu tab | 2 | Merged 2ea5b59 sau PASS tĩnh |
| ZIP-SPACE | Kiểm tra dung lượng trống trước khi giải nén | 2 | Merged 0091796; chưa thử với archive 17 GB thật hay ổ đầy |
| ZIP-PROGRESS | Thông báo trung thực khi giải nén archive lớn | 2 | Merged 0091796; như trên |
| ZIP-ZSTD | Zip có nén zstd (BlazBlue 17,4 GB) | 1 | Merged b7d3c1c; PASS chỉ trên macOS, headless |
| UI-LAUNCHCARD-TEXT | Thẻ setup hiện câu dễ hiểu thay cho output thô | 1 | Merged 2026-12-14; chưa Done cho đến khi stakeholder xem lần chạy đầu thật |
| WIZ-PICKER-TEXT | Bộ chọn file trong wizard | 1 | Merged 549c54e; chờ người dùng xem |
| GFX-09 | NFS MW 2012 thiếu title bar ở lần tải đầu | 1 | Awaiting test: fix đã viết, chưa thấy chạy |
| POS-10 | Cửa sổ game Wine mở ở giữa màn hình | 1 | Awaiting test: build được, chưa thấy chạy; cần quyền Accessibility |
| DOC-16.1 | Glossary | 1 | Tester PASS; vẫn draft, chờ stakeholder duyệt (P-15) |
| DOC-16.2 | Charter | 1 | Tester PASS; charter đã duyệt |
| DOC-16.3 | SRS (ISO 29148, rút gọn) | 2 | Tester PASS r3, đã commit |
| DOC-16.4 | Danh mục use case | 1 | Tester PASS r3, đã commit |
| DOC-16.5 | Làm mới SAD (42010 + C4) | 2 | Tester PASS r3, đã commit |
| DOC-16.6 | Data dictionary | 1 | Tester PASS r3, đã commit |
| DOC-16.9 | Bộ bảo mật và pháp lý (SECURITY, THIRD-PARTY-NOTICES) | 1 | Tester PASS r3; chờ stakeholder duyệt câu chữ pháp lý (P-15) |
| DOC-16.10 | CONTRIBUTING, hướng dẫn vận hành, FAQ | 1 | Tester PASS r3, đã commit |
| DOC-16.11 | Kế hoạch release và release notes | 1 | Tester PASS r1/r2; chờ 7 câu hỏi RELEASE (P-16) |
| LIC-PROJECT | Thống nhất giấy phép dự án thành MIT | 1 | "Done-pending-Tester" từ 2026-12-15 |
| DEF-012 | Xóa game Windows nhưng thư mục còn lại | 1 | Fix trên nhánh worktree, chờ Tester (ghi ngày 2026-12-07) |
| STO-18 | Xóa game Windows: hỏi trước, báo save bị xóa theo | 2 | Đã build trên nhánh worktree, chờ Tester (ghi ngày 2026-12-07) |

### 1.5.4 Nhóm C — Done

| Mảng | ID (level) |
|---|---|
| Quy trình và tài liệu điều hành | PRO-18 (1), PRO-19 (1), PRO-20 (1), PRO-21 (1), PRO-22 (2), PRO-23 (1), PRO-25 (1), PRO-26 (1), PRO-28 (2), PRO-30 (2), PRO-31 (2), PRO-33P (0), DOC-11 (0), DOC-12 (0), DOC-14 (2) |
| Bộ tài liệu chuẩn và sơ đồ | DOC-16.7 (2), DOC-16.8 (1), DOC-16.12 (1), DIAG-1 (1), DIAG-2 (1) |
| Home, Library UI | UI-31 (2), UI-32 (2), UI-03 (1), UI-05 (1), UI-06 (0), UI-10 (1), UI-12 (1), UI-13 (1), UI-15 (1), DES-17 (1) |
| Lưu trữ, cài đặt game PC | STO-01 (2), WIZ-ARCHIVE-4A-D01 (1), WIZ-ARCHIVE-4A-D02 (1), WIZ-ARCHIVE-4A-D03 (1), WIZ-ARCHIVE-4A-Q16 (1), WIZ-ARCHIVE-4A-CHECKEVT (0), INST-DIAG-1 (1), INST-DIAG-2 (1), INST-DIAG-4 (0), BASE-RETRY-FMT (0) |
| Steam và app | STEAM-STATE-1 (2), STEAM-HANDOFF-1 (1), APP-IMPORTS-1 (0) |

Các item C có nhắc "chưa xác minh trong cửa sổ Tauri thật" (ví dụ DES-17, UI-03, UI-05, UI-06, UI-10, STO-01): stakeholder vẫn cần xem lại trên app thật (PENDING-DECISIONS T-04).

### 1.5.5 Nhóm D — Đóng theo cách khác, và Ready

| ID | Tiêu đề (tóm tắt) | Level | Trạng thái |
|---|---|---|---|
| REL-07 | Push các commit của 2026-12-07 | 0 | Cancelled (đã có DOC-12 thay thế) |
| UI-PLAYBANNER-CUT | Dòng thứ hai của banner Playing bị cắt | 0 | Gộp vào PLAY-LOCK-01 (CD-036, F-3) |
| DOC-16-Q67 | Mâu thuẫn tài liệu về save slot | 0 | Resolved (stakeholder đã phán quyết); bản sửa chưa commit, Tester cần kiểm |
| DOC-16-Q07 | Mâu thuẫn tài liệu về auto coin | 0 | Resolved; như trên |
| BASE-CAUSE | Nguyên nhân winetricks lỗi với BlazBlue | 1 | Answered: thiếu cabextract (dẫn tới BASE-CABEXTRACT) |
| BBTAG-PLAY-1 | Spike chơi game cần Steam | 1 | Spike xong 2026-12-21; phần build chuyển sang STEAM-1 (CD-027) |
| PRO-35P | Mục tiêu cargo riêng cho bản extract sạch | 0 | Decided (CD-031); tiêu chí (2) còn mở: template và role file chưa cập nhật |
| DOC-01 | Mục "known fixes" và engine copies trong PC-INSTALL.md | 0 | Ready (chưa Selected) |

### 1.5.6 Nhóm E — New (chưa Selected; stakeholder đặt độ ưu tiên)

| Mảng | Số item | ID (chỉ ghi level khi là 2) |
|---|---|---|
| Cài đặt và khởi chạy game PC (Wine) | 47 | SND-02 (2), WIN-03, REN-04 (2), DEP-05 (2), INS-06, UI-LAUNCHCARD-DEF-001, UI-LAUNCHCARD-DEF-002, UI-LAUNCHCARD-N1, UI-LAUNCHCARD-VAGUE, UI-LAUNCHCARD-LOG, UI-LAUNCHCARD-FEEDBACK, BASE-WINVER, BASE-PREINST, BASE-ALLGAMES, BASE-RETRY-OBS-1..4, BASE-PROGRESS, GAME-LOG, BASE-WINETRICKS-FETCH, INST-DIAG-3, -5, -6, -7, -8, -9, -10, -11, -12, INST-ENG-1, INST-ENG-2, INST-TEST-1, INST-DEBT-1, INST-ENGINE-1, INST-NOTE-1, SPARK-ARGS-1, SPARK-UI-1, SPARK-DDRAW-1, SPARK-FIT-1, PC-HANDOFF-1, QEXIT-LOGSPIKE-1, QEXIT-GRACE-1, HOME-SLOT-NOTICE-1, PFX-WINVER-1 (2), RAISE-WRONG-WINE-1, WINE-STAGING-METAL-1 |
| Trình cài từ archive (WIZ-ARCHIVE, ZIP) | 42 | ZIP-WIN-UBUNTU, UI-PCWIZ-TEXTSIZE, UI-WHY-CONTRAST, DEF-WIZA5A-04, WIZ-ARCHIVE-LAYOUT2, -CRASH, -PEAK, -VOLNAME, -CAP, -O1..O4, -REQ18, -3A-M4, -3A-ZIPUP, -3A-RAR, -3A-CASE, -3A-TAURI, -3A-DEC, -STORAGE, -WAITTEXT, -G1, -SHOTS, -CANCEL-LIST, -EVENT-JOB, -MOCK, -B3, -4A-ZIPPROT, -4A-CANCELRESET, -4A-PRECLAIM, -4AFIX-FLAT, -4AFIX-HINT, -4AFIX-DOMTEST, -4AFIX-T86TEXT, -4AFIX-MOCKUP, -4A-7ZHDR, -4A-ONSTAGED, -Q15C, -REQSENTENCE, -REDBUILD, -SILENTWAIT |
| Home, Library, Settings UI | 39 | SET-14, SET-15, SET-16, UI-04, UI-07, UI-08, UI-11, UI-14, UI-16..UI-22, UI-24..UI-30, UI-33..UI-38, UI-41, UI-42, UI-43, UI-PCART-BA24, UI-PCART-WINEXE, UI-PCART-DEF4-03, UI-PCART-NATICON, UI-PCART-DEFUI-02, SHOTS-UPDTOAST-1, ADDMENU-WRAP-1, DLG-INERT-1 |
| Bảo mật và giấy phép | 15 | SEC-AUDIT-1, SEC-AUDIT-1.1 (2), 1.2, 1.3, 1.4, 1.5, 1.6, 1.7, 1.8 (2), 1.9, 1.10 (2), LIC-NOTICES, LIC-UNRAR, LIC-UNRAR-NOTE, TOR-40 |
| Quy trình, công cụ test, CI | 10 | PRO-27, PRO-29, PROC-FMT-TAURI, TST-08, TST-09, FLAKY-ENV-NESTED, RUNNER-FLAKY-1, LIB-WINE-FLAKY-1, DEF-UITEST-01, APP-LINT-1 |
| Tài liệu | 9 | DOC-13, DOC-14 (dòng thứ hai, debt), DOC-15, DEF-DOC167-13, DEF-DOC16R3-04, DEF-SCRINV-01, DOC-16-GLOSSQ, DOC-16-PLANSTALE, DOCS-HOMEPATH-1 |
| Steam | 6 | STEAM-DNS-1 (2), STEAM-HOME-1 (2), STEAM-ENGINE-MARK-1, STEAM-ANTICHEAT-1, APP-CPU-MARGIN-1, RULE-WINE-RENUM-1 |

Nguồn: docs/04-wbs/backlog.md, docs/06-governance/PENDING-DECISIONS.md (T-04)

## 1.6 Việc tiếp theo theo tài liệu

PM không đặt thứ tự ưu tiên. Bảng dưới chỉ liệt kê bước tiếp theo mà từng tài liệu đã ghi; thứ tự thực hiện do stakeholder quyết định.

| Việc | Bước tiếp theo đã ghi | Ai cần hành động | Nguồn |
|---|---|---|---|
| STEAM-1 | Slice 4: dọn dẹp, dòng "Not goals" trong PC-INSTALL.md, docs cuối; không phát hành giữa chừng | Engineer, Tester, PM | backlog STEAM-1, CD-032 |
| STEAM-KEYFOCUS-1 | Stakeholder kiểm AC-01..03 trên bản build từ `main` | Stakeholder | backlog |
| STEAM-TRAY-1 | Engineer build lại spike r2 (D1 + P-a2); stakeholder chạy thử; nếu được duyệt thì làm spec, design, build theo ADR-012 | Engineer, stakeholder, TA | CD-037 |
| PLAY-LOCK-01 | Build (level 2, test trước) sau khi STEAM-1 slice 3 merge; TA trả lời P-09 (c) | Engineer, TA | CD-036 |
| WIZ-ARCHIVE | Bước 3b (đang làm), rồi 4b, 5b; quyết định P-11 về test chập chờn | Engineer, Tester, stakeholder | backlog, P-11 |
| DOC-16.13 | RTM, do Tester làm | Tester | backlog |
| Thử trên máy thật | T-01 BlazBlue, T-02 Gatekeeper cabextract, T-03 máy Intel, T-04 nghiệm thu UI-39, UI-40, UI-LAUNCHCARD-TEXT, UI-PCART và các item UI cũ | Stakeholder | PENDING-DECISIONS mục B |
| Quyết định đang chờ | P-10 đến P-25 (gồm CD-013, CD-014 Q2, 7 câu hỏi RELEASE, 11 câu hỏi TEST-PLAN) | Stakeholder | PENDING-DECISIONS mục A; Chương 8 mục 8.5 |
| Item New | 168 item chờ stakeholder Selected; không agent nào được bắt đầu | Stakeholder | backlog |

Nguồn: docs/04-wbs/backlog.md, docs/06-governance/PENDING-DECISIONS.md, docs/06-governance/decisions/CD-032.md, docs/06-governance/decisions/CD-036.md, docs/06-governance/decisions/CD-037.md

## Điểm lệch và khoảng trống

| # | Điểm lệch | Tài liệu liên quan |
|---|---|---|
| L1-01 | PLAN.md cập nhật lần cuối 2026-11-18. PLAN ghi "20 systems" và bảng Gaps ghi "Only 4" hệ máy, trong khi CHARTER (2026-12-15) ghi registry có 32 hệ. Đã có item DOC-16-PLANSTALE (New) và câu hỏi P-17 | docs/00-overview/PLAN.md, docs/00-overview/CHARTER.md, docs/04-wbs/backlog.md |
| L1-02 | PLAN không nhắc đến game PC qua Wine, Steam, torrent hay trình cài từ archive. Các mảng này chiếm phần lớn backlog nhưng không gắn vào milestone nào | docs/00-overview/PLAN.md, docs/04-wbs/backlog.md |
| L1-03 | PLAN ghi M5 là "not started", nhưng mục M5 có hai dòng đã tick (chặn an toàn cho hệ 3D; backup/restore). CHARTER ghi đường render OpenGL đã có trong runner | docs/00-overview/PLAN.md, docs/00-overview/CHARTER.md |
| L1-04 | PLAN mục M4 ghi ảnh cover do người dùng đặt là đã xong, nhưng bảng roadmap lại ghi "user art open" | docs/00-overview/PLAN.md |
| L1-05 | PLAN.md không có front matter, trái với quy ước tài liệu trong AGENT.md | docs/00-overview/PLAN.md, AGENT.md |
| L1-06 | context.md ghi CHARTER là "draft until the user approves", nhưng CHARTER đã `approved` ngày 2026-12-15. Dòng "Docs" của context.md liệt `UI.md`, `PLAN.md` ngay sau `docs/02-architecture/ARCHITECTURE.md`, không ghi đường dẫn, dễ hiểu nhầm là chúng nằm cùng thư mục (thực tế ở `docs/03-design/` và `docs/00-overview/`) | docs/00-overview/context.md, docs/00-overview/CHARTER.md |
| L1-07 | Phạm vi trong CHARTER (2026-12-15) không có torrent (CD-012, 2026-12-10), trình cài từ archive (WIZ-ARCHIVE) và Steam (CD-027, 2026-12-21); CHARTER chưa được sửa theo | docs/00-overview/CHARTER.md, docs/06-governance/decisions/CD-012.md, docs/06-governance/decisions/CD-027.md |
| L1-08 | Ô trạng thái của UI-31, UI-32, DOC-14 bắt đầu bằng "Selected" nhưng cuối ô lại ghi "Done … merged to main". PC-QUICKEXIT-1, UI-39, UI-40, UI-PCART cũng bắt đầu bằng "Selected" dù đã merge | docs/04-wbs/backlog.md |
| L1-09 | Backlog dùng nhiều trạng thái ngoài bộ chuẩn: "Tester PASS", "Merged", "Done-pending-Tester", "Resolved", "Answered", "Tracking", "Pending", "Spike done", "Decided", "Folded into". STEAM-KEYFOCUS-1 dùng "Awaiting test" cho tình trạng "đã merge, chờ nghiệm thu". Hiện không có trạng thái "Merged, awaiting acceptance" | docs/04-wbs/backlog.md, docs/06-governance/process.md |
| L1-10 | Mã DOC-14 bị dùng cho hai item khác nhau (dòng 43: tái cấu trúc docs, Done; dòng 52: ba lỗi nhỏ trong docs, New) | docs/04-wbs/backlog.md |
| L1-11 | Bốn dòng (ZIP-SPACE, ZIP-PROGRESS, UI-LAUNCHCARD-TEXT, UI-LAUNCHCARD-FEEDBACK) chỉ có 5 cột: acceptance criteria và trạng thái bị dồn chung một ô | docs/04-wbs/backlog.md (dòng 108, 109, 111, 118) |
| L1-12 | Hai mục "Decisions waiting for the user" và "Done today (2026-12-07)" nằm giữa bảng. Từ WIZ-ARCHIVE-STORAGE trở đi (dòng 163 đến 286), các dòng là phần tiếp của bảng nhưng không có dòng tiêu đề, nên có thể không hiển thị thành bảng | docs/04-wbs/backlog.md |
| L1-13 | Mục "Decisions waiting for the user" trong backlog chỉ nêu CD-013, không có CD-014 Q2 và các P-xx trong PENDING-DECISIONS. Dòng đầu backlog ghi "decides 2026-12-21", nhưng ngày này đã qua | docs/04-wbs/backlog.md, docs/06-governance/PENDING-DECISIONS.md |
| L1-14 | Cùng một test chập chờn `other_threads_do_not_count_as_nested` được ghi ở bốn item: TST-08, FLAKY-ENV-NESTED, INST-TEST-1, RUNNER-FLAKY-1 | docs/04-wbs/backlog.md |
| L1-15 | LIC-NOTICES (New) ghi "the repo has no third-party notices file", nhưng `THIRD-PARTY-NOTICES.md` đã có (DOC-16.9) | docs/04-wbs/backlog.md, THIRD-PARTY-NOTICES.md |
| L1-16 | DEF-012 và STO-18 ghi "awaiting the Tester" trên nhánh worktree từ 2026-12-07, không có cập nhật nào sau đó. PM chưa kiểm tra nhánh còn tồn tại hay không | docs/04-wbs/backlog.md |
| L1-17 | TOR-39 có trạng thái Selected, nhưng phần lớn slice bị chặn bởi CD-013 từ 2026-12-10. Trạng thái Blocked (có lý do) không được dùng | docs/04-wbs/backlog.md, docs/06-governance/process.md |
| L1-18 | Chưa có retrospective nào, và chưa milestone nào được đóng, nên chưa có lần soát xét theo nhịp milestone | docs/06-governance/process.md (Cadence), docs/06-governance/templates/retro.md |
| L1-19 | PENDING-DECISIONS ghi "232 backlog rows", backlog hiện có 264 dòng | docs/06-governance/PENDING-DECISIONS.md, docs/04-wbs/backlog.md |

Nguồn: docs/00-overview/PLAN.md, docs/00-overview/CHARTER.md, docs/00-overview/context.md, docs/04-wbs/backlog.md, docs/06-governance/PENDING-DECISIONS.md, docs/06-governance/process.md, AGENT.md
