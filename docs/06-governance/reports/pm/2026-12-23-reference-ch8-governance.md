---
id: REF-CH8-GOVERNANCE
status: draft
date: 2026-12-23
author-role: pm
sources: AGENT.md, docs/06-governance/process.md, docs/06-governance/PENDING-DECISIONS.md, docs/06-governance/decisions/CD-001.md … CD-037.md, docs/06-governance/risks.md, .claude/agents/*.md, docs/00-overview/PLAN.md (risk table)
links: docs/06-governance/reports/pm/2026-12-23-reference-ch1-overview.md, docs/06-governance/process.md, docs/06-governance/PENDING-DECISIONS.md
---
# Chương 8 — Quản trị dự án

Chương này tổng hợp cách vuretro được điều hành tại ngày 2026-12-23: các vai trò và quyền hạn, quy trình theo level, quy tắc kiểm tra theo phạm vi, toàn bộ quyết định của stakeholder (CD-001 đến CD-037), các quyết định còn chờ và sổ rủi ro. Phương pháp đang dùng là "Building Software with an Agent Team" v1.0, áp dụng từ 2026-12-09 (PRO-22) và cập nhật lên v1.1.0 ngày 2026-12-11 (PRO-28). Mọi thay đổi quy trình (PRO-18 đến PRO-35) được ghi trong bảng "Revisions" của process.md, có người dùng duyệt. Chương chỉ ghi lại những gì có trong tài liệu; chỗ nào tài liệu không nói đến thì ghi "chưa có trong tài liệu".

## 8.1 Đội ngũ và quyền hạn

### 8.1.1 Nguyên tắc chung

| Nguyên tắc | Nội dung |
|---|---|
| Stakeholder | Người dùng (vuvn) là stakeholder duy nhất. Các agent là đội ngũ, mỗi agent một vai trò |
| Session chính | Chỉ điều phối qua subagent, không làm thay việc của vai trò nào. Với việc nhỏ (level 0/1) có thể giao thẳng cho Engineer và Tester, nhưng vẫn phải báo cáo những gì đã kiểm tra |
| Bảo đảm vai trò (PRO-19) | Mỗi lần giao việc đặt `subagent_type` đúng vai trò, không bao giờ dùng general-purpose. Mọi báo cáo mở đầu bằng `Role: <role>`; báo cáo thiếu dòng này thì giao lại |
| Khung chuyên gia (PRO-20) | Prompt giao việc mở đầu bằng một câu xác định vai trò là chuyên gia bậc thầy trong lĩnh vực, sau đó là chỉ dẫn dòng đầu `Role:` |
| Định nghĩa vai trò | Bản gốc ở `.claude/agents/`; bản trung lập công cụ ở `.agent/roles/`; kỹ năng đã kiểm chứng theo vai trò ở `.agent/skills/<role>/` (PRO-31) |

### 8.1.2 Vai trò, sở hữu và giới hạn

| Vai trò | Việc chính | Sở hữu | Không được |
|---|---|---|---|
| PM | Lập kế hoạch, giữ backlog và các decision request, gán level khi tiếp nhận, review cuối, merge, báo cáo người dùng; là vai trò duy nhất được cài hoặc đổi công cụ môi trường (có ghi lại lệnh) | PLAN.md, backlog.md, `decisions/`, `.claude/agents/` (chỉ thay đổi qua "Revisions"); cùng người dùng sở hữu AGENT.md và process.md | Quyết định phạm vi, ưu tiên, mặc định, phát hành; viết code hoặc test; merge khi chưa có PASS; hạ level mà không ghi lý do |
| BA | Phân tích yêu cầu thành requirement có ID và tiêu chí nghiệm thu kiểm chứng được, viết bằng ngôn ngữ thường (bước 1, level 2) | `docs/01-business-analysis/spec/` | Chưa có trong tài liệu, ngoài các quy tắc chung |
| Designer (thêm 2026-12-08) | Screen spec, mockup, tiêu chí hình ảnh đo được; giữ các quy tắc thiết kế UI | `docs/03-design/<ITEM>/` (trừ tech-design), `docs/03-design/UI.md` | Viết code sản phẩm; tuyên bố PASS |
| TA (thêm 2026-12-08) | Technical design, SAD, ADR; review kế hoạch của Engineer xem có đúng thiết kế không; trả lời câu hỏi khả thi | `ARCHITECTURE.md`, `docs/02-architecture/adr/`, `docs/03-design/<ITEM>/tech-design.md` | Viết code hoặc test; tuyên bố PASS. ADR do người dùng quyết |
| Engineer | Lập kế hoạch triển khai, viết test trước, rồi code, trên nhánh hoặc worktree; viết handoff report | `crates/`, `src-tauri/`, `ui/`, `crates/library/data/` | Tuyên bố công việc đã xong; tự merge |
| Tester | Kiểm thử độc lập sau handoff; là vai trò duy nhất được tuyên bố PASS | `docs/01-business-analysis/spec/tests/`, test plan, báo cáo test và defect | Chưa có trong tài liệu, ngoài các quy tắc chung |
| Domain expert | Kiến thức về Wine trên macOS, Rosetta, các lớp dịch Metal/D3D (DXVK, DXMT, D3DMetal), bộ cài game, đặc thù từng game | Quy tắc domain trong `docs/01-business-analysis/spec/` (ví dụ `domain-wine.md`) | Chưa có trong tài liệu, ngoài các quy tắc chung |

Báo cáo của mỗi vai trò nằm trong `reports/<role>/` của thư mục số tương ứng: ba và domain-expert ở 01, ta ở 02, designer ở 03, tester ở 05, pm và main ở 06, engineer ở 08. Muốn thêm một vai trò mới phải trả lời được cả ba câu: vai trò đó sở hữu tài liệu mà chưa vai trò nào sở hữu, chặn một gate, và cần quyền khác. Ngoài ra cần người dùng duyệt và chạy thử trên một item thật. Các vai trò Reviewer, Security, SRE, DBA, Tech Writer chưa được dùng; riêng Reviewer đã bị từ chối ở CD-004 Q4 = A.

Nguồn: AGENT.md, docs/06-governance/process.md ("Who owns which file", "Roles in use", "Delegation instruction"), .claude/agents/*.md

## 8.2 Quy trình, level và gate

### 8.2.1 Tiếp nhận yêu cầu

| Loại yêu cầu | Hướng xử lý |
|---|---|
| Tính năng mới, thay đổi hành vi | Vào backlog ở trạng thái "New", chờ người dùng đặt ưu tiên |
| Bug blocker/major trên bản đã phát hành | Vào backlog với ưu tiên cao; người dùng quyết định khi nào chen vào |
| Bug nhỏ, chỉnh nhỏ | Vào backlog với ưu tiên thường, thường là level 0 hoặc 1 |
| Nợ kỹ thuật | Vào backlog với loại `debt`, ghi cái giá của việc để lại và điều kiện để trả nợ |
| Câu hỏi | Trả lời trực tiếp; nếu dẫn tới thay đổi thì tạo item |
| Cần người dùng quyết định | Viết decision request `CD-NNN.md` có hạn chót; item bị chặn ghi rõ CD nào |

Các trạng thái: New → Triaged → Ready → Selected → In progress → Awaiting test → Done; ngoài ra có Blocked và Cancelled (item bị hủy không bao giờ bị xóa). Không agent nào bắt đầu một item chưa ở trạng thái Selected.

| Định nghĩa | Nội dung |
|---|---|
| Definition of Ready | Requirement hoặc tiêu chí có ID; đã viết tiêu chí nghiệm thu; đã lên kế hoạch test; không còn phụ thuộc dở dang; không có CD đang mở |
| Definition of Done | Spec đã cập nhật; test xanh; một vai trò khác (Tester) đã kiểm; không vi phạm giấy phép hay quy tắc bất di bất dịch; tài liệu đã cập nhật (guide, UI.md, ARCHITECTURE, CHANGELOG); tài liệu chuẩn bị ảnh hưởng (SRS, SAD, data dictionary, interface spec, test plan, RTM, glossary) đã cập nhật và Tester đã kiểm (PRO-33) |
| Một luồng, một item | Mỗi luồng mang đúng một ID backlog. Phát hiện mới thì tạo item mới. Item lớn hơn khoảng 5 ngày thì tách ra |

### 8.2.2 Level 0/1/2

| Level | Ví dụ | Điều kiện | Luồng |
|---|---|---|---|
| 0 Sửa nhanh | Lỗi chính tả, câu chữ, một dòng trong file JSON, nâng bản vá thư viện | Dưới khoảng 30 phút; người dùng không thấy hành vi thay đổi; không ảnh hưởng bảo mật, dữ liệu hay API | Engineer sửa, test hiện có vẫn xanh → Tester xác nhận → PM commit lên `main` và push |
| 1 Việc nhỏ | Bug nhỏ, chỉnh nhỏ | Tối đa nửa ngày; mô tả được hành vi trong 1-3 câu; không có điều kiện nâng cấp | PM viết tiêu chí → Engineer viết test fail rồi sửa trên nhánh → Tester → PM merge |
| 2 Tính năng | Mọi việc còn lại | Kích thước M/L hoặc có điều kiện nâng cấp | Đủ bảy bước |

Điều kiện nâng thẳng lên level 2: đụng tới xác thực, secret, dữ liệu cá nhân; thay đổi định dạng dữ liệu lưu trữ, API, hoặc định dạng profile/recipe; thay đổi những gì người dùng thấy mặc định hoặc cần stakeholder quyết; tiêu chí không viết gọn trong 1-3 câu; ước lượng vượt level; FAIL hai lần. Không ai được tự ý hạ level. Theo handbook v1.1, có thể dùng bảng chấm điểm (0-12) để tham khảo khi level chưa rõ, nhưng bảng này không thay cho các điều kiện trên.

### 8.2.3 Bảy bước (level 2) và các gate

| # | Vai trò | Sản phẩm | Gate sang bước sau |
|---|---|---|---|
| 0 | Stakeholder | Change Request hoặc tin nhắn được PM ghi lại | Đủ rõ để BA làm |
| 1 | BA (+ domain expert, + Designer nếu có màn hình) | Spec có ID và tiêu chí nghiệm thu | Spec ở trạng thái `approved` |
| 2 | TA | Tech design; đề xuất ADR khi kiến trúc, định dạng dữ liệu, API hoặc dependency thay đổi | Design đã lưu; ADR được người dùng Accept |
| 3 | Engineer | Kế hoạch (TA review), test trước, code trên nhánh, handoff | Test xanh, các check theo phạm vi xanh, handoff sạch (PRO-34); nếu có màn hình thì đã có screen spec và ảnh chụp trang thật |
| 4 | Tester | Báo cáo test, mỗi defect một báo cáo | PASS: mọi case xanh, 0 blocker/major |
| 5 | PM | Cập nhật backlog, PLAN, CHANGELOG; merge | Các check của diff vừa merge xanh trên `main` |
| 6 | PM → người dùng | Báo cáo ngắn | – |

Gate thiết kế (UI): trước bước 3 phải có screen spec và mockup PNG trong `docs/03-design/<ITEM>/`. Màn hình mới phải được người dùng duyệt. Engineer chụp trang thật bằng `node scripts/ui-shots.mjs`; Designer so sánh với mockup; Tester kiểm các tiêu chí đo được.

### 8.2.4 Ngoại lệ đã ghi nhận và quy tắc kèm theo

| Quy tắc / ngoại lệ | Căn cứ |
|---|---|
| Level 0 commit thẳng lên `main` sau khi Tester xác nhận; level 1 và 2 đi qua nhánh/worktree; PM tự push sau PASS, không hỏi lại, không bao giờ `--force` | CD-003 Q1 B, chỉ thị 2026-12-07, AGENT.md |
| Không áp dụng "fast lane" cho level 0; không có cột token; không có báo cáo tuần; sổ rủi ro được soát xét ở mỗi milestone | CD-003 Q2 A, Q3 B, Q4 B |
| Engineer viết test fail trước; Tester thêm case độc lập và kiểm tra mutation | CD-004 Q2 A |
| Clean-room: khi người dùng gọi tên một nguồn bị hạn chế, chỉ BA và domain expert được đọc, mỗi lần đọc ghi vào CLEANROOM-LOG.md | CD-004 Q3 B |
| Không viết lại lịch sử đã bàn giao hoặc đã merge; chỉ PM cài công cụ môi trường | process.md (PRO-22) |
| Gộp nhiều item level 0 cùng loại vào một thay đổi; không gộp các loại khác nhau | process.md (PRO-22) |
| Mỗi decision request hỏi tối đa 5 câu hỏi nghiệp vụ, có khuyến nghị kèm bằng chứng hoặc ghi "opinion, no evidence" | process.md (PRO-22) |
| AGENT.md và process.md chỉ thay đổi qua một dòng có ngày trong "Revisions", được người dùng duyệt | process.md |

Nguồn: docs/06-governance/process.md, AGENT.md, docs/06-governance/decisions/CD-003.md, docs/06-governance/decisions/CD-004.md

## 8.3 Quy tắc kiểm tra theo phạm vi (CD-006)

### 8.3.1 Nguyên tắc

| Điểm | Nội dung |
|---|---|
| Mặc định | Chỉ chạy những check và test bao phủ file đã thay đổi và tính năng đang làm; phần không đụng tới thì không chạy |
| Bộ test đầy đủ | `cargo test --workspace`, test của `src-tauri`, toàn bộ `npm test`, mọi kịch bản ui-shots: chỉ chạy khi người dùng nói "test all". Không còn tự động bắt buộc khi đổi Cargo.toml, khi merge level 2 hay khi push |
| Khi không chắc | Mở rộng tới phạm vi bao phủ gần nhất (crate, rồi các crate phụ thuộc trực tiếp) và ghi rõ phần nào không chạy; không bao giờ bỏ qua mà không nói |
| Ai quyết | Engineer chạy check theo phạm vi cho handoff. Tester lấy phạm vi từ `git diff --name-only`, liệt kê từng check dưới dạng `run: kết quả` hoặc `skipped: lý do`. Khi merge, PM chỉ chạy những check còn thiếu |
| Đánh đổi đã chấp nhận | "`main` luôn xanh" trở thành "`main` được giữ xanh bằng các check của diff đã merge". Đây là sự nới lỏng cam kết thật, người dùng chấp nhận (CD-006 mục 4c) |
| Ngoài lời người dùng (đã đánh dấu) | `cargo fmt --all --check` vẫn chạy với mọi thay đổi `.rs`; `cargo check` và `npm run build` được giữ làm check; phạm vi "dependents" hiểu là phụ thuộc trực tiếp (CD-006 mục 4a-g) |

### 8.3.2 Bảng quyết định (rút gọn)

| Đường dẫn thay đổi | Check |
|---|---|
| `docs/**`, `*.md`, `AGENT.md`, `CLAUDE.md`, `.claude/agents/**`, `.agent/**`, `LICENSE` | Không chạy; đọc lại diff |
| `crates/**/*.rs` | fmt, clippy, test của crate đổi; clippy và test liên quan của crate phụ thuộc trực tiếp; với core, library, controls, settings, play, procon thì thêm `cargo check` trong src-tauri |
| `src-tauri/src/**` và cấu hình Tauri | Clippy và test của module đổi (`--manifest-path src-tauri/Cargo.toml`) |
| `crates/core/data/*.json` / `crates/library/data/*.json` | Test của `vuretro-core` / `vuretro-library` (có lọc theo file); không fmt, không clippy |
| `crates/*/Cargo.toml` | `cargo test -p vuretro-core --test architecture`, `cargo check` của crate và các crate phụ thuộc |
| `Cargo.lock`, `Cargo.toml` gốc, `vendor/**` | `cargo check --workspace`; clippy và test của các crate dùng dependency đổi |
| `rust-toolchain.toml` | Clippy ở thư mục gốc và trong src-tauri |
| `ui/src/**`, cấu hình Vite/Svelte, `package*.json` | `node --test` cho test của component bị đụng, cộng `npm run build` |
| Thay đổi người dùng nhìn thấy được | Thêm các kịch bản ui-shots của màn hình bị đụng |
| `scripts/*.mjs` / `*.sh`, `Makefile` | `node --test scripts/ui-shots.test.mjs` / `make smoke` hoặc `bash -n` |
| `.github/workflows/**` | Không chạy được tại máy; đọc diff, ghi "workflow not run" |

### 8.3.3 Quy tắc liên quan

| Quy tắc | Nội dung |
|---|---|
| CD-005 / PRO-25 | Chỉ chạy cargo và npm khi đường dẫn thay đổi đòi hỏi; Tester ghi mỗi check là run hoặc skipped kèm dòng tương ứng trong bảng |
| PRO-32 | Mọi vai trò chạy cargo dùng chung một thư mục target riêng (`.claude/cargo-target/root` và `.../tauri`), kèm cách sửa `CXXFLAGS` |
| PRO-34 | Handoff sạch: `git status --porcelain` phải rỗng; test phạm vi chạy trên một bản `git archive` sạch của head; ghi hash của head |
| PRO-35 (CD-031) | Check trên bản extract sạch dùng thư mục target riêng của nó, không dùng target chung |
| Ghi nhớ của người dùng | Thay đổi chỉ ở docs, spec, báo cáo thì không cần test, không cần Tester (theo chỉ thị của người dùng). Điều này khớp với dòng "docs" của bảng nhưng khác với quy tắc "Never skipped, even at level 0: a different agent (the Tester) confirms" (xem mục Điểm lệch) |

Nguồn: docs/06-governance/process.md ("Which checks to run", "Clean handoff"), docs/06-governance/decisions/CD-005.md, docs/06-governance/decisions/CD-006.md, docs/06-governance/decisions/CD-031.md, AGENT.md

## 8.4 Sổ quyết định của stakeholder (CD-001 đến CD-037)

| ID | Ngày | Câu hỏi | Quyết định | Trạng thái |
|---|---|---|---|---|
| CD-001 | 2026-12-08 | Màn Home kiểu console: đặt ở đâu, cách nhập, nội dung v1, artwork (UI-09) | Theo khuyến nghị cả 5 câu: Home là chế độ mới bên cạnh Library; bàn phím, gamepad, chuột; shelf, hero, Play, khối thông tin và bảng tiến độ từ dữ liệu cục bộ; không avatar, không tin online; blur được cache | decided |
| CD-002 | 2026-12-08/09 | Duyệt thiết kế UI-09 (D12-D16, màn cuối, ADR-001, ADR-002) | D12-D15 = A; màn cuối được xác nhận; D16 = B (màu Windows cho cả Library); ADR-001 = B, ADR-002 = C; Settings không có nút Back; chọn câu chữ banner theo phương án A | decided (mục 4 đóng ngày 2026-12-09) |
| CD-003 | 2026-12-09 | Các quy tắc commit, kiểm tra, đo lường của handbook | Q1 B (level 1/2 đi qua nhánh), Q2 A (không fast lane), Q3 B (không cột token), Q4 B (sổ rủi ro, không báo cáo tuần) | decided |
| CD-004 | 2026-12-09 | Vai trò, cấu trúc kế hoạch, ranh giới pháp lý | Q1 B (bản nháp MoSCoW và điểm cắt, không ước lượng), Q2 A (Engineer viết test trước), Q3 B (clean-room), Q4 A (không có Reviewer) | decided |
| CD-005 | 2026-12-09 | Chỉ chạy cargo/npm khi đường dẫn thay đổi đòi hỏi | Duyệt bảng quyết định, thu hẹp với crate lá, danh sách run/skipped; ghi khoảng trống CI thành TST-09 | decided |
| CD-006 | 2026-12-09 | Kiểm tra theo phạm vi; bộ đầy đủ chỉ khi "test all" | Áp dụng PRO-26 (xem mục 8.3) | decided |
| CD-007 | 2026-12-09 | Chi tiết của "Home là màn hình mở đầu" | Q1-Q4 = A: luôn mở vào Home (có trạng thái Welcome), Esc/B về Library, không có cài đặt màn hình khởi động | decided |
| CD-008 | 2026-12-09 | Cảm giác kéo shelf trên Home | Q1-Q3 = A: bám theo con trỏ, snap về tile gần nhất; không quán tính; chỉ áp dụng cho shelf Home | decided |
| CD-009 | 2026-12-09 | Bản cập nhật có hiện khi app mở vào Home không | B: một toast nhẹ khi kiểm tra lúc khởi động tìm thấy bản cập nhật | decided |
| CD-010 | 2026-12-09 | Người dùng thấy gì khi kéo shelf | A1 A chỉ đổi con trỏ; A2 A nắm được ở mọi chỗ trên shelf; A3 A kéo đàn hồi tối đa 122u | decided |
| CD-011 | 2026-12-09 | Toast cập nhật: hiện trên màn nào, có nút "Open About" không | Q14a A (hiện trên màn đang mở); Q14b A (không có nút) | decided |
| CD-012 | 2026-12-10 | Tải torrent (TOR-39): mặc định và câu chữ | Q1 B tắt seed mặc định; Q2 B giải nén zip/7z, rar và ảnh đĩa giữ nguyên; Q3 C thư mục dữ liệu là mặc định; Q4 A thông báo lần đầu cộng cảnh báo trước bộ cài, luật sư xem trước khi phát hành công khai; Q5 B ẩn cho đến khi bật trong Settings | decided |
| CD-013 | 2026-12-10 | Mười hai câu hỏi nghiệp vụ của spec torrent (Q-01..Q-12) | Chưa trả lời | open |
| CD-014 | 2026-12-10 | WIN-41: game PC nào có cửa sổ căn giữa với title bar | Q1 A: chỉ GGST ("lần này chỉ áp dụng game GGST thôi, giống NFS"); Q2 chưa trả lời, tạm dùng A làm mặc định | partly answered |
| CD-015 | 2026-12-14 | Tên file chỉ dẫn gốc và thư mục kế hoạch | Q1 B (giữ AGENT.md, thêm AGENTS.md trỏ tới); Q2 A (giữ `docs/04-wbs/`) | answered |
| CD-016 | 2026-12-11 | Home shelf: "ghim" game được chọn, kích thước | Q1 D (khung chọn cố định), Q2 D (`clamp(0.70, fit, 2)`), Q3 A (sửa quy tắc cỡ chữ đọc) | answered |
| CD-017 | 2026-12-11 | Lọc theo hệ máy trên Home | Q1 B nút menu "System: All"; Q2 A một hệ; Q3 C chỉ trong phiên; Q4 A lọc mọi thứ; Q5 A chỉ hệ có game | answered |
| CD-018 | 2026-12-14 | Tile game PC hiện gì thay cho icon màn hình xanh | D: icon của exe, nếu không có thì ảnh tile tự sinh; chọn UI-PCART | decided |
| CD-019 | 2026-12-14 | UI-PCART: dependency `png`, chỉnh icon Dock, ảnh chỉ cho PC, nút làm mới | Q1-Q4 = A; spec BA được duyệt | decided |
| CD-020 | 2026-12-15 | Bộ tài liệu chuẩn: gói, tiêu chuẩn, ngôn ngữ, sơ đồ | Q1 B; Q2 ISO 29148/42010+C4/29119-3 dạng rút gọn; Q3 tiếng Anh; Q4 Mermaid (sau đó bị CD-023 thay); Q5 cập nhật tài liệu trong DoD | decided |
| CD-021 | 2026-12-15 | Năm câu hỏi phạm vi của Charter | Chấp nhận cả 5 khuyến nghị của PM (xem Chương 1) | decided |
| CD-022 | 2026-12-15 | Mã nguồn vuretro dùng giấy phép nào | A: MIT ở mọi nơi | decided |
| CD-023 | 2026-12-15 | Sửa CD-020 Q4 | Sơ đồ SVG có style và có mã nguồn thay cho Mermaid (người dùng tự ra quyết định) | decided |
| CD-024 | 2026-12-15 | Cung cấp cabextract; các câu hỏi BA của BASE-RETRY | A1 app tự tải binary đã ghim; câu hỏi B Q-01..Q-05 theo khuyến nghị; ADR-005 Accepted; Q-07 A: tự build binary universal và công bố kèm mã nguồn (ADR-006 Accepted riêng phần nguồn) | decided |
| CD-025 | 2026-12-21 | PC-QUICKEXIT-1: duyệt spec, level, thời điểm và câu chữ thông báo OnlineFix | Spec được duyệt; level 2; Q-01 A, Q-02 A | decided |
| CD-026 | 2026-12-21 | PC-QUICKEXIT-1: ngưỡng, debug log, ADR-007, screen spec | D-1 A (T = 15 s); D-2 A; ADR-007 A được chấp nhận; screen spec được duyệt; D-5 A | decided |
| CD-027 | 2026-12-21 | Steam có nằm trong phạm vi không | Có: client Steam bản Windows dưới Wine là tính năng (STEAM-1, Selected); các store khác nằm ngoài phạm vi | decided |
| CD-028 | 2026-12-21 | STEAM-1: spec, ADR-008..010, screen spec | Spec được duyệt (Q-01..Q-08 = A: một Steam chung cho mỗi user Mac, chỉ macOS, gate G-1 trước); ba ADR được chấp nhận | decided |
| CD-029 | 2026-12-21 (trả lời 2026-12-22) | Engineer có được làm slice 1 trước G-1 không | B: build ngay, chỉ merge sau G-1 mục 1-2 | decided |
| CD-030 | 2026-12-22 | Tăng tốc STEAM-1 | Chọn cả ba: G-1 sớm, build slice 2-3 song song, viết test plan trước | decided |
| CD-031 | 2026-12-22 | PRO-35P: target cargo riêng cho bản extract sạch | A | decided |
| CD-032 | 2026-12-22 | Slice 1: giữ câu chữ đã duyệt, không phát hành trước slice 2 | A | decided |
| CD-033 | 2026-12-22 | Slice 2 merge cùng hoặc ngay sau slice 3 | A | decided |
| CD-034 | 2026-12-22 | Cách nhận biết tiến trình Steam (ADR-011); slice 1 merge trước với lỗ hổng đã biết | (a) ADR-011 theo T1; (b) slice 1 merge trước, lỗ hổng ghi thành STEAM-STATE-1 | decided |
| CD-035 | 2026-12-23 | Steam trên macOS: focus bàn phím, hai icon Dock, menu tray không đóng | A: K1 (STEAM-KEYFOCUS-1) cộng spike `winemac.so` đã vá (D1 + T3) | decided |
| CD-036 | 2026-12-23 | PLAY-LOCK-01: nút Play của game đang mở và tám câu hỏi về khóa | P-05 C (nút "Stop game" ở Home, có xác nhận); P-01..P-04, P-06..P-08 = A; P-09 theo khuyến nghị; level nâng lên 2; phụ lục: spec duyệt, Q-07 = A | decided |
| CD-037 | 2026-12-23 | STEAM-TRAY-1: icon menu-bar của Steam, Steam sau khi game kết thúc, bảng Metal | Q1 A ẩn icon; Q2 A Steam chạy nền đến khi tắt vuretro; Q3 A (theo khuyến nghị, không gọi tên rõ) | decided |

Hầu hết các câu trả lời là "theo khuyến nghị" của vai trò đề xuất. Nhiều câu trả lời đến tay PM qua session chính chứ không phải trực tiếp từ người dùng. Các file CD có ghi lại điều này.

Nguồn: docs/06-governance/decisions/CD-001.md … docs/06-governance/decisions/CD-037.md

## 8.5 Quyết định đang chờ stakeholder

Stakeholder đã nói sẽ quyết các điểm này vào ngày 2026-12-21. Đến 2026-12-23, P-01 đến P-09 đã được trả lời qua CD-036. Các điểm dưới đây vẫn chưa có câu trả lời trong tài liệu.

### 8.5.1 Cần một lựa chọn

| ID | Câu hỏi (tóm tắt) | Khuyến nghị (của ai) | Đang chặn |
|---|---|---|---|
| P-10 | Thêm `cargo fmt --manifest-path src-tauri/Cargo.toml --check` vào bảng check (PROC-FMT-TAURI) | A, có (ý kiến PM, bằng chứng: một lỗi định dạng đã lọt) | Không chặn gì |
| P-11 | Test chập chờn DEF-WIZA3B-04 (SIGILL), bước 3b FAIL ba lần | Không có; ý kiến PM: A đo lại trên máy rảnh | WIZ-ARCHIVE-5B3B |
| P-12 | Ưu tiên của BASE-PROGRESS, GAME-LOG, BASE-ALLGAMES, BASE-PREINST, BASE-WINETRICKS-FETCH | Không có (ưu tiên do stakeholder quyết) | Từng item |
| P-13 | Mặc định kiểm tra cập nhật lúc khởi động mâu thuẫn với SECURITY.md (SEC-AUDIT-1.4) | Chưa có | SEC-AUDIT-1.4 |
| P-14 | Cho phép PM chạy `cargo metadata` có mạng để xác định 78 crate chưa rõ giấy phép (SEC-AUDIT-1.9) | Có (ý kiến PM) | LIC-NOTICES |
| P-15 | Duyệt GLOSSARY, câu chữ pháp lý của SECURITY-PRIVACY và THIRD-PARTY-NOTICES | Không có | DOC-16.1, DOC-16.9 |
| P-16 | Bảy câu hỏi RELEASE (số phiên bản, khóa ký, chứng chỉ, tag, gate release, chạy workflow) | Không có (PM không quyết phát hành) | Mọi bản phát hành; DOC-16.11 |
| P-17 | Cập nhật PLAN.md cho khớp với code (DOC-16-PLANSTALE) | A (ý kiến PM) | Không chặn gì |
| P-18 | Sửa đổi D6 của DIAGRAM-STYLE (DEF-DOC16R3-04) | Không có; ý kiến: A | DEF-DOC16R3-04 |
| P-19 | Xóa worktree `ui-28` | A (ý kiến PM) | Không chặn gì |
| P-20 | Mười một câu hỏi của TEST-PLAN (TP-1..TP-11) | Chỉ có cho TP-6, TP-7 | TEST-PLAN ra khỏi trạng thái draft |
| P-21 | Có Select LIC-UNRAR để TA đọc giấy phép UnRAR không | Select ngay (ý kiến PM) | LIC-UNRAR-NOTE, TOR-40, LIC-NOTICES |
| P-22 | Màn Disk space hiển thị thư mục tạm khi giải nén thế nào (WIZ-ARCHIVE-STORAGE) | B (TA) | WIZ-ARCHIVE bước 3 |
| P-23 | Select DEF-SCRINV-01 và DEF-DOC167-13 | Select cả hai (ý kiến PM) | Không chặn gì |
| P-24 | CD-013 (12 câu hỏi torrent) và ADR-003 (Proposed) | Theo file CD-013 | TOR-39 slice S2, S3, S4, S5b, S6 |
| P-25 | CD-014 Q2: kiểu cửa sổ mặc định của game PC | Không có; A chỉ là giá trị tạm | Phần code cuối của WIN-41 |

Ngoài ra, ADR-012 (`winemac.so` đã vá) vẫn Proposed và chờ stakeholder duyệt kết quả chạy thử (CD-037). Trong backlog còn hai item có loại "needs a decision" chưa có CD: INST-DIAG-6 (giá trị trần 6 giờ cho bộ cài) và INST-ENG-2 (khi cài lỗi, mặc định đề xuất gì).

### 8.5.2 Cần stakeholder thử trên máy thật

| ID | Cần thử | Đang chặn |
|---|---|---|
| T-01 | BlazBlue Centralfiction: cửa sổ có lên và chơi được không | BASE-RETRY, BASE-CABEXTRACT chuyển sang Done |
| T-02 | Kiểm tra Gatekeeper/quarantine với cabextract tải từ ngoài app; cả hai CPU slice | Phần tiếp theo của ADR-006 |
| T-03 | Máy Mac Intel (slice x86_64) | Tuyên bố "cả hai CPU slice" |
| T-04 | Nghiệm thu trên màn hình thật: UI-39, UI-40, UI-LAUNCHCARD-TEXT, UI-PCART; trước đó còn DES-17, UI-03, GFX-09, POS-10 | Chuyển các item này sang "accepted" |
| (backlog) | STEAM-KEYFOCUS-1 AC-01..03 trên bản build từ `main` | STEAM-KEYFOCUS-1 Done |

Nguồn: docs/06-governance/PENDING-DECISIONS.md, docs/06-governance/decisions/CD-013.md, docs/06-governance/decisions/CD-014.md, docs/06-governance/decisions/CD-037.md, docs/04-wbs/backlog.md

## 8.6 Sổ rủi ro

### 8.6.1 Sổ rủi ro chính thức (risks.md)

| ID | Rủi ro | Khả năng / tác động | Giảm thiểu | Chủ | Trạng thái |
|---|---|---|---|---|---|
| R-01 | GitHub CI tắt, nên lỗi riêng của một nền tảng (Ubuntu, Windows) không được phát hiện trước khi phát hành | medium / medium | Chỉ kiểm tra cục bộ trên macOS; bật CI trước khi phát hành (người dùng quyết) | PM | open; người dùng xác nhận 2026-12-09 |
| R-02 | Hành vi game Windows dưới Wine mới được kiểm trên một máy | medium / medium | Nói rõ trong mọi báo cáo; xin máy thứ hai trước khi phát hành | domain expert | open; người dùng xác nhận 2026-12-09 |

Theo quy định, sổ rủi ro được PM soát xét ở mỗi milestone (CD-003 Q4 B). risks.md vẫn ở `status: draft`, ngày 2026-12-09, và chưa có lần soát xét nào được ghi lại.

### 8.6.2 Rủi ro ghi trong PLAN (không có ID, không ghi chủ, không ghi khả năng)

| Rủi ro | Tác động | Giảm thiểu |
|---|---|---|
| Giấy phép core (FBNeo, snes9x, Genesis Plus GX là phi thương mại) | App phải miễn phí; không đóng gói các core này vào bản trả phí | Tải core lúc cài; giữ bảng giấy phép theo từng core |
| Chứng chỉ ký mã tốn tiền và thời gian | Bộ cài M1 bị chặn | Bắt đầu với bản chưa ký, có hướng dẫn Gatekeeper/SmartScreen |
| Không được phát hành kèm BIOS | Người dùng gặp lỗi "BIOS missing" | Giữ luồng kiểm tra và nhập BIOS, ghi rõ tên file và MD5 |
| Dịch vụ cover art có điều khoản và API key | Metadata M4 bị chặn | Ưu tiên ảnh người dùng tự đưa; mỗi dịch vụ một adapter |
| Render phần cứng phải dùng chung context GL/Vulkan với renderer | Phải làm lại ở M5 | Thiết kế renderer `wgpu` ở M2 có tính tới đường frame phần cứng |
| Game thật chạy khác ROM tổng hợp | Lỗi phát hiện muộn | Kiểm tra game thật trên 3 OS ngay đầu M1 |

Một số rủi ro chỉ xuất hiện trong decision request và backlog, chưa được đưa vào risks.md. Ví dụ: giấy phép UnRAR (LIC-UNRAR, CD-022 mục 5), giấy phép GPL của cabextract (CD-024), giấy phép LGPL của `winemac.so` đã vá (CD-035), xung đột file chung giữa các slice STEAM-1 (CD-030), lời hứa "tắt seed" phụ thuộc vào engine torrent (CD-013 mục 3a), và việc nới lỏng cam kết "`main` luôn xanh" (CD-006 mục 4c).

Nguồn: docs/06-governance/risks.md, docs/00-overview/PLAN.md ("Ordering and risks"), docs/06-governance/decisions/CD-006.md, docs/06-governance/decisions/CD-013.md, docs/06-governance/decisions/CD-022.md, docs/06-governance/decisions/CD-024.md, docs/06-governance/decisions/CD-030.md, docs/06-governance/decisions/CD-035.md

## Điểm lệch và khoảng trống

| # | Điểm lệch | Tài liệu liên quan |
|---|---|---|
| L8-01 | Dòng PRO-33 trong "Revisions" của process.md vẫn ghi "Mermaid for structure", nhưng CD-023 đã thay CD-020 Q4 bằng sơ đồ SVG có style | docs/06-governance/process.md, docs/06-governance/decisions/CD-023.md |
| L8-02 | Bảng khoảng trống trong process.md ghi Test plan là "not adopted" và Traceability matrix là "partial, not adopted". Thực tế DOC-16.12 (TEST-PLAN) đã Done và DOC-16.13 (RTM) đang Selected theo CD-020 | docs/06-governance/process.md, docs/04-wbs/backlog.md, docs/06-governance/decisions/CD-020.md |
| L8-03 | Bảng khoảng trống vẫn ghi Risk register và Status report/retro là "new", nhưng chưa có retro nào và chưa có lần soát xét rủi ro nào được ghi. risks.md vẫn `status: draft` | docs/06-governance/process.md, docs/06-governance/risks.md |
| L8-04 | Có hai danh sách rủi ro tách rời: risks.md (R-01, R-02) và bảng rủi ro trong PLAN (6 rủi ro, không ID, không chủ). CHARTER mục 8 chỉ nhắc R-01 và R-02. Một số rủi ro trong CD (giấy phép UnRAR, cabextract GPL, `winemac.so` LGPL) chưa có trong sổ | docs/06-governance/risks.md, docs/00-overview/PLAN.md, docs/00-overview/CHARTER.md |
| L8-05 | PENDING-DECISIONS ghi "Answered, not repeated here: CD-001..CD-012, CD-015..CD-024", và front matter `sources` chỉ tới CD-024. CD-025 đến CD-037 không được nhắc đến. Ngày soát xét 2026-12-21 đã qua nhưng P-10..P-25 vẫn chưa có câu trả lời | docs/06-governance/PENDING-DECISIONS.md |
| L8-06 | Lời trích của người dùng trong CD-032 và CD-033 là "chọn A cho PRO-35P", câu này gọi tên PRO-35P chứ không gọi tên CD-032/CD-033. Bản thân hai file có ghi rằng session chính hiểu đây là A cho cả ba câu. Dấu vết truy ngược vì vậy yếu | docs/06-governance/decisions/CD-032.md, docs/06-governance/decisions/CD-033.md |
| L8-07 | CD-002 và CD-021 ghi rằng lời gốc của người dùng không có trong repository (được ghi lại từ lời chuyển của session chính) | docs/06-governance/decisions/CD-002.md, docs/06-governance/decisions/CD-021.md |
| L8-08 | CD-013 hỏi 12 câu, vượt giới hạn 5 câu của PRO-22 (file có tự ghi điều này), và vẫn mở từ 2026-12-10. Phần Decision của CD-013 còn để trống | docs/06-governance/decisions/CD-013.md, docs/06-governance/process.md |
| L8-09 | CD-014 có trạng thái "partly answered" nhưng không có mục "Decision" theo template. Q2 đang dùng giá trị tạm A | docs/06-governance/decisions/CD-014.md |
| L8-10 | Front matter của CD-029 ghi ngày 2026-12-21, nhưng quyết định ghi ngày 2026-12-22 | docs/06-governance/decisions/CD-029.md |
| L8-11 | Ghi nhớ của người dùng: "docs, spec, báo cáo thì không test, không Tester". process.md lại ghi: "Never skipped, even at level 0: … a different agent (the Tester) confirms". Một số thay đổi chỉ ở docs đã được merge mà không chạy Tester (PRO-32, PRO-35 ghi "docs-only, no Tester run") | docs/06-governance/process.md |
| L8-12 | PRO-35P: CD-031 đã quyết, nhưng `templates/delegation-prompts.md` và phần extract sạch trong role file của Engineer và Tester chưa được cập nhật (backlog ghi tiêu chí (2) còn mở) | docs/06-governance/decisions/CD-031.md, docs/04-wbs/backlog.md |
| L8-13 | LIC-PROJECT: PM đổi giấy phép trong `src-tauri/Cargo.toml` (CD-022), backlog ghi "Done-pending-Tester" từ 2026-12-15, Tester chưa review. Chưa kiểm tra thay đổi này đã lên `main` hay chưa | docs/04-wbs/backlog.md, docs/06-governance/decisions/CD-022.md |
| L8-14 | AGENT.md ghi phương pháp là "v1.0, adopted 2026-12-09", nhưng process.md đã áp dụng v1.1.0 từ 2026-12-11 (PRO-28) | AGENT.md, docs/06-governance/process.md |
| L8-15 | Hai item cần quyết định (INST-DIAG-6, INST-ENG-2) và SEC-AUDIT-1.4 (P-13) chưa có file CD, dù process.md yêu cầu "decision request … with a deadline; the blocked item says which CD" | docs/04-wbs/backlog.md, docs/06-governance/process.md |

Nguồn: docs/06-governance/process.md, docs/06-governance/PENDING-DECISIONS.md, docs/06-governance/risks.md, docs/06-governance/decisions/, docs/04-wbs/backlog.md, docs/00-overview/PLAN.md, docs/00-overview/CHARTER.md, AGENT.md
