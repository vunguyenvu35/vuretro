---
id: REF-APPENDIX-A
status: draft
date: 2026-12-23
author-role: pm
sources: the "Điểm lệch và khoảng trống" tables of the eight chapter files (2026-12-23-reference-ch1..ch8)
links: docs/presentation/vuretro-reference-2026-12-23.docx, docs/06-governance/reports/pm/2026-12-23-reference-front.md, scripts/docs-reference/build.sh
---
# Phụ lục A — Tổng hợp điểm lệch và câu hỏi chờ quyết định

Phụ lục này là sổ tổng hợp, do PM lập từ mục "Điểm lệch và khoảng trống" của tám chương. Phụ lục không sửa điểm nào và không quyết định điểm nào. Mã trong ngoặc (ví dụ "Ch4 D-01", "Ch5 #1") trỏ tới dòng tương ứng trong bảng cuối chương đó.

## A.1 Số điểm lệch theo chương

| Chương | Vai trò | Số dòng trong bảng điểm lệch | Ghi chú |
|---|---|---|---|
| 1. Tổng quan và kế hoạch | PM | 19 | L1-01 đến L1-19 |
| 2. Yêu cầu nghiệp vụ | BA | 22 | kèm 4 câu hỏi cho PM (Q-01 đến Q-04) |
| 3. Kiến thức miền | Domain expert | 18 | kèm một đoạn về khoảng trống bằng chứng |
| 4. Kiến trúc | TA | 19 | D-01 đến D-19 |
| 5. Thiết kế giao diện | Designer | 21 | |
| 6. Chất lượng và kiểm thử | Tester | 33 | nhóm A đến E (A: 7, B: 7, C: 4, D: 10, E: 5); nhóm F là phần chưa kiểm chứng của chương |
| 7. Triển khai và hướng dẫn sử dụng | Engineer | 21 | |
| 8. Quản trị | PM | 15 | L8-01 đến L8-15 |
| **Tổng** | | **168** | Một số điểm được nhiều chương cùng nêu, nên 168 không phải số điểm lệch riêng biệt |

## A.2 Chủ đề xuyên chương

Các chủ đề dưới đây được ít nhất hai chương nêu. Mỗi chủ đề đã được đối chiếu với mục cuối của các chương được dẫn.

| # | Chủ đề | Chương nêu |
|---|---|---|
| X-01 | **Steam đã có trên `main` nhưng tài liệu nền vẫn ghi chưa xây hoặc ngoài phạm vi.** SAD, ADR README, ADR-008..011, INTERFACE-SPEC, DATA-DICTIONARY và SECURITY-PRIVACY ghi Steam "accepted, not built"; UI.md ghi STEAM-1 "not built"; SCREEN-INVENTORY thiếu các màn Steam; PC-INSTALL ghi Steam là non-goal; USAGE không có mục Steam; CHARTER và PLAN không nhắc Steam | Ch1 L1-02, L1-07; Ch3 #6, #18; Ch4 D-01, D-04, D-05, D-12, D-19; Ch5 #1, #8; Ch7 #11, #14, #16 |
| X-02 | **Tài liệu kiến trúc và thiết kế chưa theo kịp các merge khác** (WIZ-ARCHIVE, BASE-RETRY, STEAM-KEYFOCUS-1): số lệnh và payload trong INTERFACE-SPEC, cabextract trong SAD và SECURITY-PRIVACY, tệp mới trong DATA-DICTIONARY, trạng thái trong UI.md, số test trong TEST-PLAN | Ch4 D-02, D-03, D-07, D-11, D-18; Ch5 #2, #3, #7; Ch6 E (TEST-PLAN mục 12) |
| X-03 | **SRS và USE-CASES thiếu 5 spec mới** (base-runtimes-retry, keyfocus, play-lock, pc-quickexit, steam): SRS chỉ lập chỉ mục 235 REQ của 7 spec; USE-CASES không có use case tương ứng; GLOSSARY và bảng NFR chưa có thuật ngữ và NFR của các spec này | Ch2 #1, #2, #20, #21; Ch6 E (SRS mục 6) |
| X-04 | **Trạng thái backlog cũ.** STO-18 và DEF-012 vẫn ghi "awaiting the Tester" dù báo cáo PASS đã có trên `main`; mã DOC-14 dùng cho hai item; nhiều ô trạng thái ngoài bộ chuẩn hoặc bắt đầu bằng "Selected" dù đã merge | Ch1 L1-08, L1-09, L1-10, L1-16; Ch5 #14; Ch6 C; Ch7 #20 |
| X-05 | **Quy tắc miền Wine chưa có nơi chứa và số hiệu trùng.** `spec/domain-wine.md` chưa tồn tại; RULE-WINE-07..11 mang nghĩa khác nhau giữa các báo cáo và spec; cần đánh số lại (RULE-WINE-RENUM-1 vẫn New). Riêng `spec/CLEANROOM-LOG.md` (AGENT.md và SRS NFR-LIC-02 dẫn tới) chưa tồn tại: chỉ chương 2 nêu | Ch2 #9, #10, #11; Ch3 #1, #2, #3 |
| X-06 | **Hướng dẫn người dùng tự mâu thuẫn.** Winetricks: USAGE bảo `brew install winetricks`, trong khi TROUBLESHOOTING, CHANGELOG và THIRD-PARTY-NOTICES nói app tự tải bản ghim. DXVK: USAGE nói dùng `dxvk` cho D3D10/11, PC-INSTALL nói DXVK không vẽ được D3D10/11 trên Mac. Steam: PC-INSTALL ghi là non-goal nhưng có mục Steam | Ch3 #6, #7, #8; Ch7 #12, #13, #14 |
| X-07 | **Hạng mục Done hoặc đã merge mà không có báo cáo PASS** (WIN-41, WIN-42, LIC-PROJECT, PRO-18/19/28/33P, DIAG-1/2, phần dư DOC-16, STO-01 sau DEF-004, STEAM-KEYFOCUS-1 chỉ PASS ở mức mã); thay đổi chỉ ở docs được merge không qua Tester, trái câu chữ hiện tại của process.md; bản sửa `fix:nfs13-reverb` không có báo cáo kiểm thử | Ch3 #10; Ch6 B, D; Ch8 L8-11, L8-13 |
| X-08 | **Trạng thái spec và tech-design không theo kịp build, và tài liệu do vai trò khác viết.** Nhiều screen spec còn `draft` dù đã merge; tech-design STEAM-1 và PC-QUICKEXIT-1 còn "approved-for-build"; một số spec và SECURITY-PRIVACY có `author-role: engineer` trong nhà của vai trò khác | Ch2 #14, #16; Ch4 D-14, D-16; Ch5 #12, #13 |
| X-09 | **Engine Wine mặc định và phạm vi `game_fixes.json` được tả khác nhau** (Sikarugir Wine 10.0 hay Wine Staging 11.21; fix áp cho game Windows hay game macOS native); đường dẫn tới WINE-STAGING-METAL-1 chưa rõ theo `engine_for` | Ch2 #6, #7; Ch3 #16 |
| X-10 | **Kế hoạch, điều lệ, sổ rủi ro và sổ quyết định chờ đã cũ.** PLAN cập nhật lần cuối 2026-11-18 và không có Wine, Steam, torrent; CHARTER chưa có torrent, WIZ-ARCHIVE, Steam; hai danh sách rủi ro tách rời; PENDING-DECISIONS không nhắc CD-025..CD-037 và ngày soát xét 2026-12-21 đã qua; chưa có retrospective nào | Ch1 L1-01..L1-07, L1-13, L1-18, L1-19; Ch8 L8-02..L8-05 |
| X-11 | **Quy ước tài liệu không đều**: thiếu front matter hoặc dòng `Role:` đặt sai chỗ (PLAN, ADR-001/002, ba báo cáo Designer, nhiều báo cáo Tester và bàn giao Engineer); ngày trong front matter khác ngày trong tên tệp hoặc trong nội dung | Ch1 L1-05; Ch4 D-15; Ch5 #20; Ch6 D, E; Ch7 #21; Ch8 L8-10 |
| X-12 | **Số slot save state**: Q-06 (10 slot) đã giải quyết trong GLOSSARY nhưng SRS và USE-CASES còn ghi mở; DEVELOPMENT.md vẫn ghi `.state1..4` trong khi USAGE và TROUBLESHOOTING nói 10 slot | Ch2 #5; Ch7 #3 |

## A.3 Câu hỏi đang mở mà các chương nêu

Bảng chỉ ghi lại câu hỏi và người được chương nêu là người trả lời; không có khuyến nghị mới. Các khuyến nghị đã có (nếu có) nằm trong chương nguồn và trong `docs/06-governance/PENDING-DECISIONS.md`.

| # | Câu hỏi | Ai trả lời (theo chương) | Chương |
|---|---|---|---|
| Q-A01 | P-10 đến P-25: thêm kiểm `cargo fmt` cho `src-tauri`; test chập chờn của WIZ-ARCHIVE 3b; ưu tiên năm item BASE-*; mặc định kiểm tra cập nhật; chạy `cargo metadata` có mạng; duyệt GLOSSARY, SECURITY-PRIVACY, THIRD-PARTY-NOTICES; bảy câu hỏi RELEASE; cập nhật PLAN; DIAGRAM-STYLE D6; xoá worktree `ui-28`; 11 câu hỏi TEST-PLAN; Select LIC-UNRAR; thư mục tạm trên màn Disk space; Select DEF-SCRINV-01 và DEF-DOC167-13; CD-013 (torrent) và ADR-003; CD-014 Q2 (kiểu cửa sổ mặc định game PC) | Stakeholder | Ch8 mục 8.5.1; Ch1 mục 1.6 |
| Q-A02 | ADR-012 (`winemac.so` đã vá cho Steam) còn Proposed, chờ stakeholder duyệt kết quả chạy thử spike (CD-037) | Stakeholder, theo đề xuất của TA | Ch8 mục 8.5.1; Ch3 (STEAM-TRAY-1) |
| Q-A03 | Hai item loại "needs a decision" chưa có file CD: INST-DIAG-6 (giá trị trần 6 giờ cho bộ cài), INST-ENG-2 (mặc định đề xuất khi cài lỗi); SEC-AUDIT-1.4 (P-13) cũng chưa có CD | Stakeholder; PM lập CD | Ch8 mục 8.5.1, L8-15 |
| Q-A04 | Thử trên máy thật: T-01 BlazBlue Centralfiction; T-02 Gatekeeper với cabextract; T-03 Mac Intel; T-04 nghiệm thu UI-39, UI-40, UI-LAUNCHCARD-TEXT, UI-PCART và các item UI cũ; STEAM-KEYFOCUS-1 AC-01..03 trên bản build từ `main` | Stakeholder | Ch8 mục 8.5.2; Ch1 mục 1.6 |
| Q-A05 | Bảy câu hỏi phát hành của RELEASE.md (số phiên bản và 1.0, khoá ký, chứng chỉ Apple/Windows, xoá tag thử, tag nào đã publish, cổng phát hành, ai khởi động workflow) | Stakeholder | Ch7 mục 7.5; Ch8 P-16 |
| Q-A06 | Có cập nhật SRS mục 6 và USE-CASES cho 5 spec mới không | PM giao; BA thực hiện | Ch2 Q-01 |
| Q-A07 | Engine mặc định hiện nay là gì | Domain expert hoặc TA xác nhận | Ch2 Q-02 |
| Q-A08 | `game_fixes.json` áp cho loại game nào | TA xác nhận | Ch2 Q-03 |
| Q-A09 | Có tạo `spec/domain-wine.md` và `spec/CLEANROOM-LOG.md` không, và có đánh số lại RULE-WINE (Q-26 của steam.md) không | PM (chương 2 hỏi PM) | Ch2 Q-04; Ch3 #1, #2 |
| Q-A10 | Màn Library của UI-PCART: không tìm thấy quyết định chọn phương án B trong các tệp đã đọc, dù SCREEN-INVENTORY ghi đã vẽ theo B | Stakeholder | Ch5 #6 |
| Q-A11 | REQ-SET-04 (Settings vừa màn hình) không đạt ở ba tab, đang chờ PM hoặc người dùng | PM, stakeholder | Ch5 #17; Ch6 A |
| Q-A12 | PLAY-LOCK-01 thêm trường IPC `Overview.playing` và đề xuất không có ADR riêng; cần PM duyệt ngoại lệ hoặc có ADR-013 | PM (ngoại lệ), stakeholder (nếu có ADR) | Ch4 D-17 |
| Q-A13 | Câu hỏi mở trong tài liệu kiến trúc: DATA-DICTIONARY Q-1..Q-17, SECURITY-PRIVACY Q1..Q9, INTERFACE-SPEC mục 10 | Theo từng tài liệu nguồn | Ch4 mục 4.13 |
| Q-A14 | PFX-WINVER-1: prefix game báo Windows 7; thay mặc định là quyết định của người dùng | Stakeholder | Ch3 (giới hạn đã biết) |
| Q-A15 | Hai nhánh worktree của DEF-012 và STO-18 còn tồn tại không; PM chưa kiểm tra | PM | Ch1 L1-16 |

## A.4 Điều chưa kiểm chứng của bản đối chiếu

- Các chương được viết bằng cách đọc tài liệu và danh sách tệp; không chạy build, test hay chương trình nào (mỗi chương ghi phần chưa kiểm chứng của mình).
- Phụ lục A chỉ đối chiếu các mục cuối của tám chương với nhau; PM không mở lại tài liệu gốc để kiểm từng điểm lệch.
- Mục lục được điền sẵn tiêu đề; số trang trong mục lục được Word điền khi cập nhật trường (Word hỏi khi mở tệp).
