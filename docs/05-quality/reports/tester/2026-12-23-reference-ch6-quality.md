---
id: REF-CH6-QUALITY
status: draft
date: 2026-12-23
author-role: tester
sources: docs/05-quality/TEST-PLAN.md, docs/05-quality/templates/test-report.md, docs/05-quality/templates/defect-report.md, docs/05-quality/reports/tester/*.md (217 files; front matter, titles and verdict lines read by grep, a few traceability sections read in full), docs/01-business-analysis/SRS.md, docs/01-business-analysis/spec/*.md (REQ ids by grep), docs/06-governance/process.md ("Which checks to run", "Clean handoff"), docs/04-wbs/backlog.md (state column), AGENT.md
links: docs/05-quality/TEST-PLAN.md, docs/01-business-analysis/SRS.md, docs/06-governance/process.md, docs/04-wbs/backlog.md
---
# Chương 6 — Chất lượng và kiểm thử

Role: tester

Chương này là bản đối chiếu về chất lượng của vuretro tại ngày 2026-12-23 (HEAD `main` 68672eb). Nó tổng hợp, không đặt quy tắc mới: quy tắc nằm ở `process.md` và `TEST-PLAN.md`. Mọi kết luận PASS/FAIL dưới đây được chép từ báo cáo của Tester; nơi không đọc ra được kết luận thì ghi "không rõ". Không có lệnh `cargo` hay `npm` nào được chạy để viết chương này (thay đổi chỉ là tài liệu, CD-006).

## 6.1 Phương pháp lập chương

| Nội dung | Cách lấy |
|---|---|
| Chiến lược, mức kiểm thử, môi trường | đọc toàn văn `TEST-PLAN.md` (bản 2026-12-15) |
| Quy tắc kiểm thử theo phạm vi | đọc mục "Which checks to run" và "Clean handoff (PRO-34)" của `process.md` |
| Kết luận từng báo cáo | `grep` dòng `Verdict`/`Conclusion`/`Result` của 107 báo cáo kiểm thử; đọc thêm mục "Not run"/"Traceability" của các báo cáo mới nhất |
| Lỗi | `grep` dòng `Severity` và `Status` của 110 file DEF (một file `.png` đính kèm không tính) và đối chiếu với các dòng "closed/fixed" trong báo cáo vòng sau và với backlog |
| Ma trận truy vết | trích mọi `REQ-<X>-NN` trong 14 spec; tìm từng id trong báo cáo Tester và trong mã/test (`crates`, `src-tauri/src`, `ui/src`, `scripts`); bổ sung bằng các bảng truy vết dùng ký hiệu rút gọn (ví dụ `REQ-01`, `RM-05..07`, `REQ-UI40-01..29`) |
| Trạng thái hạng mục | cột State của `docs/04-wbs/backlog.md` |

Giới hạn: không phải báo cáo nào cũng được đọc toàn văn; một yêu cầu có thể được kiểm thử gián tiếp qua tiêu chí màn hình (VW-, VST-, VQ-) mà không nêu id REQ, nên phần "không có bằng chứng" là cận dưới của độ phủ thật, không phải bằng chứng là yêu cầu không được kiểm thử.

Nguồn: docs/05-quality/TEST-PLAN.md, docs/06-governance/process.md, docs/05-quality/reports/tester/, docs/01-business-analysis/spec/, docs/04-wbs/backlog.md

## 6.2 Chiến lược và các mức kiểm thử

### 6.2.1 Mục tiêu và phạm vi
- Mục tiêu: không thay đổi hành vi nào được merge khi thiếu spec, test và PASS của Tester (NFR-QA-01); `main` luôn xanh; mọi báo cáo nói thật điều chưa kiểm chứng.
- Trong phạm vi: workspace Rust (`crates/*`), Tauri shell (`src-tauri/`), Svelte UI (`ui/`), file dữ liệu (`crates/*/data/*.json`), script (`scripts/`, `Makefile`, `cores/*.sh`), và tài liệu khi quy tắc hay liên kết thay đổi.
- Ngoài phạm vi: mã bên thứ ba (libretro cores, Wine, DXVK/DXMT/D3DMetal, `minifb` vendored), nội dung ROM/BIOS (không bao giờ có trong repo), torrent (chưa xây).

### 6.2.2 Các mức kiểm thử

| Mức | Kiểm tra gì | Lệnh | Tự động? | Ai chạy |
|---|---|---|---|---|
| L1 Unit | hàm, module, port giả lập (`core`, `play`) | `cargo test -p <crate>` | Có | Engineer, Tester, PM sau merge |
| L2 Integration | `crates/core/tests/architecture.rs` (canh phân lớp crate), `service.rs`; runner với fake core (video, save state, SRAM, core options) | `cargo test -p vuretro-core --test architecture`; `make smoke` | Có | như trên |
| L3 UI component | logic thuần của UI, các render test (`Shelf`, `SystemFilter`, `Tile`, `ArtPlate`, `PcWizard`, sau này `QuickExitCard`), test của script | `npm test` (danh sách `node --test` cố định trong `package.json`) | Có | như trên |
| L4 Headless UI shots | UI thật đã build với mock backend trong Chrome headless 1280x800; dùng cho Design gate | `npm run build`, rồi `node scripts/ui-shots.mjs --item <ITEM>` | Công cụ tự động; phán đoán so với mockup là thủ công | Engineer chụp, Tester so |
| L5 Cửa sổ thật | runner có cửa sổ, đường phần cứng | `--window-selftest`, `--hw-selftest` | Không | Tester hoặc Engineer, bằng tay |
| L6 Game thật | game console hoặc game Windows qua Wine | bằng tay | Không; một máy (R-02) | Tester, Domain expert, stakeholder |

Kiểm tra tĩnh (không phải một mức): `cargo fmt --all --check` (cả pre-commit hook), `cargo clippy --all-targets -- -D warnings`, `npm run build`, `cargo audit` (tắt cùng CI). Kiểm tra đột biến (mutation): Tester thêm ca độc lập và đột biến (CD-004 Q2 A); nhiều báo cáo ghi "mutant killed", nhưng chưa có công cụ hay lịch (TEST-PLAN TP-7).

### 6.2.3 Số lượng test
| Thời điểm | Rust | Node (UI + scripts) | Nguồn |
|---|---|---|---|
| 2026-12-15, đếm bằng grep | 888 (883 workspace, 5 `src-tauri`) | 618 (498 UI, 120 scripts) | TEST-PLAN mục 12 |
| 2026-12-23, kết quả chạy sau merge STEAM-1 slice 3 | không có tổng | `npm test` 739/739 | backlog, dòng STEAM-1 |
Không có công cụ đo độ phủ dòng (không `llvm-cov`, `tarpaulin`, `c8`); độ phủ dòng không biết.

### 6.2.4 Tiêu chí vào và ra
| Loại | Tiêu chí |
|---|---|
| Vào (PRO-34) | handoff đủ (head hash, check theo phạm vi và kết quả); `git status` worktree sạch; Tester kiểm trên bản `git archive` sạch của head đã nêu; màn hình có screen spec, mockup và ảnh chụp thật trong `docs/03-design/<ITEM>/real/`; thay đổi hành vi có spec, thiết kế TA (mức 2) và test viết trước |
| PASS | mọi ca xanh, 0 blocker, 0 major, không ca nào bỏ dở, mọi check ghi `run: result` hoặc `skipped: reason` |
| FAIL | trả về Engineer, vòng sau là r2; FAIL lần hai đẩy hạng mục lên mức 2 qua PM |
| Không bao giờ | sửa mã nguồn hay giá trị mong đợi của test để làm xanh |

### 6.2.5 Mức độ nghiêm trọng
Các từ blocker/major/minor/trivial có trong `process.md` và mẫu DEF, nhưng định nghĩa chỉ là đề xuất trong TEST-PLAN (TP-1, chưa được chấp nhận):
| Mức | Định nghĩa làm việc |
|---|---|
| blocker | không dùng được tính năng hay app, mất dữ liệu, vi phạm quy tắc bảo mật; không có cách vòng |
| major | một tiêu chí chấp nhận hỏng hoặc luồng quan trọng hỏng; có cách vòng |
| minor | lệch nhỏ so với spec, ít ảnh hưởng người dùng |
| trivial | chữ, thẩm mỹ, không ảnh hưởng sử dụng |

Nguồn: docs/05-quality/TEST-PLAN.md (mục 1, 4, 6, 12, 15), docs/06-governance/process.md (bảng các bước, "Rules that go with it", "Clean handoff"), docs/04-wbs/backlog.md (STEAM-1)

## 6.3 Quy tắc kiểm thử theo phạm vi (CD-006) và bảng quyết định

### 6.3.1 Quy tắc
- Mặc định là kiểm thử theo phạm vi: chỉ chạy check và test bao phủ các file thay đổi (`git diff --name-only`) và tính năng đang làm. Bộ đầy đủ (`cargo test --workspace`, test `src-tauri`, toàn bộ `npm test`, mọi kịch bản ui-shots) chỉ chạy khi người dùng nói "test all".
- "Crate checks" cho crate `X`: `cargo fmt --all --check`, `cargo clippy -p X --all-targets -- -D warnings`, `cargo test -p X` (hoặc bộ lọc bao phủ thay đổi). "Dependents" là crate phụ thuộc trực tiếp theo path trong Cargo.toml. "Tauri checks": cùng lệnh với `--manifest-path src-tauri/Cargo.toml`.
- Lấy hợp các dòng khớp với `git diff --name-only`. Khi không chắc: mở rộng tới phạm vi bao gần nhất và nói điều chưa chạy. Một skip không có lý do là khoảng trống và báo cáo bị trả lại.
- PM, khi merge và push, so check được nêu trong PASS với các dòng ứng với file thực sự được push và chỉ chạy phần thiếu.

### 6.3.2 Bảng quyết định (tóm tắt, bản gốc duy nhất ở process.md)
| Đường dẫn thay đổi | Check theo phạm vi |
|---|---|
| `docs/**`, spec, `*.md`, `AGENT.md`, `CLAUDE.md`, `.claude/agents/**`, `.agent/**`, `LICENSE` | không có (đọc lại diff) |
| `crates/**/*.rs` | crate checks của mỗi crate đổi; clippy và test liên quan của dependents trực tiếp; với core, library, controls, settings, play, procon thêm `cargo check` trong src-tauri và test src-tauri chạm API đổi; `runner`, `test-core` là lá |
| `src-tauri/src/**`, `build.rs`, `capabilities/**`, `tauri*.conf.json` | Tauri checks của module đổi |
| `crates/core/data/*.json` | `cargo test -p vuretro-core` (test registry); không fmt, clippy |
| `crates/library/data/*.json` | `cargo test -p vuretro-library` lọc theo file (`pc_recipes`, `game_fixes`) |
| `src-tauri/icons/128x128@2x.png` | `cargo check -p vuretro-runner -p vuretro-library`, `cargo check` src-tauri, test giải mã icon nếu có |
| `crates/*/Cargo.toml` | `cargo test -p vuretro-core --test architecture`, `cargo check` crate và dependents (và src-tauri nếu là path dependency) |
| `Cargo.lock`, `Cargo.toml` gốc, `vendor/**` | `cargo check --workspace`, clippy và test của crate dùng dependency đổi |
| `src-tauri/Cargo.toml`, `src-tauri/Cargo.lock` | `cargo check` và clippy src-tauri; test của mã dùng dependency đổi |
| `rust-toolchain.toml` | `cargo clippy --all-targets -- -D warnings` ở gốc và src-tauri |
| `ui/src/**`, `ui/index.html`, `vite.config.js`, `svelte.config.js`, `package*.json` | `node --test` trên file test của component chạm tới, và `npm run build`; không cargo |
| thay đổi người dùng nhìn thấy | dòng UI cộng kịch bản ui-shots của màn hình đó (Design gate) |
| `scripts/*.mjs` | `node --test scripts/ui-shots.test.mjs` |
| `scripts/*.sh`, `Makefile`, `cores/*.sh` | `make smoke` khi smoke hay Makefile đổi; nếu không, `bash -n` và chạy offline an toàn |
| `.github/workflows/**` | không chạy được cục bộ: đọc diff, kiểm YAML, ghi "workflow not run" |
| `.githooks/**` | chạy hook trên một thay đổi `.rs` và một thay đổi không `.rs` đã stage |
| đường dẫn ngoài bảng, đổi tên, file sinh ra, hay không chắc | mở rộng tới phạm vi bao gần nhất và nêu điều chưa chạy |

### 6.3.3 Bàn giao sạch (PRO-34)
Engineer chạy `git status --porcelain` (phải rỗng) và chạy test theo phạm vi trên bản `git archive` của head bàn giao, nêu hash và kết quả. Tester bắt đầu bằng kiểm tra worktree sạch và kiểm trên bản trích sạch. Lý do: WIZ-ARCHIVE 3b r1 (DEF-WIZA3B-01) và r2 (DEF-WIZA3B-03) đã được kiểm khi bản sửa chỉ nằm trong worktree.

Nguồn: docs/06-governance/process.md ("Which checks to run", "Clean handoff (PRO-34)"), docs/05-quality/reports/tester/2026-12-14-DEF-WIZA3B-01-d6-fix-not-committed.md, docs/05-quality/reports/tester/2026-12-15-DEF-WIZA3B-03-lock-retry-fix-not-committed.md

## 6.4 Môi trường kiểm thử

| Môi trường | Trạng thái tại 2026-12-23 |
|---|---|
| macOS (máy của Tester và Engineer; Darwin 27.2; báo cáo PC-QUICKEXIT ghi "one Mac (M5 Pro)") | nơi duy nhất mọi check được chạy |
| Bản app x86_64 chạy dưới Rosetta | dùng cho các lần chạy Steam thật của STEAM-1 slice 3 (r9, r10); chưa có bản arm64 |
| Ubuntu 22.04, Windows (ma trận `.github/workflows/ci.yml`) | chỉ được CI bao phủ; CI bị stakeholder tắt từ 2026-12-07; hiện không được kiểm (R-01, NFR-PORT-01) |
| Gói phát hành (`release.yml`, tag `v*`) | không chạy cục bộ; không thuộc kế hoạch này |
| Wine trên macOS với renderer (wined3d, DXVK, DXMT, D3DMetal), engine Sikarugir 10.0, Wine Staging 11.21 | một máy (R-02); kết quả trên máy này không chứng minh cho GPU khác |
| Chrome headless cho ui-shots và các probe CDP | cục bộ, profile tạm, không đụng dữ liệu người dùng |
| Cửa sổ Tauri/WebKit thật, tay cầm thật, VoiceOver, màn Retina | hầu như không được Tester chạy; các ca này để lại cho stakeholder |
| Steam thật (Windows Steam trong prefix Wine) | đã chạy trong STEAM-1 slice 3 r10: ba lần Play khởi động được game, đo CPU trong game 0,87 % một lõi trong 5 phút |

Rủi ro môi trường đã biết: target cargo dùng chung giữa nhiều worktree có thể chạy mã cũ (giảm bằng PRO-34); test flaky `frontend::env_tests::other_threads_do_not_count_as_nested` (FLAKY-ENV-NESTED); `npm test` thỉnh thoảng treo trong `launchcard` (DEF-UITEST-01); kiểm tra hình ảnh phụ thuộc một Chrome headless.

Nguồn: docs/05-quality/TEST-PLAN.md (mục 7, 11), docs/05-quality/reports/tester/2026-12-21-test-pc-quickexit-1.md, docs/05-quality/reports/tester/2026-12-23-test-steam1-slice3-r10.md, docs/05-quality/reports/tester/2026-12-23-DEF-UITEST-01-npm-test-hangs-in-launchcard.md, docs/04-wbs/backlog.md

## 6.5 Sản phẩm kiểm thử và quy trình lỗi

### 6.5.1 Mẫu
| Mẫu | Nội dung bắt buộc |
|---|---|
| `templates/test-report.md` | front matter; `Role: tester`; commit, ngày, môi trường; 1 Verdict; 2 Figures (mỗi check `run: result` hoặc `skipped: reason`); 3 lỗi mới/đóng/mở; 4 ca ngoài bộ test, chạy thật; 5 Not run, and why; 6 Traceability; 7 rủi ro còn lại |
| `templates/defect-report.md` | front matter; `Role: tester`; severity và priority (PM, P1-P4); commit, môi trường, tần suất; vòng phát hiện, chủ, trạng thái (new, in progress, fixed, re-tested, closed); bước tái hiện; kết quả mong đợi theo yêu cầu nào; kết quả thực; test hỏng cần thêm |

### 6.5.2 Kho báo cáo của Tester
| Loại | Số file | Ghi chú |
|---|---|---|
| Báo cáo kiểm thử (gồm 1 test plan STEAM-1) | 107 | 2026-12-07 đến 2026-12-23 |
| Báo cáo lỗi (DEF) | 110 | cộng 1 ảnh PNG |
| Thiếu `id:` trong front matter | 45 file | ví dụ `2026-12-17-test-report-engine-line-r1.md`, `2026-12-15-test-ui-pcart-ui-r2.md` |
| Không có dòng `Role: tester` | 31 file | chủ yếu báo cáo sớm |

### 6.5.3 Luồng lỗi
Tester viết một file mỗi lỗi; PM đặt P1-P4 và trả về Engineer; Engineer sửa bằng commit mới (không viết lại lịch sử), thêm test hỏng trước; Tester kiểm lại ở vòng sau trên bản trích sạch; lỗi ngoài hạng mục vào backlog; kết quả flaky được ghi thành lỗi, không chạy lại tới khi xanh mà không nói.

Nguồn: docs/05-quality/templates/test-report.md, docs/05-quality/templates/defect-report.md, docs/05-quality/TEST-PLAN.md (mục 10), docs/05-quality/reports/tester/

## 6.6 Tình trạng kiểm thử theo hạng mục backlog

Cột "Kết luận" chép từ báo cáo mới nhất; "partial" = Tester ghi PASS nhưng giới hạn rõ phạm vi (headless, tĩnh, mức mã) và để lại ca chưa chạy. Ngày là ngày trong tên file báo cáo.

### 6.6.1 Lưu trữ, cài đặt, cửa sổ game Windows (2026-12-07)
| Hạng mục | Báo cáo mới nhất | Kết luận (lịch sử) | Chưa kiểm chứng |
|---|---|---|---|
| STO-01 | 2026-12-07 `test-report-STO-01-r2` | PASS (r1 FAIL, DEF-001 major) | trang chưa xem trong cửa sổ thật; DEF-004 sửa sau báo cáo, không kiểm lại |
| STO-18 | 2026-12-07 `test-STO-18-r1b` | PASS | ảnh so mockup trong Chrome headless; cửa sổ thật |
| DEF-012 | 2026-12-07 `test-DEF-012-r1` | PASS | Q1, Q2 (lưu, phần sót) chờ người dùng lúc đó |
| GFX-09, POS-10 | 2026-12-07 `test-report-GFX-09-POS-10-r1` | partial (PASS phần mã; cửa sổ thật không chạy) | mọi ca trong cửa sổ thật; quyền Accessibility |
| WIN-41, WIN-42 | không có file báo cáo | không rõ (backlog ghi "Tester PASS for the scoped code checks only", WIN-42 "no Tester report file, this line is the record") | căn giữa, thanh tiêu đề trên màn hình thật |
| DOC-01, SND-02, WIN-03, REN-04, DEP-05, INS-06 | — | chưa kiểm thử (New/Ready) | — |

### 6.6.2 Cài đặt, thiết kế, giao diện (2026-12-07 đến 2026-12-14)
| Hạng mục | Báo cáo mới nhất | Kết luận (lịch sử) | Chưa kiểm chứng |
|---|---|---|---|
| SET-13 | 2026-12-07 `test-report-SET-13-r1` | partial (PASS tĩnh) | mọi ca Look; REQ-SET-04 không bao phủ |
| DES-16 | 2026-12-07 `test-DES-16-r1` | PASS | các mục cần người xem |
| DES-17 | 2026-12-08 `test-DES-17-r7` | PASS (r1 FAIL DEF-013 major, r6 FAIL DEF-001 major) | cửa sổ Tauri/WebKit thật |
| UI-03, UI-05 | 2026-12-08 `test-UI-03-r2` | PASS (r1 FAIL, DEF-002 major) | cửa sổ Tauri thật |
| UI-06 | 2026-12-08 `test-UI-06` | PASS | cửa sổ Tauri/WebKit thật |
| UI-10 | 2026-12-08 `test-UI-10-r2` | PASS | cửa sổ thật; DEF-UI10-01 minor mở |
| UI-12, UI-13 | 2026-12-08 `test-UI-12-13` | PASS | — |
| UI-15 | 2026-12-08 `test-UI-15` | PASS (1 minor DEF-U15-01) | rủi ro R1-R5 của báo cáo |
| UI-09 W1+W2 | 2026-12-08 `test-UI-09-W1-W2-r2` | PASS (r1 PASS có 2 minor, 1 trivial) | DEF-W12-03, -04 trivial mở |
| UI-09 W3a | 2026-12-08 `test-UI-09-W3a` | PASS (3 minor) | kiểm trên worktree chưa commit (trước PRO-34) |
| UI-09 W3b | 2026-12-08 `test-UI-09-W3b` | PASS cho bước 4 | — |
| UI-09 W3c | 2026-12-09 `test-UI-09-W3c-r3` | PASS (r1, r2 FAIL; DEF-W3C-01..11 đóng) | cửa sổ thật |
| UI-09 W4 | 2026-12-08 `test-UI-09-W4` | partial (PASS cho "pure modules", 2 minor) | hero như người dùng thấy, canvas, hiệu chỉnh trên ảnh thật |
| UI-09 tài liệu | 2026-12-08 `test-UI-09-docs-r6b` | PASS (r6 FAIL 2 major) | — |
| UI-09 bước 6-7, W5 | — | chưa kiểm thử (chưa làm) | — |
| UI-31 | 2026-12-09 `test-UI-31` | PASS (1 minor DEF-UI31-01) | cửa sổ Tauri thật, Windows/Linux, tay cầm lúc khởi động, kiểm tra cập nhật thật |
| UI-32 | 2026-12-09 `test-UI-32-r3` | PASS (r1 PASS có minor, r2 FAIL minor) | — |
| UI-39 | 2026-12-11 `test-ui-39` | partial ("PASS for what was verified headless … NOT a full PASS of the VF list") | màn Retina thật |
| UI-39, UI-40 tài liệu | 2026-12-11 `test-docs-ui-39-ui-40` | PASS | — |
| UI-40 | 2026-12-14 `test-ui-40-all-count` | partial (PASS headless) | màn thật, tay cầm thật, `tauri dev`, Retina, VoiceOver, forced-colors, 1000 game, Windows/Linux; reset về "All" chỉ thử với mock |
| UI-LAUNCHCARD-TEXT | 2026-12-14 `test-ui-launchcard-text` | partial (PASS headless; tiêu chí hình ảnh không chạy) | không có ảnh chụp; lần khởi chạy đầu thật |
| APP-IMPORTS-1 | 2026-12-22 `test-app-imports-1` | PASS | — |

### 6.6.3 Quy trình và tài liệu
| Hạng mục | Báo cáo mới nhất | Kết luận (lịch sử) | Chưa kiểm chứng |
|---|---|---|---|
| DOC-11 | 2026-12-07 `test-report-AGENT-rename-r1` | PASS | Claude Code nạp import (cần phiên mới) |
| DOC-12 | 2026-12-07 `test-report-DOC-12-r2` | PASS (r1 FAIL DEF-008) | — |
| PRO-20 | 2026-12-08 `test-PRO-20` | PASS (vòng 1 FAIL trong cùng file) | — |
| PRO-21 | 2026-12-08 `test-PRO-21` | PASS | — |
| PRO-22 | 2026-12-09 `test-PRO-22-r2` | PASS (r1 FAIL major) | — |
| PRO-23 | 2026-12-09 `test-PRO-23-r2` | PASS (r1 FAIL) | — |
| PRO-25 | 2026-12-09 `test-PRO-25` | PASS (1 minor) | — |
| PRO-26 | 2026-12-09 `test-PRO-26` | PASS | — |
| DOC-14 | 2026-12-09 `test-DOC-14-r2` | PASS (r1 FAIL major) | — |
| PRO-30 (và PRO-31) | 2026-12-14 `test-docs-pro-30` | PASS | dùng skills trong ủy quyền thật (PRO-31) |
| PRO-18, PRO-19, PRO-28, PRO-33P, DIAG-1, DIAG-2 | không tìm thấy file báo cáo mang id này | không rõ (backlog ghi Done hoặc "Tester PASS") | — |
| DOC-16.1, 16.2 | 2026-12-15 `test-doc-16-1-16-2` | PASS | — |
| DOC-16.3 đến 16.6 | 2026-12-15 `test-doc-16-3-to-16-6`, `test-doc-16-r3` | PASS (r2 FAIL major DEF-DOC16R2-01) | phần dư R3-01..03 sửa sau r3, chưa kiểm lại |
| DOC-16.7, 16.8, 16.12 | 2026-12-15 `test-doc-16-7-8-12-r3` | PASS (16.7 FAIL ở r1, r2) | — |
| DOC-16.9, 16.10, 16.11 | 2026-12-15 `test-doc-16-r3` | PASS | 16.11 RELEASE.md không chạy lại ở r3; phần dư sửa sau r3 chưa kiểm lại |
| DOC-16.13 | — | chưa làm (Selected; Tester là chủ) | chính chương này không thay thế nó |
| LIC-PROJECT | — | chưa kiểm thử (backlog: "Done-pending-Tester") | — |

### 6.6.4 Game Windows: lưu trữ nén, runtime nền, icon, cài đặt (2026-12-14 đến 2026-12-17)
| Hạng mục | Báo cáo mới nhất | Kết luận (lịch sử) | Chưa kiểm chứng |
|---|---|---|---|
| ZIP-ZSTD | 2026-12-14 `test-zip-zstd` | partial (PASS for what was verified) | file thật 17 GB |
| WIZ-PICKER-TEXT | 2026-12-14 `test-zip-picker` | PASS | wizard trên màn hình thật |
| WIZ-ARCHIVE bước 0, 1 (ZIP-SPACE, ZIP-PROGRESS) | 2026-12-14 `test-wiz-archive-step1` | partial (PASS for what was verified) | file thật 17 GB, đĩa đầy |
| WIZ-ARCHIVE bước 1b | 2026-12-14 `test-wiz-archive-step1b` | partial (PASS headless, lưu trữ tổng hợp) | lưu trữ thật |
| WIZ-ARCHIVE bước 3a | 2026-12-14 `test-wiz-archive-step3a` | partial (PASS headless, macOS) | rar, OS khác, 17 GB thật, volume phân biệt hoa thường |
| WIZ-ARCHIVE bước 4a | 2026-12-14 `test-wiz-archive-4afix` | PASS (4a r1 PASS có 3 minor, đã sửa) | — |
| WIZ-ARCHIVE bước 5a | 2026-12-14 `test-wiz-archive-step5a` | partial (PASS headless r2) | DEF-WIZA5A-04 mở; giao diện thật |
| WIZ-ARCHIVE cờ | 2026-12-14 `test-wiz-archive-flag` | PASS | — |
| WIZ-ARCHIVE bước 3b | 2026-12-15 `test-wiz-archive-step3b-r3` | FAIL (r1 FAIL 2 major, r2 FAIL blocker, r3 FAIL major); chưa merge | — |
| WIZ-ARCHIVE bước 4b, 2, 5b | — | chưa kiểm thử (chưa làm) | REQ-WIZA-60..62, 70..72 |
| BASE-RETRY | 2026-12-15 `test-base-retry-r2` | PASS (r1 FAIL 3 major) | Tester không chạy Wine/winetricks/cabextract thật; cửa sổ và gameplay BlazBlue; Gatekeeper; Intel Mac |
| BASE-RETRY-FMT | 2026-12-15 `test-base-retry-fmt-r1` | PASS | — |
| UI-PCART backend | 2026-12-15 `test-ui-pcart-backend` | PASS cho bước 1-3 | — |
| UI-PCART core | 2026-12-15 `test-ui-pcart-core-r2` | PASS (r1 FAIL 1 major) | — |
| UI-PCART UI | 2026-12-15 `test-ui-pcart-ui-r2` | PASS (r1 FAIL DEF-PCARTUI-01 major) | cửa sổ thật, icon thật (BBCF, Strive, NFS13), Tauri end-to-end, forced-colours |
| INST-DIAG-1, -2 | 2026-12-16 `test-report-install-diagnosis-r1` | PASS (2 minor ghi chú, không có file DEF) | không cài Wine thật; trình cài đặt dài thật |
| INST-DIAG-4 | 2026-12-16 `test-report-install-engine-debug-r1` | PASS | — |
| engine-line (không có id backlog trong báo cáo) | 2026-12-17 `test-report-engine-line-r1` | PASS | — |
| Sparking ZERO DX11 (không có id) | 2026-12-17 `test-report-sparking-dx11-r1` | PASS cho thay đổi; "the experiment itself is NOT verified" | game thật |
| wineserver-env (không có id) | 2026-12-17 `test-report-wineserver-env-r1` | PASS | — |

### 6.6.5 Thoát nhanh, Steam, khóa chơi, tiêu điểm bàn phím (2026-12-21 đến 2026-12-23)
| Hạng mục | Báo cáo mới nhất | Kết luận (lịch sử) | Chưa kiểm chứng |
|---|---|---|---|
| PC-QUICKEXIT-1 | 2026-12-21 `test-pc-quickexit-1` (r1 và r2 trong một file) | PASS ở r2 (r1 FAIL: DEF-QEXIT-01 minor, -02 trivial) | Wine, game thật, cửa sổ Tauri; VoiceOver; Linux/Windows; 3+ toast trên thẻ cao |
| STEAM-1 slice 1 | 2026-12-22 `test-steam1-slice1-r3` | PASS (r1, r2 PASS "without a real Steam") | — |
| STEAM-1 slice 2 | 2026-12-22 `test-steam1-slice2-r5` (front matter ghi 2026-12-23) | PASS (r1 FAIL minor DEF-STEAM2-01; r4 PASS có điều kiện cho TA) | — |
| STEAM-1 slice 3 | 2026-12-23 `test-steam1-slice3-r10` | PASS (r6 FAIL DEF-STEAM3-06; r8 "not yet given"; r9 FAIL ngân sách CPU 1,07 %) | bản arm64; Intel và OS khác; ngân sách CPU khi Steam rảnh (≤ 0,1 %) không được yêu cầu |
| STEAM-1 slice 4 | — | chưa kiểm thử (chưa làm) | REQ-STEAM-27 (tài liệu) |
| STEAM-STATE-1, STEAM-HANDOFF-1 | 2026-12-23 `test-steam1-slice3-r10` | PASS (qua merge slice 3) | — |
| STEAM-KEYFOCUS-1 | 2026-12-23 `test-steam-keyfocus-1-r1` | partial ("PASS at code level", 0 lỗi); đã merge 4c46fcb theo yêu cầu stakeholder | AC-01..03 chạy thật; giới hạn 250 ms; macOS 13 trở xuống; biên dịch Windows/Linux |
| PLAY-LOCK-01 | — | chưa kiểm thử (spec và thiết kế đã duyệt 2026-12-23, chưa build) | toàn bộ REQ-LOCK |
| STEAM-TRAY-1, TOR-39 và các mục New khác | — | chưa kiểm thử | — |

Nguồn: docs/04-wbs/backlog.md, docs/05-quality/reports/tester/ (các file nêu trong bảng)

## 6.7 Lỗi còn mở

Trạng thái lấy từ dòng "closed/fixed" của báo cáo vòng sau và từ backlog; trường `status:` trong front matter của file DEF không phản ánh trạng thái lỗi (xem 6.10). Các lỗi STEAM1-01..04, STEAM2-01, -02, STEAM3-01..07, QEXIT-01, -02, BASERETRY-01..03, PCART4-01, -02, PCARTUI-01, WIZA4A-01..03, WIZA5A-01..03, W3C-01..11, UI32-01, DEF-013, DEF-008 và DEF-001..003 của STO-01 đã được ghi đóng.

### 6.7.1 Blocker và major
| Lỗi | Mức | Hạng mục | Trạng thái | Ghi chú |
|---|---|---|---|---|
| DEF-WIZA3B-04 (`sh` SIGILL, test `native_installer` flaky) | major | WIZ-ARCHIVE 3b | mở; nhánh chưa merge | 5/120 lần ở head de1f677 so với 0/180 ở base; nguyên nhân chưa rõ |
| DEF-WIZA3B-02 (test khóa flaky) | major | WIZ-ARCHIVE 3b | không rõ | r3 ghi mọi lỗi trong ~200 lần chạy là một test khác |
| DEF-WIZA3B-01, -03 (bản sửa chưa commit) | major, blocker | WIZ-ARCHIVE 3b | không rõ đã đóng; nhánh chưa merge | lỗi đối với bàn giao, không phải đối với sản phẩm |
Không có blocker hay major nào được ghi là mở trên mã đã merge vào `main`.

### 6.7.2 Minor và trivial
| Lỗi | Mức | Theo dõi ở backlog |
|---|---|---|
| DEF-UITEST-01 (`npm test` treo trong `launchcard`) | minor | DEF-UITEST-01 |
| DEF-WIZA5A-04 (focus của thông báo lỗi chỉ kiểm bằng regex) | minor | DEF-WIZA5A-04 |
| DEF-PCART4-03 (tắt worker icon chưa có test) | minor | UI-PCART-DEF4-03 |
| DEF-PCARTUI-02 (icon dọc tràn khung) | minor | UI-PCART-DEFUI-02 |
| DEF-001 UI-31 (welcome lấy focus đã chuyển) | minor | UI-33 |
| DEF-UI10-01 | minor | UI-24 |
| DEF-U15-01 | minor | UI-27 |
| DEF-W4-01, DEF-W4-02 | minor | UI-14 và dòng 60 của backlog |
| DEF-W12-03, DEF-W12-04 | trivial | UI-16 |
| DEF-W3A-01, -02, -03 | minor | UI-19, UI-20, UI-21 |
| DEF-009, DEF-011 (SET-13) | minor | SET-15 |
| DEF-010 (SET-13, mục menu native) | minor | SET-16 |
| DEF-001, DEF-002 launchcard | minor | UI-LAUNCHCARD-DEF-001, -002 |
| DEF-005, DEF-006 (minor), DEF-007 (trivial) GFX-09/POS-10 | minor, trivial | không thấy trong backlog |
| DEF-DOC167-13 | minor | DEF-DOC167-13 |
| DEF-DOC16R3-04 | trivial | DEF-DOC16R3-04 |
| DEF-DOC16R3-01..03 | minor, trivial | sửa sau r3, chưa kiểm lại |
| DEF-004 STO-01 | minor | sửa sau báo cáo r2, chưa kiểm lại |
| FLAKY-ENV-NESTED (test runner flaky) | không có file DEF | FLAKY-ENV-NESTED |

Nguồn: docs/05-quality/reports/tester/*DEF*.md, docs/05-quality/reports/tester/2026-12-15-test-wiz-archive-step3b-r3.md, docs/05-quality/reports/tester/2026-12-23-test-steam1-slice3-r10.md, docs/04-wbs/backlog.md

## 6.8 Ma trận truy vết yêu cầu

### 6.8.1 Cách đọc
- "Có" = id (hoặc một dải, hoặc ký hiệu rút gọn của bảng truy vết) xuất hiện trong báo cáo Tester có kết luận PASS, hoặc id xuất hiện trong file mã/test của repo.
- "Chỉ mã" = id chỉ thấy trong mã hoặc test, không thấy trong báo cáo Tester.
- "Không" = không tìm thấy bằng chứng theo id. Đây không chứng minh là chưa kiểm thử; có thể đã kiểm qua tiêu chí màn hình.
- "Chưa xây" = tính năng chưa có mã.

### 6.8.2 Tổng hợp theo spec
| Spec (trạng thái) | Tiền tố | Số id | Có bằng chứng | Không có | Báo cáo / test chính | Tình trạng |
|---|---|---|---|---|---|---|
| `wiz-archive` (approved) | REQ-WIZA | 48 | 33 (13 trong đó chỉ mã) | 15 | `test-wiz-archive-step1`, `-step1b`, `-step3a`, `-step4a`, `-4afix`, `-step5a`; `crates/library/src/archive/*.rs`, `ui/src/components/PcWizard.svelte` | phần đã merge PASS headless; 3b FAIL; 4b, 2, 5b chưa làm |
| `pc-game-removal` (draft) | REQ-RM, REQ-LO | 17 | 16 | 1 (LO-09) | `test-DEF-012-r1` (RM-01..04), `test-STO-18-r1` (RM-05..08, LO-01..08); `ui/src/lib/removal.test.js` | PASS |
| `pc-game-window` (draft) | REQ-WIN | 12 | 0 | 12 | không có báo cáo; backlog WIN-41, WIN-42 | không rõ |
| `pc-tile-art` (approved) | REQ-PCART | 34 | 16 (1 chỉ mã) | 18 | `test-ui-pcart-backend`, `-core`, `-core-r2`, `-ui-r2`; `crates/library/src/tile_icon.rs`, `ui/src/components/home/Tile.render.test.js` | PASS; UI kiểm theo VW-PCART, không theo REQ |
| `torrent-download` (review) | REQ-TOR | 71 | 0 | 71 | — | chưa xây (ADR-003 Proposed) |
| `ui-40-home-system-filter` (approved) | REQ-UI40 | 29 | 29 (dải 01..29 trong báo cáo) | 0 | `test-ui-40`, `test-ui-40-all-count`; `homeSystem.test.js`, `SystemFilter.render.test.js` | partial (headless) |
| `settings-layout` (approved) | REQ-SET | 24 | 23 | 1 (SET-04, chỉ nhìn) | `test-report-SET-13-r1` mục 6; `settingsTabs.test.js`, `gamepadNav.test.js` | partial (PASS tĩnh) |
| `base-runtimes-retry` (review) | REQ-BASE | 11 | 11 | 0 | `test-base-retry` (bảng truy vết), `test-base-retry-r2` | PASS; tải thật không kiểm |
| `keyfocus` (approved) | REQ-KEYFOCUS | 9 | 9 (ký hiệu REQ-01..09) | 0 | `test-steam-keyfocus-1-r1` mục 6; `src-tauri/src/front.rs`, `commands/launch.rs`, `commands/steam_play.rs` | partial (mức mã) |
| `play-lock` (approved 2026-12-23) | REQ-LOCK | 14 | 0 | 14 | — | chưa xây |
| `pc-quickexit` (approved) | REQ-QEXIT | 17 | 17 (ký hiệu REQ-01..17) | 0 | `test-pc-quickexit-1` mục 6; `crates/core/src/quickexit.rs`, `quickExit.test.js`, `QuickExitCard.render.test.js` | PASS (r2) |
| `steam` (approved) | REQ-STEAM | 27 | 26 | 1 (STEAM-27 tài liệu, slice 4) | `testplan-steam1` (1.2, 2.2, 3.2), `test-steam1-slice1-r3`, `-slice2-r5`, `-slice3-r10`; `crates/core/src/steam.rs`, `crates/library/src/adapters/steam/*` | PASS slice 1-3 |
| `ui-09-home` (draft), `ui-09-home-shelf-drag` (draft) | UI-09-R<n>, DRG1..29 (không phải REQ) | 89 + 29 hàng | theo bước W1-W4 và UI-32 | không đếm theo id | `test-UI-09-*`, `test-UI-32-r3` | xem 6.6.2 |
| **Tổng REQ** | 13 tiền tố | **313** | **180** | **133** | | |

Phân tích 133 id không có bằng chứng: 85 thuộc tính năng chưa xây (REQ-TOR 71, REQ-LOCK 14) và 48 là khoảng trống thật hoặc truy vết gián tiếp (REQ-WIZA 15, REQ-WIN 12, REQ-PCART 18, REQ-LO 1, REQ-SET 1, REQ-STEAM 1). Ghi chú: grep tìm thấy 72 id REQ-TOR, nhưng REQ-TOR-58 chỉ xuất hiện trong một câu ngoài phạm vi (theo `test-doc-16-3-to-16-6`), nên tính 71.

### 6.8.3 Chi tiết theo dải yêu cầu
| Dải REQ | Nội dung | Spec / thiết kế | Bằng chứng kiểm thử | Trạng thái |
|---|---|---|---|---|
| REQ-WIZA-01..04 | chọn lưu trữ, bước Requirements | `wiz-archive` 4.1; `docs/03-design/WIZ-ARCHIVE/` | `test-wiz-archive-step5a` (01..03) | 01-03 có; **04 không** |
| REQ-WIZA-10..19 | xem trong lưu trữ, giải nén, quyết định | 4.2; ADR-004 | `test-wiz-archive-step4a` (13, 19), step1b, mã `archive/decide.rs`, `plan.rs` | có (16, 19 chỉ báo cáo) |
| REQ-WIZA-20..24 | chữ và tiến độ khi giải nén | 4.5 | step1, step5a; mã | có, **22 không** |
| REQ-WIZA-30..35 | kiểm chỗ trống | 4.3 | step1, step4a (35) | có, **31, 34 không** |
| REQ-WIZA-40..46 | staging, hủy, dọn | 4.4 | step3a; 3b FAIL | có một phần; **42, 44 không**; 3b chưa merge |
| REQ-WIZA-50..59 | định dạng, lồng, bảo vệ, chia nhiều phần | 4.6 | step3a, step4a (57), `test-zip-zstd` | có một phần; **50, 53, 54 không**; rar không chạy |
| REQ-WIZA-60..62 | tài liệu tính năng | 4.7 | — | **không** (phần còn lại thuộc 5b) |
| REQ-WIZA-70..72 | nhánh "game đã có" | 4.8 | — | **không** (bước 2 chưa làm) |
| REQ-RM-01..04, 08 | xóa đúng thư mục `native/pc/<id>` | `pc-game-removal` A | `test-DEF-012-r1`; `test-STO-18-r1` (RM-08 test tên độc) | có, PASS |
| REQ-RM-05..07 | hỏi trước, nói rõ mất save | B; `docs/03-design/STO-18/` | `test-STO-18-r1`, `-r1b`; `removal.test.js`, ảnh `library-confirm-remove` | có, PASS |
| REQ-LO-01..09 | thư mục sót lại | C | `test-STO-18-r1` (LO-01..08) | có; **LO-09 không** |
| REQ-WIN-01..12 | cửa sổ game Windows | `pc-game-window` (draft; CD-014 mở) | không có báo cáo Tester | **không** |
| REQ-PCART-01..04 | ảnh nào thắng trên ô PC | `pc-tile-art` 4.1 | báo cáo PCART (01, 04) | có; **02, 03 không** |
| REQ-PCART-10..16 | trích icon exe | 4.2 | `test-ui-pcart-backend`, `-core` | có; **14, 16 không** |
| REQ-PCART-20..28 | khi nào trích, cache | 4.3 | `test-ui-pcart-core-r2` | có; **23 không** |
| REQ-PCART-30..35 | ảnh ô sinh ra | 4.4; CD-018 | chỉ gián tiếp qua VW-PCART-14, -16 trong `test-ui-pcart-ui` | **không theo id** |
| REQ-PCART-40..44 | hình thức, trợ năng, trạng thái | 4.5 | chỉ gián tiếp qua VW-PCART | **không theo id** |
| REQ-PCART-50..52 | hiệu năng, riêng tư | 4.6 | 51 trong báo cáo | **50, 52 không** |
| REQ-TOR-01..76 | tải torrent | `torrent-download` (review); ADR-003 Proposed; CD-013 mở | — | chưa xây |
| REQ-UI40-01..29 | bộ lọc hệ máy trên Home | `ui-40-home-system-filter`; `docs/03-design/UI-40/` | `test-ui-40`, `-all-count`; `homeSystem.test.js` | có, partial (headless) |
| REQ-SET-01..24 | bố cục Settings 6 tab | `settings-layout`; `docs/03-design/SET-13/` | `test-report-SET-13-r1` mục 6 | 23 có; **04 chỉ nhìn, chưa chạy**; nhiều ca Look chưa chạy |
| REQ-BASE-01..11 | bước runtime nền hỏng được ghi, thử lại | `base-runtimes-retry` (review) | `test-base-retry` bảng truy vết, `-r2` | có, PASS; tải `cabextract` thật chỉ có ở lần chạy của Engineer |
| REQ-KEYFOCUS-01..09 | game nhận phím không cần click | `keyfocus`; `docs/03-design/STEAM-KEYFOCUS-1/tech-design.md` | `test-steam-keyfocus-1-r1` mục 6 (T1-T10) | có ở mức mã; AC-01..03 chưa chạy thật |
| REQ-LOCK-01..14 | chỉ một game mở hay đang khởi động | `play-lock`; `docs/03-design/PLAY-LOCK-01/` | — | chưa xây |
| REQ-QEXIT-01..17 | thông báo thoát nhanh | `pc-quickexit`; `docs/03-design/PC-QUICKEXIT-1/`; ADR-007 | `test-pc-quickexit-1` mục 6 | có, PASS r2; chưa chạy game thật |
| REQ-STEAM-01..26 | cài, thư viện, Play của Steam | `steam`; `docs/03-design/STEAM-1/`; ADR-008..011 | `testplan-steam1`, slice 1-3 | có, PASS |
| REQ-STEAM-27 | tài liệu | `steam` | — | **không** (slice 4) |

Nguồn: docs/01-business-analysis/spec/*.md, docs/01-business-analysis/SRS.md (mục 6), docs/05-quality/reports/tester/ (các báo cáo nêu trong bảng), ui/src/lib/removal.test.js, ui/src/lib/homeSystem.test.js, ui/src/lib/settingsTabs.test.js, ui/src/lib/quickExit.test.js, crates/library/src/archive/, crates/library/src/tile_icon.rs, crates/core/src/quickexit.rs, crates/core/src/steam.rs, src-tauri/src/front.rs

## 6.9 Độ phủ yêu cầu phi chức năng (NFR)

"Khoảng trống" = không có kiểm tra lặp lại được. Cập nhật từ bảng của TEST-PLAN (2026-12-15) bằng bằng chứng mới tới 2026-12-23.

| NFR | Kiểm thử hiện nay | Bằng chứng hoặc lý do |
|---|---|---|
| PERF-01 runner tách khỏi UI | một phần | đọc mã; test `architecture` canh phân lớp; một lần chạy thật |
| PERF-02 độ trễ âm thanh | khoảng trống | không có mục tiêu số (OQ-04) |
| PERF-03 Home, ô ảnh không làm chậm UI | khoảng trống | không có script đo; REQ-PCART-50, -52 không có bằng chứng theo id |
| PERF-04 khung hình | khoảng trống | không có mục tiêu (OQ-04). Mới: ngân sách CPU trong game của STEAM-1 (≤ 1 % một lõi, tech design 9) được đo thật: r9 1,07 % (FAIL), r10 0,87 % (PASS); ngân sách này không có trong SRS |
| REL-01 core hỏng chỉ mất game | một phần | fake core và `scripts/smoke.sh`; không có minh họa core crash (TP-9) |
| REL-02 lưu 30 s và khi thoát | một phần | smoke bước 2 kiểm SRAM qua các lần chạy; bộ đếm 30 s không thấy test |
| REL-03 không để trạng thái dở | một phần | test `library` theo ADR-004 cho các bước đã merge; bước 3b (khóa, quét khi khởi động) FAIL ba lần, chưa merge; test khóa flaky |
| SEC-01 không có bí mật trong repo | khoảng trống | chỉ kiểm bằng mắt; không có máy quét bí mật |
| SEC-02 đồng ý cài, quyền host tắt mặc định | một phần | test mặc định profile; wizard ở L4 và bằng tay. STEAM-1 có test chặn file đăng nhập (DEF-STEAM1-01 đã đóng) |
| SEC-03 chống sao chép chỉ báo cáo | khoảng trống | chỉ đọc |
| SEC-04 HTTPS cho core | khoảng trống | không có test lược đồ URL. Liên quan: REQ-BASE-09 (checksum bắt buộc cho `cabextract`) có test |
| PRIV-01 mạng tùy chọn, ảnh opt-in | khoảng trống | không định nghĩa bắt gói mạng |
| PRIV-02 torrent ẩn, không upload | không áp dụng | chưa xây |
| USE-01 không cấu hình tay | khoảng trống | chưa chạy trên máy sạch |
| USE-02 dùng được chỉ bằng tay cầm | một phần | test logic `gamepadNav`, `homeNav`, `shellNav`; tay cầm thật chỉ bằng tay |
| USE-03 giảm chuyển động, trợ năng | một phần | `motion.test.js`; tiêu chí trên ảnh chụp; không có kiểm toán trợ năng tự động; VoiceOver không chạy (UI-40, PC-QUICKEXIT-1) |
| USE-04 chữ rõ ràng | khoảng trống | người đọc; QEXIT-12 kiểm bằng grep chuỗi |
| PORT-01 ba hệ điều hành | khoảng trống | CI tắt; chỉ macOS; STEAM-KEYFOCUS-1 không biên dịch ngoài macOS |
| PORT-02 Wine chỉ trên macOS | một phần | đọc mã và test macOS (REQ-STEAM-01 có test build không Steam); bản Windows không chạy |
| PORT-03 thư mục dữ liệu theo OS | khoảng trống | chỉ macOS |
| LIC-01 không kèm ROM, BIOS, GPTK | khoảng trống | chỉ đọc; không kiểm gói. REQ-STEAM-02 (không kèm file Steam) có test |
| LIC-02 không chép mã, clean-room, `vendor/` | khoảng trống | chỉ review |
| LIC-03 giấy phép UnRAR | khoảng trống | đề xuất, chưa xác nhận |
| QA-01 spec, test, PASS trước merge | theo quy trình, có ngoại lệ | báo cáo Tester; không có công cụ ép buộc; xem 6.10 (WIN-41/42, LIC-PROJECT) |

Tổng: 24 NFR; 0 được kiểm đầy đủ bằng check lặp lại được; 9 một phần (PERF-01, REL-01..03, SEC-02, USE-02, USE-03, PORT-02, QA-01 theo quy trình); 14 khoảng trống; 1 không áp dụng.

Nguồn: docs/01-business-analysis/SRS.md (mục 7, 10), docs/05-quality/TEST-PLAN.md (mục 13, 15), docs/05-quality/reports/tester/2026-12-23-test-steam1-slice3-r9.md, docs/05-quality/reports/tester/2026-12-23-test-steam1-slice3-r10.md, docs/05-quality/reports/tester/2026-12-15-test-base-retry.md

## Điểm lệch và khoảng trống

### A. Yêu cầu không có bằng chứng kiểm thử (48, không tính tính năng chưa xây)
| Id | Ghi chú | Đường dẫn |
|---|---|---|
| REQ-WIZA-04, 22, 31, 34, 42, 44, 50, 53, 54 | phần đã merge nhưng không thấy id trong báo cáo hay mã | docs/01-business-analysis/spec/wiz-archive.md |
| REQ-WIZA-60, 61, 62, 70, 71, 72 | bước 5b và bước 2 chưa làm | docs/04-wbs/backlog.md (WIZ-ARCHIVE) |
| REQ-WIN-01..12 | không có báo cáo Tester; WIN-41/42 chỉ có dòng backlog | docs/01-business-analysis/spec/pc-game-window.md |
| REQ-PCART-02, 03, 14, 16, 23, 30..35, 40..44, 50, 52 | UI kiểm theo VW-PCART, không truy về REQ | docs/05-quality/reports/tester/2026-12-15-test-ui-pcart-ui-r2.md |
| REQ-LO-09 | không có trong bảng bao phủ STO-18 | docs/05-quality/reports/tester/2026-12-07-test-STO-18-r1.md |
| REQ-SET-04 | "NOT covered (look only)" | docs/05-quality/reports/tester/2026-12-07-test-report-SET-13-r1.md |
| REQ-STEAM-27 | tài liệu, slice 4 | docs/05-quality/reports/tester/2026-12-22-testplan-steam1.md |
Chưa xây (không phải lỗi): REQ-TOR (71), REQ-LOCK (14).

### B. Hạng mục ghi Done hoặc đã merge mà không có PASS trong báo cáo
| Hạng mục | Điểm lệch | Đường dẫn |
|---|---|---|
| WIN-41, WIN-42 | backlog ghi "Tester PASS for the scoped code checks only", nhưng không có file báo cáo; WIN-42 tự ghi "no Tester report file" | docs/04-wbs/backlog.md |
| LIC-PROJECT | PM đổi giấy phép trong `src-tauri/Cargo.toml`; "Done-pending-Tester", Tester chưa xem | docs/04-wbs/backlog.md |
| PRO-18, PRO-19, PRO-28, PRO-33P, DIAG-1, DIAG-2 | Done; không tìm thấy file báo cáo Tester mang id này | docs/04-wbs/backlog.md, docs/05-quality/reports/tester/ |
| DOC-16.3..16.6, 16.9, 16.10 | phần dư R3-01..03 sửa sau vòng Tester cuối, chưa kiểm lại | docs/04-wbs/backlog.md |
| DOC-16-Q67, DOC-16-Q07 | sửa trong USAGE.md "uncommitted, Tester to check" | docs/04-wbs/backlog.md |
| STO-01 | Done, nhưng DEF-004 sửa sau báo cáo r2 và không kiểm lại | docs/04-wbs/backlog.md, docs/05-quality/reports/tester/2026-12-07-test-report-STO-01-r2.md |
| STEAM-KEYFOCUS-1 | merge vào `main` trước các lần chạy thật AC-01..03 (theo yêu cầu stakeholder); PASS chỉ ở mức mã | docs/05-quality/reports/tester/2026-12-23-test-steam-keyfocus-1-r1.md |

### C. Trạng thái backlog cũ so với báo cáo
| Hạng mục | Backlog ghi | Báo cáo | Đường dẫn |
|---|---|---|---|
| STO-18 | "awaiting the Tester" | PASS r1, r1b (2026-12-07) | docs/05-quality/reports/tester/2026-12-07-test-STO-18-r1b.md |
| DEF-012 | "awaiting the Tester" | PASS r1 (2026-12-07) | docs/05-quality/reports/tester/2026-12-07-test-DEF-012-r1.md |
| DES-16 | "Selected" | PASS r1 (2026-12-07) | docs/05-quality/reports/tester/2026-12-07-test-DES-16-r1.md |
| DOC-14 | hai dòng cùng id (một Done, một New "three minor doc nits") | — | docs/04-wbs/backlog.md (dòng 43 và 52) |

### D. Kết luận mâu thuẫn hoặc áp dụng quy tắc không đều
| Điểm | Ví dụ | Đường dẫn |
|---|---|---|
| PASS khi còn ca chưa chạy, trái quy tắc "PASS chỉ khi không còn ca chưa chạy" | SET-13 "PASS (static)", GFX-09/POS-10, UI-39 "NOT a full PASS", UI-40, UI-LAUNCHCARD-TEXT, STEAM-KEYFOCUS-1 "PASS at code level" | các báo cáo nêu trong 6.6 |
| Lỗi minor xử lý hai cách: có vòng PASS kèm minor mở, có vòng FAIL chỉ vì minor | PASS: UI-31, UI-15, PRO-25, UI-09 W1-W2, UI-PCART UI r2. FAIL: PC-QUICKEXIT-1 r1, STEAM-1 slice 2 r1, slice 3 r6, UI-32 r2 | docs/05-quality/reports/tester/2026-12-09-test-UI-31.md, docs/05-quality/reports/tester/2026-12-22-test-steam1-slice2.md |
| Hai vòng FAIL trở lên trên hạng mục đã ở mức 2: quy tắc nâng mức không có hiệu lực thêm | WIZ-ARCHIVE 3b (3 FAIL), STEAM-1 slice 3 (r6, r9 FAIL) | docs/04-wbs/backlog.md (WIZ-ARCHIVE-5B3B) |
| Vòng không có kết luận | STEAM-1 slice 3 r8 "Verdict: not yet given" | docs/05-quality/reports/tester/2026-12-23-test-steam1-slice3-r8.md |
| Kiểm trên worktree chưa commit (trước PRO-34) | UI-09 W3a, UI-10 r2 | docs/05-quality/reports/tester/2026-12-08-test-UI-09-W3a.md, docs/05-quality/reports/tester/2026-12-08-test-UI-10-r2.md |
| Hai vòng trong một file | PRO-20 (vòng 1 FAIL, rồi PASS), PC-QUICKEXIT-1 (r1 FAIL, R2 PASS) | docs/05-quality/reports/tester/2026-12-08-test-PRO-20.md, docs/05-quality/reports/tester/2026-12-21-test-pc-quickexit-1.md |
| Trạng thái DEF hai nơi khác nhau | front matter `status: draft` nhưng thân ghi "Status: closed" | docs/05-quality/reports/tester/2026-12-21-DEF-QEXIT-01-toast-covers-card.md |
| Id lỗi trùng | 9 file `DEF-001-*`, 4 file `DEF-002-*` thuộc các hạng mục khác nhau | docs/05-quality/reports/tester/ |
| Ngày tên file khác front matter | `2026-12-22-test-steam1-slice2-r5.md` ghi `date: 2026-12-23` | docs/05-quality/reports/tester/2026-12-22-test-steam1-slice2-r5.md |
| Lỗi không được theo dõi | DEF-005, -006, -007 (GFX-09/POS-10) không có dòng backlog | docs/05-quality/reports/tester/2026-12-07-DEF-005-gfx-pos.md |

### E. Tài liệu nền đã cũ
| Tài liệu | Điểm lệch | Đường dẫn |
|---|---|---|
| SRS mục 6 | chỉ mục 235 REQ trong 7 spec; hiện có 313 REQ trong 13 tiền tố (thiếu `base-runtimes-retry`, `keyfocus`, `pc-quickexit`, `play-lock`, `steam`) | docs/01-business-analysis/SRS.md |
| TEST-PLAN mục 12 | 618 test node (2026-12-15); chạy sau merge 2026-12-23 là 739 | docs/05-quality/TEST-PLAN.md |
| Mẫu báo cáo | 45 file thiếu `id:`, 31 file không có `Role: tester`; hai kiểu tên file (`test-report-<topic>-r<N>` và `test-<topic>`) | docs/05-quality/reports/tester/ |
| Định nghĩa mức nghiêm trọng | vẫn là đề xuất (TP-1) | docs/05-quality/TEST-PLAN.md |
| Ký hiệu truy vết | báo cáo dùng id rút gọn (`REQ-01`, `RM-05..07`, `07`) nên grep không tìm được | docs/05-quality/reports/tester/2026-12-23-test-steam-keyfocus-1-r1.md, docs/05-quality/reports/tester/2026-12-07-test-STO-18-r1.md |

### F. Điều chưa kiểm chứng của chính chương này
Không chạy lệnh test nào; kết luận đọc bằng grep và đọc từng phần; độ phủ REQ dựa trên khớp chuỗi id và đọc tay các bảng truy vết, không dựa trên lần chạy độ phủ; trạng thái "đóng" của một số lỗi cũ (DEF-WIZA3B-01..03) không rõ; không mở mã để xác nhận test nêu trong báo cáo vẫn tồn tại.

Nguồn: docs/04-wbs/backlog.md, docs/01-business-analysis/SRS.md, docs/05-quality/TEST-PLAN.md, docs/05-quality/reports/tester/, docs/01-business-analysis/spec/
