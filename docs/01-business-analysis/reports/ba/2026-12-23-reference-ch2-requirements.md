---
id: REF-CH2-REQUIREMENTS
status: draft
date: 2026-12-23
author-role: ba
sources: docs/01-business-analysis/SRS.md; docs/01-business-analysis/GLOSSARY.md; docs/01-business-analysis/USE-CASES.md; docs/01-business-analysis/spec/wiz-archive.md; docs/01-business-analysis/spec/pc-game-removal.md; docs/01-business-analysis/spec/pc-game-window.md; docs/01-business-analysis/spec/pc-tile-art.md; docs/01-business-analysis/spec/torrent-download.md; docs/01-business-analysis/spec/ui-40-home-system-filter.md; docs/01-business-analysis/spec/settings-layout.md; docs/01-business-analysis/spec/ui-09-home.md; docs/01-business-analysis/spec/ui-09-home-shelf-drag.md; docs/01-business-analysis/spec/base-runtimes-retry.md; docs/01-business-analysis/spec/keyfocus.md; docs/01-business-analysis/spec/play-lock.md; docs/01-business-analysis/spec/pc-quickexit.md; docs/01-business-analysis/spec/steam.md; docs/01-business-analysis/reports/ba/ (5 reports)
links: docs/01-business-analysis/SRS.md, docs/01-business-analysis/GLOSSARY.md, docs/01-business-analysis/USE-CASES.md, docs/04-wbs/backlog.md
---
# Chương 2 — Yêu cầu nghiệp vụ

Chương này là bản đối chiếu yêu cầu của vuretro, tổng hợp từ SRS, GLOSSARY, USE-CASES, 14 spec trong `spec/` và các báo cáo BA. Chương chỉ tổng hợp lại, không thêm yêu cầu mới. Câu chữ gốc, nguồn và tiêu chí chấp nhận đầy đủ của từng ID nằm trong spec tương ứng. Khi tài liệu không nói gì về một điểm, chương ghi "chưa có trong tài liệu". Khi chương này viết, không chạy chương trình nào và không đọc mã nguồn.

Nguồn: docs/01-business-analysis/SRS.md, docs/01-business-analysis/spec/

## 2.1 Mục đích và phạm vi sản phẩm

| Mục | Nội dung |
|---|---|
| Mục đích của SRS | Một nơi duy nhất nói vuretro phải làm gì, làm tốt đến mức nào, và mỗi yêu cầu được viết ở đâu. SRS chỉ là chỉ mục và khung; yêu cầu chức năng nằm trong spec và giữ nguyên ID. |
| Sản phẩm | Ứng dụng chơi game retro đa nền tảng (Rust workspace + Tauri + Svelte). Game console chạy qua libretro core. Trên macOS, game Windows chạy qua Wine (renderer wined3d, DXVK, DXMT, D3DMetal; engine; bản vá theo game). |
| Kiến trúc nhìn từ ngoài | App desktop (Tauri, UI Svelte). Mỗi game chạy trong một tiến trình runner riêng. Runner nạp libretro core; Wine được khởi động trực tiếp qua `spawn_native`. |
| Ngoài phạm vi (không thương lượng) | Không đóng gói ROM, BIOS hay Apple Game Porting Toolkit; người dùng tự nhập của mình. Không đưa bí mật vào repo. Không chép mã có giấy phép không tương thích. |
| Phạm vi chi tiết, mục tiêu, các bên liên quan | Nằm trong CHARTER đã được duyệt; SRS không chép lại. |
| Phạm vi nền tảng | macOS (phát triển, nền tảng chính); Ubuntu và Windows (đích CI). Game Windows qua Wine chỉ chạy trên macOS; Wine trên Linux nằm ngoài phạm vi cho đến khi được thêm. |
| Mạng | Chơi không cần mạng. Mạng chỉ dùng cho: cài core (HTTPS), ảnh bìa (người dùng phải bật), tải engine/renderer, và torrent (đã lên kế hoạch, chưa xây). |
| Ràng buộc | C-01 Rust/Tauri/Svelte, kiến trúc lục giác với các port. C-02 Wine chỉ trên macOS. C-03 hành vi Wine mới kiểm trên một máy; CI đang tắt. C-04 Kanban, chỉ làm mục "Selected". C-05 nói với người dùng bằng tiếng Việt, tài liệu bằng tiếng Anh. C-06 phạm vi và ưu tiên do người dùng quyết. |
| Giả định | A-01 phần lớn kiểm thử dùng fake; ít chạy với game thật. A-02 người dùng đầu tiên và chính là stakeholder (giả thuyết). A-04 M5 (RetroAchievements, core render phần cứng, netplay) không phải cam kết. |

Nguồn: docs/01-business-analysis/SRS.md (mục 1, 3, 5, 8, 9), AGENT.md

## 2.2 Nhóm người dùng và tác nhân

| Nhóm / tác nhân | Mô tả | Trạng thái |
|---|---|---|
| Owner-player | Stakeholder: chơi console và game Windows, thêm game và BIOS, quyết định phạm vi. Người dùng đầu tiên. | Đã xác nhận (CHARTER mục 10) |
| Người hâm mộ retro khác, người chơi game PC trên Mac | Người dùng có thể có về sau; phải dùng được mà không cấu hình gì. | Giả thuyết (OQ-01); chưa có bằng chứng |
| Người chỉ dùng gamepad | Dùng toàn bộ UI chỉ bằng gamepad. | Từ PLAN M4, ui-09-home |
| Second player | Người chơi thứ hai trên cùng máy, hoặc trên máy khác qua netplay (đã lên kế hoạch). | USE-CASES 2.1 |
| Hệ thống và dịch vụ ngoài | App vuretro; libretro core / engine Wine; nguồn tải core; nguồn ảnh bìa (phải bật); host của engine và renderer (SHA-256 cố định); torrent peer (kế hoạch); netplay peer (kế hoạch). | USE-CASES 2.1 |
| Steam client (Windows, chạy dưới Wine) | Nguồn game và nơi đăng nhập trong tính năng STEAM-1. | spec/steam.md; chưa có trong USE-CASES |

Nguồn: docs/01-business-analysis/SRS.md (mục 4), docs/01-business-analysis/USE-CASES.md (mục 2.1), docs/01-business-analysis/spec/steam.md

## 2.3 Bảng yêu cầu chức năng

Quy ước. Ưu tiên: M = Must, S = Should, C = Could. "—" nghĩa là spec không ghi ưu tiên (chưa có trong tài liệu). Cột "Trạng thái" lấy `status` của spec; thêm `pending` hoặc `hypothesis` khi chính spec ghi như vậy cho ID đó. SRS (2026-12-15) đếm 235 REQ ID trong 7 spec (mục 2.3.1 đến 2.3.7). Mục 2.3.8 liệt kê hai spec dùng hệ ID riêng. Mục 2.3.9 liệt kê 79 REQ ID của các spec viết sau SRS hoặc không được SRS lập chỉ mục.

Nguồn: docs/01-business-analysis/SRS.md (mục 6)

### 2.3.1 Wizard PC: archive (SPEC-WIZA, 48 ID)

| REQ | Nội dung | Ưu tiên | Trạng thái | Spec |
|---|---|---|---|---|
| REQ-WIZA-01 | Bộ chọn tệp của wizard nhận `exe, msi, iso, zip, 7z, rar` | M | approved | wiz-archive |
| REQ-WIZA-02 | Thay câu WIZ-PICKER-TEXT bằng câu nói được chọn archive, app giải nén trước, cần chỗ trống | M | approved | wiz-archive |
| REQ-WIZA-03 | Archive kéo thả hoặc truyền đường dẫn đi chung một luồng | M | approved | wiz-archive |
| REQ-WIZA-04 | Tệp mang đuôi archive mà không đọc được: thông báo rõ, không ghi gì | M | approved | wiz-archive |
| REQ-WIZA-10 | Đọc danh sách tên và kích thước trước, chưa giải nén | M | approved | wiz-archive |
| REQ-WIZA-11 | Không có chương trình Windows: báo rõ; nếu giống game console thì gợi ý Add games | M | approved | wiz-archive |
| REQ-WIZA-12 | Chỉ giải nén vào staging; không ghi vào thư viện trước khi bấm Install | M | approved | wiz-archive |
| REQ-WIZA-13 | Quyết định theo tệp thật: (a) installer, (b) game đã cài, (c) mơ hồ, (d) không dùng được | M | approved | wiz-archive |
| REQ-WIZA-14 | Tự chọn chương trình chính theo luật xếp hạng; không hỏi khi đã rõ | M | approved | wiz-archive |
| REQ-WIZA-15 | Trường hợp mơ hồ: hỏi một lần, tối đa 5 lựa chọn và "None of these" | M | approved | wiz-archive |
| REQ-WIZA-16 | Không có gì dùng được: một câu giải thích, xoá staging, quay lại bước Choose | M | approved | wiz-archive |
| REQ-WIZA-17 | Đề xuất tên game, sửa được; báo trùng tên trước khi giải nén | M | approved | wiz-archive |
| REQ-WIZA-18 | Bỏ qua các tệp rời ở gốc archive (`.url`, `.txt`, `.nfo`, `.bat`...); không chép vào game | M | approved | wiz-archive |
| REQ-WIZA-19 | Ảnh đĩa PC trong archive đi sang luồng đĩa; định dạng chưa hỗ trợ thì nêu tên định dạng | M | approved | wiz-archive |
| REQ-WIZA-20 | Câu báo giải nén không hứa thời lượng; từ 2 GB trở lên thì nêu kích thước và chữ "lâu" | M | approved | wiz-archive |
| REQ-WIZA-21 | Chữ ở bước wizard dùng cùng ngưỡng kích thước, không nêu số phút | M | approved (phần kiểm ở mức trang còn mở) | wiz-archive |
| REQ-WIZA-22 | Khi giải nén: đồng hồ chạy, số tệp, nút Cancel | M | approved | wiz-archive |
| REQ-WIZA-23 | Không hiện phần trăm hay "almost done" khi không biết thật | M | approved | wiz-archive |
| REQ-WIZA-24 | Tiến độ thật theo byte, dạng "X GB of N GB" | S | approved | wiz-archive |
| REQ-WIZA-30 | Kiểm chỗ trống trước khi ghi: tổng kích thước + biên max(5 %, 500 MB) | M | approved | wiz-archive |
| REQ-WIZA-31 | Cùng quy tắc chỗ trống cho `unpack_into_game`; lỗi không để thư mục dở | M | approved | wiz-archive |
| REQ-WIZA-32 | Không đọc được kích thước: ước bằng 3 lần cỡ archive và nói rõ là ước | M | approved (hệ số 3 là giả thuyết) | wiz-archive |
| REQ-WIZA-33 | Không tin kích thước khai báo; ghi vượt biên thì dừng và xoá staging | M | approved | wiz-archive |
| REQ-WIZA-34 | Đầy đĩa giữa chừng: báo "The disk is full", xoá staging | S | approved | wiz-archive |
| REQ-WIZA-35 | Trường hợp installer: cảnh báo (không chặn) khi chỗ còn lại ít hơn kích thước đã giải nén | S | approved | wiz-archive |
| REQ-WIZA-40 | Staging ẩn `.arc-<id>`, cùng volume với `native/pc/` | M | approved | wiz-archive |
| REQ-WIZA-41 | Huỷ bất kỳ lúc nào; zip/7z dừng trong 5 s, rar dừng giữa hai entry | M | approved | wiz-archive |
| REQ-WIZA-42 | Mọi lỗi đều xoá staging và game dở | M | approved | wiz-archive |
| REQ-WIZA-43 | Lần khởi động sau dọn `.arc-*`, `.iso-*`, `.del-*` còn sót | M | approved | wiz-archive |
| REQ-WIZA-44 | Đóng app giữa lúc giải nén: hỏi xác nhận; không tiếp tục phần dở | S | approved | wiz-archive |
| REQ-WIZA-45 | Archive gốc không bao giờ bị sửa, chuyển hay xoá | M | approved | wiz-archive |
| REQ-WIZA-46 | Màn cuối nêu chỗ để và kích thước archive, nói là xoá được; không có nút xoá | M | approved | wiz-archive |
| REQ-WIZA-50 | zip (deflate, stored, zstd, Zip64), 7z, rar ở cùng mức với import thư viện | M | approved | wiz-archive |
| REQ-WIZA-51 | Archive có mật khẩu: báo chưa hỗ trợ, không hỏi mật khẩu | M | approved | wiz-archive |
| REQ-WIZA-52 | Archive lồng trong archive: báo chưa hỗ trợ | M | approved | wiz-archive |
| REQ-WIZA-53 | Archive chia nhiều phần: báo cần nối lại trước | M | approved | wiz-archive |
| REQ-WIZA-54 | Từ chối tên và liên kết thoát ra ngoài staging | M | approved | wiz-archive |
| REQ-WIZA-55 | Không chạy, không đọc `.bat/.cmd/.url/.lnk/.vbs/.ps1`; không chạy nội dung thư mục Crack/Fix hay redist | M | approved | wiz-archive |
| REQ-WIZA-56 | Hai tên chỉ khác chữ hoa/thường trên volume không phân biệt hoa thường: báo lỗi | M | approved | wiz-archive |
| REQ-WIZA-57 | Khác volume: không lặng lẽ chép; báo, rồi đặt staging cạnh thư viện | M | approved | wiz-archive |
| REQ-WIZA-58 | Game dạng (b) và thư mục cài sẵn: tự cài base runtimes (`corefonts`, `vcrun2015`) | M | approved (giả thuyết chưa chạy thử) | wiz-archive |
| REQ-WIZA-59 | Từ chối archive có hơn 500.000 entry | M | approved | wiz-archive |
| REQ-WIZA-60 | PC-INSTALL.md mô tả luồng archive | M | approved | wiz-archive |
| REQ-WIZA-61 | USAGE.md nói wizard nhận zip/7z/rar | M | approved | wiz-archive |
| REQ-WIZA-62 | REQ-TOR-53 được sửa để trỏ sang SPEC-WIZA | M | approved | wiz-archive |
| REQ-WIZA-70 | Nhánh "game đã có sẵn": kiểm có `.exe` trước khi chép; không có thì báo, không chép | M | approved | wiz-archive |
| REQ-WIZA-71 | Chép xong mà không thấy chương trình: dùng câu báo của nhánh chép, không dùng câu của installer | M | approved | wiz-archive |
| REQ-WIZA-72 | `.msi` không đi vào nhánh chép; `.exe` đứng một mình chỉ được nhận khi qua REQ-WIZA-70 | M | approved | wiz-archive |

Nguồn: docs/01-business-analysis/spec/wiz-archive.md (mục 4)

### 2.3.2 Gỡ game Windows và thư mục bị bỏ lại (SPEC-PC-REMOVE, 17 ID)

| REQ | Nội dung | Ưu tiên | Trạng thái | Spec |
|---|---|---|---|---|
| REQ-RM-01 | Gỡ một game PC thì xoá luôn `native/pc/<id>`, dù game được thêm bằng cách nào | — | draft (phần A đã xây, DEF-012) | pc-game-removal |
| REQ-RM-02 | Không xoá gì trong `native/pc` nếu tệp thư viện chưa bị gỡ; game hệ khác không đụng tới | — | draft | pc-game-removal |
| REQ-RM-03 | Không xoá được thư mục: báo lỗi cho đúng game đó | — | draft | pc-game-removal |
| REQ-RM-04 | Game chưa từng chạy (không có thư mục) gỡ không lỗi | — | draft | pc-game-removal |
| REQ-RM-05 | Hộp xác nhận nêu tên game, nói save trong prefix bị xoá theo; Cancel có focus | — | draft | pc-game-removal |
| REQ-RM-06 | Gỡ nhiều game một lúc: cảnh báo nêu số game Windows trong đó | — | draft | pc-game-removal |
| REQ-RM-07 | Cancel, Esc hay bấm ra ngoài: không làm gì | — | draft | pc-game-removal |
| REQ-RM-08 | Với mọi tên game, chỉ xoá thư mục con trực tiếp của `native/pc` | — | draft | pc-game-removal |
| REQ-LO-01 | Data > Disk space liệt kê thư mục bị bỏ lại, kèm kích thước và nút Clean | — | draft | pc-game-removal |
| REQ-LO-02 | Thư mục còn game trong thư viện trỏ tới thì không bao giờ bị coi là bỏ lại | — | draft | pc-game-removal |
| REQ-LO-03 | Không đọc được hết thư viện: không liệt kê, không cho dọn | — | draft | pc-game-removal |
| REQ-LO-04 | Thư mục đang cài (có tệp `installing`) không bị coi là bỏ lại | — | draft | pc-game-removal |
| REQ-LO-05 | Clean hỏi trước; nêu tên, dung lượng thu hồi, những gì bị xoá | — | draft | pc-game-removal |
| REQ-LO-06 | Clean chỉ nhận thư mục con hợp lệ, không phải link, không đang chạy | — | draft | pc-game-removal |
| REQ-LO-07 | Xoá đệ quy, không đi theo link; báo dung lượng đã thu hồi | — | draft | pc-game-removal |
| REQ-LO-08 | Lỗi báo bằng toast; danh sách được đo lại | — | draft | pc-game-removal |
| REQ-LO-09 | Các dòng engine, template, log vẫn hoạt động như trước | — | draft | pc-game-removal |

Nguồn: docs/01-business-analysis/spec/pc-game-removal.md

### 2.3.3 Cửa sổ game Windows (SPEC-PC-WINDOW, 12 ID)

Phạm vi phụ thuộc CD-014 Q1 (chưa trả lời; giả định an toàn là chỉ GGST).

| REQ | Nội dung | Ưu tiên | Trạng thái | Spec |
|---|---|---|---|---|
| REQ-WIN-01 | Có thanh tiêu đề macOS với ba nút | — | draft | pc-game-window |
| REQ-WIN-02 | Mở ở giữa vùng dùng được của màn hình | — | draft | pc-game-window |
| REQ-WIN-03 | Không tự nhảy vị trí từ khung hình đầu đến lúc đóng | — | draft | pc-game-window |
| REQ-WIN-04 | Kích thước theo cấu hình (GGST 1280x800), hình lấp đầy vùng nội dung | — | draft (vừa màn hình: giả thuyết Q-04) | pc-game-window |
| REQ-WIN-05 | Nút đóng: game thoát, không còn tiến trình Wine sau 10 s | — | draft | pc-game-window |
| REQ-WIN-06 | Thu nhỏ rồi khôi phục: giữ vị trí, kích thước; game vẫn chạy | — | draft | pc-game-window |
| REQ-WIN-07 | Nút zoom: phương án A hoặc B | — | pending (CD-014 Q2) | pc-game-window |
| REQ-WIN-08 | Bàn phím, gamepad và focus dùng được ngay, không cần bấm chuột | — | draft | pc-game-window |
| REQ-WIN-09 | Game ngoài phạm vi giữ nguyên tham số và cửa sổ | — | draft | pc-game-window |
| REQ-WIN-10 | Chọn chế độ qua thiết lập `window` trong profile/recipe; giá trị lạ bị từ chối | — | draft | pc-game-window |
| REQ-WIN-11 | Chỉ áp cho macOS/Wine; Windows và Linux không đổi | — | draft | pc-game-window |
| REQ-WIN-12 | Recipe nằm trong `pc_games.json`; ghi chú trong PC-INSTALL.md sau khi Tester PASS | — | draft (không có tiêu chí dạng bảng) | pc-game-window |

Nguồn: docs/01-business-analysis/spec/pc-game-window.md

### 2.3.4 Ảnh ô game PC (SPEC-PCART, 34 ID)

| REQ | Nội dung | Ưu tiên | Trạng thái | Spec |
|---|---|---|---|---|
| REQ-PCART-01 | Thứ tự ảnh: cover chọn tay, icon exe, art tự sinh | M | approved | pc-tile-art |
| REQ-PCART-02 | Cover chọn tay có hiệu lực ngay, không bao giờ bị thay | M | approved | pc-tile-art |
| REQ-PCART-03 | Không ô nào trống hay hiện ảnh hỏng | M | approved | pc-tile-art |
| REQ-PCART-04 | Ô của các hệ khác giữ nguyên | M | approved | pc-tile-art |
| REQ-PCART-10 | Chỉ đọc exe: không sửa, không chạy | M | approved | pc-tile-art |
| REQ-PCART-11 | Lấy icon lớn nhất có nội dung thật | M | approved | pc-tile-art |
| REQ-PCART-12 | Không có icon hoặc icon hỏng: dùng art tự sinh, không báo lỗi | M | approved | pc-tile-art |
| REQ-PCART-13 | Icon gần như trong suốt hoặc chỉ một màu coi như không có | M | approved (ngưỡng: Q-02 mở) | pc-tile-art |
| REQ-PCART-14 | Icon nhỏ hiển thị sắc nét, giữ tỷ lệ | M | approved | pc-tile-art |
| REQ-PCART-15 | Cắt bớt viền trong suốt thừa | S | approved (giả thuyết Q-03) | pc-tile-art |
| REQ-PCART-16 | Hiện icon của launcher là chấp nhận được, không phải lỗi | M | approved | pc-tile-art |
| REQ-PCART-20 | Trích icon một lần, lưu cache | M | approved | pc-tile-art |
| REQ-PCART-21 | Trích khi cần; riêng game cài qua wizard thì trích trước bước sửa icon Dock | M | approved | pc-tile-art |
| REQ-PCART-22 | Game đã có trong thư viện nhận icon khi ô hiện lần đầu, không làm đứng màn hình | M | approved | pc-tile-art |
| REQ-PCART-23 | Chạy nền, không chạy trên UI thread; một game lỗi không chặn game khác | M | approved | pc-tile-art |
| REQ-PCART-24 | Làm mới cache khi đường dẫn hoặc thời điểm sửa của exe thay đổi | M | approved | pc-tile-art |
| REQ-PCART-25 | Exe tạm vắng: giữ ảnh cache; không có cache thì dùng art tự sinh | M | approved | pc-tile-art |
| REQ-PCART-26 | Gỡ game thì xoá ảnh cache | M | approved | pc-tile-art |
| REQ-PCART-27 | Cache hỏng được tạo lại, không hiện ảnh hỏng | M | approved | pc-tile-art |
| REQ-PCART-28 | Kích thước cache có giới hạn | S | approved (giới hạn: TA) | pc-tile-art |
| REQ-PCART-30 | Art tự sinh: màu hệ, gradient lấy từ tiêu đề, chữ lớn; cùng một bộ nhận diện | M | approved | pc-tile-art |
| REQ-PCART-31 | Tất định: cùng tiêu đề thì cùng art | M | approved | pc-tile-art |
| REQ-PCART-32 | Tiêu đề khác thì art khác | M | approved (tỷ lệ trùng: Q-02) | pc-tile-art |
| REQ-PCART-33 | Art chỉ phụ thuộc tiêu đề và hệ | M | approved | pc-tile-art |
| REQ-PCART-34 | Tiêu đề dài, chữ không Latinh, emoji hiển thị đủ, không bị cắt chữ | M | approved | pc-tile-art |
| REQ-PCART-35 | Không dùng logo hay art của bên thứ ba | M | approved | pc-tile-art |
| REQ-PCART-40 | Tiêu đề có tương phản tối thiểu 4.5:1 | M | approved | pc-tile-art |
| REQ-PCART-41 | Giữ tên truy cập; ảnh chỉ để trang trí | M | approved | pc-tile-art |
| REQ-PCART-42 | Chip Continue/New/Unavailable và khung focus luôn nhìn thấy | M | approved | pc-tile-art |
| REQ-PCART-43 | Ô icon và ô art tự sinh trông cùng một họ | M | approved | pc-tile-art |
| REQ-PCART-44 | Cùng một ảnh ở Library grid, list, detail và thẻ Continue; hero giữ nguyên | M | approved | pc-tile-art |
| REQ-PCART-50 | Shelf vẫn mượt với 1000 game PC | M | approved (ngân sách: Q-07) | pc-tile-art |
| REQ-PCART-51 | Không dữ liệu nào rời khỏi máy | M | approved | pc-tile-art |
| REQ-PCART-52 | Icon chỉ nằm trên máy người dùng, không vào repo | M | approved | pc-tile-art |

Nguồn: docs/01-business-analysis/spec/pc-tile-art.md (mục 4)

### 2.3.5 Tải bằng torrent (SPEC-TOR-39, 71 ID; đã lên kế hoạch, chưa có mã)

ADR-003 đang ở trạng thái Proposed. Các ID 55 đến 59 không được dùng.

| REQ | Nội dung | Ưu tiên | Trạng thái | Spec |
|---|---|---|---|---|
| REQ-TOR-01 | Có công tắc "Torrent download", mặc định tắt | M | review | torrent-download |
| REQ-TOR-02 | Khi tắt: không thấy gì của tính năng ngoài công tắc | M | review | torrent-download |
| REQ-TOR-03 | Khi tắt: không có hoạt động mạng torrent nào | M | review | torrent-download |
| REQ-TOR-04 | Bật lên: hiện tính năng, không tự khởi động gì; hiện thông báo lần đầu | M | review | torrent-download |
| REQ-TOR-05 | Tắt khi đang có mục: các mục tạm dừng, tệp được giữ | M | review (giả thuyết H-03) | torrent-download |
| REQ-TOR-06 | Thêm bằng magnet link hoặc tệp `.torrent` | M | review | torrent-download |
| REQ-TOR-07 | Kiểm định dạng magnet; magnet chỉ có hash v2 thì chưa hỗ trợ | M | review | torrent-download |
| REQ-TOR-08 | Giới hạn và kiểm tệp `.torrent` (tối đa 32 MiB, piece length 16 KiB–32 MiB) | M | review | torrent-download |
| REQ-TOR-09 | Tên tệp trong torrent là dữ liệu không tin cậy; từ chối đường dẫn nguy hiểm | M | review | torrent-download |
| REQ-TOR-10 | Mọi tệp chỉ được ghi trong thư mục riêng của mục | M | review | torrent-download |
| REQ-TOR-11 | Kiểm kích thước khai báo trước khi cấp chỗ | M | review | torrent-download |
| REQ-TOR-12 | Magnet không lấy được info sau 5 phút: báo lỗi, có Retry; trùng hash thì không thêm | M | review | torrent-download |
| REQ-TOR-13 | Mỗi mục hiện tên, kích thước, tiến độ, tốc độ, trạng thái | M | review | torrent-download |
| REQ-TOR-14 | Tiến độ cập nhật ít nhất mỗi giây, app không bị đứng | M | review | torrent-download |
| REQ-TOR-15 | Tạm dừng và tiếp tục từng mục hoặc tất cả | M | review | torrent-download |
| REQ-TOR-16 | Giới hạn số mục tải cùng lúc (giả định là 2); có hàng đợi | M | review (giả thuyết Q-10) | torrent-download |
| REQ-TOR-17 | Danh sách còn nguyên sau khi đóng app hoặc crash; kiểm lại tệp khi tiếp tục | M | review (giả thuyết H-04) | torrent-download |
| REQ-TOR-18 | Gỡ mục: chọn xoá hoặc giữ tệp; mặc định không xoá | M | review | torrent-download |
| REQ-TOR-19 | Mất mạng: tự tải tiếp khi có mạng lại | S | review | torrent-download |
| REQ-TOR-20 | Bản 1 không có giới hạn tốc độ | S | review (giả thuyết H-05) | torrent-download |
| REQ-TOR-21 | Kiểm chỗ trống trên toàn bộ footprint, theo từng volume | M | review (cách chặn: Q-11) | torrent-download |
| REQ-TOR-22 | Ước kích thước sau giải nén, luôn ghi chữ "estimate" | M | review | torrent-download |
| REQ-TOR-23 | Đầy đĩa khi đang tải: tạm dừng, không hỏng dữ liệu | M | review | torrent-download |
| REQ-TOR-24 | Kiểm lại chỗ trống ở mỗi giai đoạn; thiếu thì chuyển "Needs space" | M | review | torrent-download |
| REQ-TOR-25 | Không đọc được chỗ trống thì coi là không đủ | M | review | torrent-download |
| REQ-TOR-26 | Mặc định tải vào `downloads/`; chọn được thư mục khác | M | review | torrent-download |
| REQ-TOR-27 | Disk space liệt kê nhóm Downloads | M | review | torrent-download |
| REQ-TOR-28 | Thư mục đã chọn không còn: báo lỗi, không ghi sang chỗ khác | M | review | torrent-download |
| REQ-TOR-29 | Mỗi torrent có thư mục riêng | M | review | torrent-download |
| REQ-TOR-30 | Công tắc chia sẻ (upload) mặc định tắt | M | review | torrent-download |
| REQ-TOR-31 | Tắt chia sẻ thì không gửi dữ liệu tệp cho ai | M | review | torrent-download |
| REQ-TOR-32 | Bật chia sẻ: seed các mục đã xong; đổi công tắc có hiệu lực trong 5 s | M | review | torrent-download |
| REQ-TOR-33 | Đang seed thì không xoá, không chuyển tệp | M | review | torrent-download |
| REQ-TOR-34 | Không liên hệ tracker nào người dùng không đưa vào | M | review | torrent-download |
| REQ-TOR-35 | Zip/7z chỉ giải nén khi là nội dung Windows | M | review (giả thuyết H-06) | torrent-download |
| REQ-TOR-36 | Rar và ảnh đĩa được giao lại nguyên trạng | M | review | torrent-download |
| REQ-TOR-37 | An toàn đường dẫn khi giải nén (chống zip-slip) | M | review | torrent-download |
| REQ-TOR-38 | Không tạo link; archive chứa link bị từ chối | M | review (giả thuyết H-07) | torrent-download |
| REQ-TOR-39 | Giới hạn chống archive bomb (chỗ trống, tỷ lệ 200, số entry, độ sâu, watchdog 60 s) | M | review | torrent-download |
| REQ-TOR-40 | Chỉ giải nén vào thư mục của mục | M | review | torrent-download |
| REQ-TOR-41 | Archive mã hoá, hỏng hoặc chưa hỗ trợ: thông báo riêng, giữ tệp | M | review | torrent-download |
| REQ-TOR-42 | Đầy đĩa khi giải nén: xoá thư mục giải nén, báo còn thiếu bao nhiêu | M | review | torrent-download |
| REQ-TOR-43 | Bước giải nén không chạy, không mount, không mở gì | M | review | torrent-download |
| REQ-TOR-44 | Phân loại nội dung chỉ dựa trên tên và header | M | review | torrent-download |
| REQ-TOR-45 | Xem sâu hai cấp; bỏ qua tệp phụ | M | review | torrent-download |
| REQ-TOR-46 | Crack, keygen, patch, fix không bao giờ được chọn | M | review | torrent-download |
| REQ-TOR-47 | Không đoán giữa các loại nội dung; hỏi người dùng | M | review | torrent-download |
| REQ-TOR-48 | ROM rõ ràng tự import; mã Windows chờ người dùng bấm | M | review (giả thuyết H-08) | torrent-download |
| REQ-TOR-49 | Bàn giao từ thư mục riêng của từng torrent | M | review | torrent-download |
| REQ-TOR-50 | Thứ chưa hỗ trợ: báo "not supported yet" | M | review | torrent-download |
| REQ-TOR-51 | Bàn giao hay cài lỗi hoặc bị huỷ: giữ tệp đã tải; bước chép có tiến độ và huỷ được | M | review | torrent-download |
| REQ-TOR-52 | Kết quả bàn giao gói trong một dòng, lưu dạng mã | M | review | torrent-download |
| REQ-TOR-53 | Zip/7z chỉ giải nén khi danh sách tệp cho thấy nội dung Windows | M | review | torrent-download |
| REQ-TOR-54 | Designer viết câu chữ thông báo; người dùng duyệt | M | review | torrent-download |
| REQ-TOR-60 | Thông báo lần đầu nêu đủ các sự thật bắt buộc | M | review | torrent-download |
| REQ-TOR-61 | Cờ "đã xem thông báo" còn giữ khi tắt rồi bật lại | M | review | torrent-download |
| REQ-TOR-62 | Cảnh báo trước khi chạy mã Windows lấy từ bản tải | M | review | torrent-download |
| REQ-TOR-63 | Cảnh báo lần nào cũng hiện, dù đã đồng ý Agreement | M | review | torrent-download |
| REQ-TOR-64 | Không có lựa chọn "do not show again" | M | review (giả thuyết H-09) | torrent-download |
| REQ-TOR-65 | Không có gì tự chạy | M | review | torrent-download |
| REQ-TOR-66 | Tệp tải sau khi bàn giao xử lý theo Q-01; chưa trả lời thì giữ | M | review | torrent-download |
| REQ-TOR-67 | Kiểm bản sao trước khi xoá bản tải | S | review | torrent-download |
| REQ-TOR-68 | Báo trước dung lượng cần cho lần Play đầu | S | review | torrent-download |
| REQ-TOR-69 | Bản Windows: không báo "installed" sai; làm theo Q-03 | M | review | torrent-download |
| REQ-TOR-70 | Test tự động không cần mạng | M | review | torrent-download |
| REQ-TOR-71 | Không kèm ROM, BIOS, danh sách tracker hay magnet | M | review | torrent-download |
| REQ-TOR-72 | Giấy phép của phụ thuộc được kiểm và ghi trong ADR | M | review | torrent-download |
| REQ-TOR-73 | Lỗi được nói bằng lời dễ hiểu | M | review | torrent-download |
| REQ-TOR-74 | Chạy như nhau trên ba OS, trừ phần cài bằng Wine | S | review | torrent-download |
| REQ-TOR-75 | Giải nén huỷ được, không để rác; dọn lúc khởi động | M | review | torrent-download |
| REQ-TOR-76 | Cùng giới hạn áp cho import thư viện (Door A) và Play đĩa Windows (Door C) | M | review | torrent-download |

Nguồn: docs/01-business-analysis/spec/torrent-download.md (mục 4)

### 2.3.6 Lọc Home theo hệ (SPEC-UI-40, 29 ID)

| REQ | Nội dung | Ưu tiên | Trạng thái | Spec |
|---|---|---|---|---|
| REQ-UI40-01 | Một nút menu "System: All" hoặc tên hệ; tên truy cập luôn đầy đủ | — | approved | ui-40-home-system-filter |
| REQ-UI40-02 | Menu: All, rồi các hệ đang bật và có game, kèm số game | — | approved | ui-40-home-system-filter |
| REQ-UI40-03 | Mỗi lần chỉ chọn một hệ | — | approved | ui-40-home-system-filter |
| REQ-UI40-04 | Mục đang chọn được đánh dấu không chỉ bằng màu | — | approved | ui-40-home-system-filter |
| REQ-UI40-05 | Mọi danh sách của Home chỉ còn game thuộc hệ đã chọn | — | approved | ui-40-home-system-filter |
| REQ-UI40-06 | Lọc chung với tab | — | approved | ui-40-home-system-filter |
| REQ-UI40-07 | Lọc chung với ô tìm kiếm | — | approved | ui-40-home-system-filter |
| REQ-UI40-08 | Continue là game chơi gần nhất của hệ | — | approved | ui-40-home-system-filter |
| REQ-UI40-09 | Chọn "All" thì mọi thứ như hiện nay | — | approved | ui-40-home-system-filter |
| REQ-UI40-10 | Hero và các khối thông tin theo game đang focus | — | approved | ui-40-home-system-filter |
| REQ-UI40-11 | Bộ tab không phụ thuộc vào hệ đã chọn | — | approved | ui-40-home-system-filter |
| REQ-UI40-12 | Nhớ trong phiên; về All mỗi lần mở app | — | approved | ui-40-home-system-filter |
| REQ-UI40-13 | Không lưu lựa chọn ở bất kỳ đâu | — | approved | ui-40-home-system-filter |
| REQ-UI40-14 | Hệ đã chọn không còn hợp lệ: lặng lẽ về All | — | approved | ui-40-home-system-filter |
| REQ-UI40-15 | Game mới của hệ đã chọn hiện lên shelf | — | approved | ui-40-home-system-filter |
| REQ-UI40-16 | Game bị gỡ: focus chuyển sang game bên cạnh | — | approved | ui-40-home-system-filter |
| REQ-UI40-17 | Trạng thái rỗng có tên hệ, không bao giờ là shelf trống trơn | — | approved | ui-40-home-system-filter |
| REQ-UI40-18 | Màn Welcome giữ nguyên | — | approved | ui-40-home-system-filter |
| REQ-UI40-19 | Ẩn nút khi có ít hơn hai hệ có game | — | approved | ui-40-home-system-filter |
| REQ-UI40-20 | Nút nằm đầu nhóm bên phải của thanh trên | — | approved | ui-40-home-system-filter |
| REQ-UI40-21 | Đổi hệ thì focus vẫn hợp lệ | — | approved | ui-40-home-system-filter |
| REQ-UI40-22 | Dùng được chỉ bằng bàn phím | — | approved | ui-40-home-system-filter |
| REQ-UI40-23 | Dùng được chỉ bằng gamepad | — | approved | ui-40-home-system-filter |
| REQ-UI40-24 | Dùng được bằng chuột | — | approved | ui-40-home-system-filter |
| REQ-UI40-25 | Vai trò ARIA `menu`/`menuitemradio` | — | approved | ui-40-home-system-filter |
| REQ-UI40-26 | Độc lập với bộ lọc ở sidebar của Library | — | approved | ui-40-home-system-filter |
| REQ-UI40-27 | Library không đổi | — | approved | ui-40-home-system-filter |
| REQ-UI40-28 | Không gọi backend hay mạng; mượt với 1000 game | — | approved | ui-40-home-system-filter |
| REQ-UI40-29 | Danh sách test bắt buộc | — | approved | ui-40-home-system-filter |

Nguồn: docs/01-business-analysis/spec/ui-40-home-system-filter.md (mục 3)

### 2.3.7 Bố cục Settings (SPEC-SET-13, 24 ID)

| REQ | Nội dung | Ưu tiên | Trạng thái | Spec |
|---|---|---|---|---|
| REQ-SET-01 | Dải tab Display, Gameplay, Sound, Data, Shortcuts, Help | M | approved | settings-layout |
| REQ-SET-02 | Chỉ render nội dung của tab đang chọn | M | approved | settings-layout |
| REQ-SET-03 | Mỗi thiết lập game nằm ở đúng một tab; không mất dòng nào | M | approved | settings-layout |
| REQ-SET-04 | Độ dài mỗi tab hợp lý ở 1280x800 | M | approved | settings-layout |
| REQ-SET-05 | Dải tab luôn nhìn thấy khi cuộn | M | approved | settings-layout |
| REQ-SET-06 | Ở bề rộng 720 px không tab nào bị cắt | S | approved | settings-layout |
| REQ-SET-07 | Thanh "Applies to" chỉ có ở ba tab game | M | approved | settings-layout |
| REQ-SET-08 | Ba tab game dùng chung một phạm vi | M | approved | settings-layout |
| REQ-SET-09 | Phạm vi một hệ hoặc một game: mỗi tab chỉ hiện các dòng ghi đè được của tab đó | M | approved | settings-layout |
| REQ-SET-10 | "Reset to defaults" chỉ có ở tab game, khi phạm vi là All games | M | approved | settings-layout |
| REQ-SET-11 | Reset chỉ áp cho tab hiện tại | M | approved | settings-layout |
| REQ-SET-12 | Mỗi tab có phụ đề riêng; "Saved" chỉ hiện ở tab game | M | approved | settings-layout |
| REQ-SET-13 | Nhớ tab cuối trong `localStorage` | M | approved | settings-layout |
| REQ-SET-14 | Mở Settings thì hiện tab đã nhớ | M | approved | settings-layout |
| REQ-SET-15 | Dữ liệu dễ tìm: tab Data và mục menu "Data and backup…" | M | approved | settings-layout |
| REQ-SET-16 | Tab Data không phụ thuộc phạm vi | M | approved | settings-layout |
| REQ-SET-17 | Chỉ đo đĩa khi mở tab Data | M | approved | settings-layout |
| REQ-SET-18 | Backup, restore, export, Clean giữ nguyên hành vi | M | approved | settings-layout |
| REQ-SET-19 | Gamepad dùng được, `gamepadNav.js` không đổi | M | approved | settings-layout |
| REQ-SET-20 | ARIA tablist, roving tabindex | M | approved | settings-layout |
| REQ-SET-21 | Chọn tab: focus ở tab, nội dung cuộn về đầu | M | approved | settings-layout |
| REQ-SET-22 | Dùng màu và kiểu chữ có sẵn; tôn trọng reduce motion | S | approved | settings-layout |
| REQ-SET-23 | Cập nhật UI.md và USAGE.md | M | approved | settings-layout |
| REQ-SET-24 | Logic thuần đặt trong `settingsTabs.js`, có test | M | approved | settings-layout |

Nguồn: docs/01-business-analysis/spec/settings-layout.md (mục 3)

### 2.3.8 Spec dùng hệ ID riêng (SRS liệt kê, không tính là REQ)

| Dải ID | Nội dung | Ưu tiên | Trạng thái | Spec |
|---|---|---|---|---|
| UI-09-R1 đến R8, R80 đến R82 | Vào và ra Home; Home là màn mở app; Esc/B về Library | phần lớn M | draft | ui-09-home |
| UI-09-R9 đến R15 | Shelf: một hàng ô, game bị chặn, placeholder, chạy được với 1000+ game, cập nhật khi đổi | M | draft | ui-09-home |
| UI-09-R16 đến R21 | Hành vi focus | M | draft | ui-09-home |
| UI-09-R22 đến R30 | Nền hero: nguồn ảnh, blur, tương phản, không gọi mạng | M | draft | ui-09-home |
| UI-09-R31 đến R40 | Tiêu đề, nút Play/Resume, nút "...", khối thông tin, panel tiến độ | M | draft | ui-09-home |
| UI-09-R41 đến R45 | Thanh trên, đồng hồ | M/S | draft | ui-09-home |
| UI-09-R46 đến R69 | Nhập liệu, reduced motion, hiệu năng, trợ năng, giấy phép, tài liệu | M/S | draft | ui-09-home |
| UI-09-R70 đến R74 | Quy tắc miền (DR-1 đến DR-13): không cắt box art, giá trị cập nhật sau khi game kết thúc, lề an toàn | M | draft | ui-09-home |
| UI-09-R75 đến R79 | Đề xuất P1 đến P5: phản hồi khi khởi chạy, Resume nhanh, trạng thái đang tải, nhớ focus, nhãn Continue/New | S/C | draft | ui-09-home |
| UI-09-R83 đến R89 | Toast báo bản cập nhật: một lần mỗi phiên, không chiếm focus | M/S | draft | ui-09-home |
| DRG1 đến DRG29 | Kéo shelf bằng chuột: ngưỡng 6 px, dính vào ô gần nhất, không có quán tính | M | draft | ui-09-home-shelf-drag |

Theo ghi chú revision 10 của ui-09-home: 89 yêu cầu, gồm 78 M, 10 S, 1 C.

Nguồn: docs/01-business-analysis/spec/ui-09-home.md, docs/01-business-analysis/spec/ui-09-home-shelf-drag.md, docs/01-business-analysis/reports/ba/2026-12-09-ba-UI-31.md, docs/01-business-analysis/reports/ba/2026-12-09-ba-UI-31-update-toast.md, docs/01-business-analysis/reports/ba/2026-12-09-ba-UI-32.md

### 2.3.9 REQ ID có trong spec nhưng SRS không lập chỉ mục (79 ID)

| REQ | Nội dung | Ưu tiên | Trạng thái | Spec |
|---|---|---|---|---|
| REQ-BASE-01 | Ghi nhận verb bị lỗi; lần sau không chạy lại | — | review | base-runtimes-retry |
| REQ-BASE-02 | Lưu đầy đủ log winetricks của từng game | — | review | base-runtimes-retry |
| REQ-BASE-03 | Thử lại bằng tay, cộng một lần tự động mỗi khi đổi engine | — | review | base-runtimes-retry |
| REQ-BASE-04 | Chữ trên thẻ khởi chạy luôn đúng sự thật | — | review | base-runtimes-retry |
| REQ-BASE-05 | Không làm hỏng dữ liệu cũ | — | review | base-runtimes-retry |
| REQ-BASE-06 | Không đổi danh sách game nhận bộ base | — | review | base-runtimes-retry |
| REQ-BASE-07 | App tự cung cấp `cabextract` | — | review | base-runtimes-retry |
| REQ-BASE-08 | Không có được công cụ: nói lý do thật | — | review | base-runtimes-retry |
| REQ-BASE-09 | Bắt buộc kiểm SHA-256 | — | review | base-runtimes-retry |
| REQ-BASE-10 | Không cài gì ở mức toàn hệ thống | — | review | base-runtimes-retry |
| REQ-BASE-11 | Ghi `cabextract` (GPL) vào THIRD-PARTY-NOTICES.md | — | review | base-runtimes-retry |
| REQ-KEYFOCUS-01 | Game PC nhận bàn phím ngay, không cần bấm chuột (macOS 14+) | — | approved | keyfocus |
| REQ-KEYFOCUS-02 | Game Steam cũng vậy | — | approved | keyfocus |
| REQ-KEYFOCUS-03 | vuretro không ở phía trước thì không thay đổi gì | — | approved | keyfocus |
| REQ-KEYFOCUS-04 | macOS dưới 14, Windows, Linux giữ nguyên | — | approved | keyfocus |
| REQ-KEYFOCUS-05 | Chỉ đổi app ở phía trước; không sửa prefix hay thiết lập | — | approved | keyfocus |
| REQ-KEYFOCUS-06 | Không hỏi quyền; không điều khiển app khác | — | approved | keyfocus |
| REQ-KEYFOCUS-07 | Không có gì mới trên màn hình | — | approved | keyfocus |
| REQ-KEYFOCUS-08 | Chạy tự động, không có công tắc | — | approved | keyfocus |
| REQ-KEYFOCUS-09 | Có test tự động cho logic | — | approved | keyfocus |
| REQ-LOCK-01 | Khi app đang bận, mọi lối khởi động game khác bị khoá nhưng vẫn hiện | — | approved | play-lock |
| REQ-LOCK-02 | "Đang mở" áp cho mọi loại game, kể cả game native và demo | — | approved | play-lock |
| REQ-LOCK-03 | Đang khởi động cũng bị khoá | — | approved | play-lock |
| REQ-LOCK-04 | Những thao tác vẫn làm được khi đang bận | — | approved | play-lock |
| REQ-LOCK-05 | Stop không bao giờ bị khoá; mỗi view có đúng một Stop | — | approved | play-lock |
| REQ-LOCK-06 | Game kết thúc hoặc lỗi thì gỡ khoá ngay | — | approved | play-lock |
| REQ-LOCK-07 | Hai lần bấm tranh nhau không làm lộ thuật ngữ backend | — | approved | play-lock |
| REQ-LOCK-08 | Backend vẫn từ chối như cũ | — | approved | play-lock |
| REQ-LOCK-09 | Overview báo game đang mở, kể cả sau khi reload | — | approved | play-lock |
| REQ-LOCK-10 | Không có thiết lập nào | — | approved | play-lock |
| REQ-LOCK-11 | Nút Play chính hiện trạng thái; trên Home là "Stop game" có xác nhận | — | approved | play-lock |
| REQ-LOCK-12 | Bấm Play của chính game đang mở thì không có gì xảy ra | — | approved | play-lock |
| REQ-LOCK-13 | Dòng thứ hai của banner chỉ ghi phím dừng | — | approved | play-lock |
| REQ-LOCK-14 | Giới hạn phạm vi | — | approved (Q-08 giả thuyết) | play-lock |
| REQ-QEXIT-01 | Thoát nhanh = game tự kết thúc trước 15 s | — | approved | pc-quickexit |
| REQ-QEXIT-02 | Người dùng tự dừng thì không tính là thoát nhanh | — | approved | pc-quickexit |
| REQ-QEXIT-03 | Mã thoát chỉ ghi vào log | — | approved | pc-quickexit |
| REQ-QEXIT-04 | Tìm `OnlineFix.dll`/`.ini` nằm cạnh chương trình | — | approved | pc-quickexit |
| REQ-QEXIT-05 | Dấu `[S_API FAIL]` trong log (so khớp tuỳ chọn) | — | approved | pc-quickexit |
| REQ-QEXIT-06 | Launcher chuyển giao sang game không được xử lý riêng | — | approved | pc-quickexit |
| REQ-QEXIT-07 | Một thông báo rõ ràng | — | approved | pc-quickexit |
| REQ-QEXIT-08 | Nêu đường dẫn log | — | approved | pc-quickexit |
| REQ-QEXIT-09 | Thêm một dòng giải thích vào cuối log | — | approved | pc-quickexit |
| REQ-QEXIT-10 | Không hiện output thô | — | approved | pc-quickexit |
| REQ-QEXIT-11 | Thông báo chỉ để biết, không chặn gì | — | approved | pc-quickexit |
| REQ-QEXIT-12 | Không crack, không nguồn tải | — | approved | pc-quickexit |
| REQ-QEXIT-13 | Chỉ áp cho game PC | — | approved | pc-quickexit |
| REQ-QEXIT-14 | Lỗi trước khi game chạy không tính là thoát nhanh | — | approved | pc-quickexit |
| REQ-QEXIT-15 | Ngoài ra không đổi gì; dữ liệu đi kèm `game-exited` | — | approved | pc-quickexit |
| REQ-QEXIT-16 | TROUBLESHOOTING.md có mục mới | — | approved | pc-quickexit |
| REQ-QEXIT-17 | Chỉ dựa vào thời gian để quyết định | — | approved | pc-quickexit |
| REQ-STEAM-01 | Chỉ macOS | — | approved | steam |
| REQ-STEAM-02 | Không đóng gói tệp Steam; chỉ tải installer chính thức | — | approved | steam |
| REQ-STEAM-03 | Không crack, không nguồn tải | — | approved | steam |
| REQ-STEAM-04 | Một thao tác "Set up Steam" làm hết | — | approved | steam |
| REQ-STEAM-05 | Kiểm chỗ trống trước | — | approved (con số: Q-24) | steam |
| REQ-STEAM-06 | Tiến độ nói bằng lời dễ hiểu | — | approved | steam |
| REQ-STEAM-07 | Cài đặt làm lại được | — | approved | steam |
| REQ-STEAM-08 | Chỉ đăng nhập trong cửa sổ của Steam | — | approved | steam |
| REQ-STEAM-09 | Biết Steam đã Ready mà không đọc thông tin đăng nhập | — | approved, hypothesis (Q-14) | steam |
| REQ-STEAM-10 | Mỗi người dùng Mac có một bản Steam dùng chung | — | approved | steam |
| REQ-STEAM-10a | Đăng xuất, đổi tài khoản làm trong Steam | — | approved | steam |
| REQ-STEAM-11 | Tách biệt với Steam for Mac | — | approved | steam |
| REQ-STEAM-12 | Game Steam tự xuất hiện trong thư viện | — | approved, hypothesis (Q-13, Q-21) | steam |
| REQ-STEAM-13 | Remove mở trình gỡ của Steam | — | approved | steam |
| REQ-STEAM-14 | Có lệnh "Open Steam" | — | approved | steam |
| REQ-STEAM-15 | Play chạy game qua Steam | — | approved, hypothesis (Q-10, Q-23) | steam |
| REQ-STEAM-16 | Giờ chơi tính theo game, không theo Steam | — | approved | steam |
| REQ-STEAM-17 | Game Steam là game đang mở duy nhất | — | approved | steam |
| REQ-STEAM-18 | Theo dõi tiến trình game, không theo launcher | — | approved, hypothesis (Q-10) | steam |
| REQ-STEAM-19 | Stop không đăng xuất Steam | — | approved | steam |
| REQ-STEAM-20 | Dùng thẻ thoát nhanh sẵn có | — | approved | steam |
| REQ-STEAM-21 | Lựa chọn tự động giống game PC | — | approved, hypothesis (Q-16, Q-22) | steam |
| REQ-STEAM-22 | Steam tự cập nhật | — | approved | steam |
| REQ-STEAM-23 | Xem được dung lượng Steam chiếm | — | approved | steam |
| REQ-STEAM-24 | Mỗi lỗi một thông báo rõ ràng | — | approved | steam |
| REQ-STEAM-25 | Gỡ Steam bằng một thao tác | — | approved | steam |
| REQ-STEAM-26 | Vòng đời Steam gắn với vuretro | — | approved | steam |
| REQ-STEAM-27 | Cập nhật tài liệu | — | approved | steam |

Nguồn: docs/01-business-analysis/spec/base-runtimes-retry.md, docs/01-business-analysis/spec/keyfocus.md, docs/01-business-analysis/spec/play-lock.md, docs/01-business-analysis/spec/pc-quickexit.md, docs/01-business-analysis/spec/steam.md

### 2.3.10 Năng lực chưa có spec

Các năng lực dưới đây chỉ được mô tả trong USAGE, PC-INSTALL và PLAN, chưa có spec mang REQ ID: chơi console qua core, trình cài core, kiểm và nhập BIOS, save slot và rewind, điều khiển và macro, cheat, quét thư viện và nhận dạng bằng DAT, ảnh bìa console, backup và restore, recipe và game fix, renderer. Chưa có câu trả lời về thứ tự viết spec cho chúng (OQ-03, Q-UC-10).

Nguồn: docs/01-business-analysis/SRS.md (mục 6.6), docs/01-business-analysis/USE-CASES.md (mục 5)

## 2.4 Yêu cầu phi chức năng

Phần lớn NFR chưa có chỉ tiêu bằng số; ô ghi "chưa đặt chỉ tiêu" ở những chỗ đó.

| ID | Yêu cầu | Cách kiểm |
|---|---|---|
| NFR-PERF-01 | Game chạy trong tiến trình runner riêng; UI đọc sự kiện trên thread riêng | Đọc mã; một lần chạy thật |
| NFR-PERF-02 | Audio dùng hàng đợi lock-free, độ trễ có giới hạn; độ trễ: chưa đặt chỉ tiêu | Đọc mã; nghe thử |
| NFR-PERF-03 | Home, bộ lọc hệ và ảnh ô không làm chậm UI; con số do TA đặt | Theo từng spec |
| NFR-PERF-04 | Frame rate của game console và game Wine: chưa đặt chỉ tiêu | Chưa kiểm được (OQ-04) |
| NFR-REL-01 | Core crash thì chỉ mất game đang chạy; UI vẫn sống | Thử với core lỗi hoặc fake core |
| NFR-REL-02 | Ghi save pin mỗi 30 s và khi thoát | Test với fake core |
| NFR-REL-03 | Giải nén và gỡ game không để trạng thái dở dang | Các test trong WIZA, RM, LO |
| NFR-SEC-01 | Không có bí mật trong repo hay trong chỉ dẫn cho agent | Đọc lại commit |
| NFR-SEC-02 | Chạy installer cần người dùng đồng ý một lần cho mỗi máy; quyền vào tệp của người dùng mặc định tắt; Wine không phải sandbox | Đọc mã; test |
| NFR-SEC-03 | Bảo vệ đĩa chỉ được báo, không bao giờ bị vượt qua | Đọc mã |
| NFR-SEC-04 | Core tải qua HTTPS; buildbot không có checksum; mức kiểm mạnh hơn: chưa đặt chỉ tiêu | Đọc mã (OQ-05) |
| NFR-PRIV-01 | Chơi không cần mạng; ảnh bìa online phải tự bật; ảnh ô PC không gửi gì ra ngoài | Đọc mã |
| NFR-PRIV-02 | Torrent ẩn cho đến khi bật; không upload (chưa xây; ADR-003 Proposed) | Test công tắc |
| NFR-USE-01 | Không phải cấu hình tay: tự nhận máy và game; chỉnh tay chỉ để ghi đè | Thử trên máy sạch (chưa chạy) |
| NFR-USE-02 | Toàn bộ UI dùng được chỉ bằng gamepad | Thử với gamepad |
| NFR-USE-03 | Reduced motion và trợ năng cho Home và Settings | Theo tiêu chí của spec |
| NFR-USE-04 | Câu chữ rõ ràng, trung thực | Nhìn màn hình |
| NFR-PORT-01 | Chơi console trên macOS, Ubuntu, Windows; build được trên cả ba | CI (đang tắt); chỉ build trên macOS |
| NFR-PORT-02 | Game Windows qua Wine chỉ trên macOS; bản Windows không dùng Wine | Đọc mã; test trên macOS |
| NFR-PORT-03 | Thư mục dữ liệu theo từng OS; đường dẫn không cứng cho một OS | Test từng nền tảng; mới thử trên macOS |
| NFR-LIC-01 | Không đóng gói ROM, BIOS, Game Porting Toolkit | Kiểm gói và repo |
| NFR-LIC-02 | Không chép mã có giấy phép không tương thích; dùng quy tắc clean-room; ghi nguồn trong `vendor/` | Xem clean-room log và `vendor/` |
| NFR-LIC-03 | Thêm giấy phép UnRAR vào phần notice (đề xuất trong ADR-003, chưa xác nhận) | Kiểm tệp notice |
| NFR-QA-01 | Mọi thay đổi hành vi có spec, test và PASS của Tester trước khi merge | Xem báo cáo của mục |

Một số NFR trong spec mới chưa có trong bảng NFR của SRS: kiểm SHA-256 công cụ tải về và không cài gì toàn hệ thống (REQ-BASE-09, 10); không xử lý thông tin đăng nhập Steam (REQ-STEAM-08); không điều khiển app khác (REQ-KEYFOCUS-06).

Nguồn: docs/01-business-analysis/SRS.md (mục 7), docs/01-business-analysis/spec/base-runtimes-retry.md, docs/01-business-analysis/spec/steam.md, docs/01-business-analysis/spec/keyfocus.md

## 2.5 Danh mục use case

"Built" là từ của user guide, không phải kết quả của Tester.

| ID | Tác nhân | Mục tiêu | Luồng chính (tóm tắt) | Trạng thái |
|---|---|---|---|---|
| UC-01 | Player | Mở app lần đầu và biết phải làm gì | Mở trên Home; thư viện trống thì hiện Welcome (import, thêm game Windows); Library có Try the demo | Built |
| UC-02 | Player | Đưa game vào thư viện, không sửa bản gốc | Thả tệp hoặc thư mục; nhận dạng hệ theo tên thư mục rồi theo đuôi; chép vào `roms/`; cài BIOS tìm thấy | Built |
| UC-03 | Player | Nhập BIOS cho hệ cần | Nhập tệp; nhận dạng bằng MD5; cài vào `system/` | Built |
| UC-04 | Player, app | Có core cần thiết, tải một lần | Tải core khi game cần lần đầu, có hộp tiến độ | Built |
| UC-05 | Player, Second player | Chơi game console | Play; tải core nếu thiếu; runner nạp core, game, save RAM; Esc hỏi rồi thoát; lưu giờ chơi | Built |
| UC-06 | Player | Lưu và nạp trạng thái | F5 lưu, F7 nạp, F6 sang slot sau; 10 slot | Built |
| UC-07 | Player, Second player | Cài đặt bộ điều khiển | Chọn thiết bị cho từng người; gán lại phím; theo phạm vi | Built |
| UC-08 | Player | Tạo và dùng macro | Chọn Combo, Turbo hoặc Sequence; đặt phím kích hoạt; áp toàn cục hoặc theo game | Built |
| UC-09 | Player | Cài game Windows từ installer | Wizard 7 bước: Introduction, Agreement, Advanced, Requirements, Destination, Install and Configure, Summary | Built (chưa chạy thử với installer thật) |
| UC-10 | Player | Thêm game Windows từ archive | Đọc danh sách; kiểm chỗ trống; giải nén vào staging; phân loại; đi tiếp theo UC-09, UC-11 hoặc thêm trực tiếp | Built (Q-UC-02 mở) |
| UC-11 | Player | Thêm game Windows từ ảnh đĩa | `.iso` trong thư mục `pc`; lần Play đầu chép đĩa, áp recipe, chạy chương trình | Built |
| UC-12 | Player | Chơi game Windows | Wine chạy chương trình với engine và renderer đã chọn; áp bản vá; cửa sổ có thanh tiêu đề Mac | Built |
| UC-13 | Player, app | Đổi renderer, engine, bản vá | App tự gợi ý; người dùng ghi đè trong Advanced; lưu vào `profile.json` | Built |
| UC-14 | Player, app | Ô nào cũng có ảnh | Preview cho console; với PC theo thứ tự cover, icon exe, art tự sinh | Built / PCART |
| UC-15 | Player | Tìm game | Shelf, tab, tìm kiếm, lọc theo hệ, sidebar | Built |
| UC-16 | Player | Gỡ game và dọn phần còn sót | Xác nhận có cảnh báo; xoá bản sao và `native/pc/<id>`; Clean thư mục bị bỏ lại | Built |
| UC-17 | Player | Chỉnh thiết lập theo phạm vi | Chọn tab; chọn "Applies to"; đổi giá trị | Built |
| UC-18 | Player | Backup, restore, export | Một tệp `.zip`; restore lưu bản trước khi thay; export CSV | Built |
| UC-19 | Player | Tải bằng torrent | Magnet hoặc `.torrent`; tải; phân loại; giao cho import hoặc wizard | Planned |
| UC-20 | Player, Second player | Netplay | Mở phòng có PIN, kiểm tương thích, gửi trạng thái đầu, rollback | Planned |
| UC-21 | Player | Áp patch | Thêm bản đã vá (IPS, UPS, BPS) cạnh bản gốc | Built |
| UC-22 | Player | Thêm game native | Liệt kê và chạy chương trình riêng (ví dụ bản port Road Rash) | Built |
| UC-23 | Player | Tên chính thức và collection | Đối chiếu DAT; gom game thành collection | Built |

Steam (STEAM-1), khoá Play (PLAY-LOCK-01), thoát nhanh (PC-QUICKEXIT-1), thử lại base runtimes (BASE-RETRY) và focus bàn phím (STEAM-KEYFOCUS-1) chưa có use case.

Nguồn: docs/01-business-analysis/USE-CASES.md (mục 3, 4, 5)

## 2.6 Thuật ngữ

| Thuật ngữ | Nghĩa |
|---|---|
| Accessibility permission | Quyền trợ năng của macOS, cần cho chế độ `zoom` |
| Adapter | Phần cài đặt thật của một port (đĩa, tiến trình, mạng) |
| Agreement | Bước wizard: đồng ý rằng chạy installer là chạy mã lạ; hỏi một lần cho mỗi máy |
| App | Toàn bộ sản phẩm; hoặc vỏ Tauri; hoặc kiểu `App` trong core |
| Applies to | Ô chọn phạm vi chỉnh: All games, một hệ, hoặc một game |
| Archive | Tệp `.zip`, `.7z`, `.rar` |
| Archive job | Lượt giải nén dài, huỷ được, trong staging |
| Backup | Một tệp `.zip` chứa thiết lập và dữ liệu người dùng; không chứa game, BIOS, core |
| BIOS | Firmware mà core cần; người dùng tự nhập |
| Cheats | Mã gian lận lưu theo game |
| cnc-ddraw | Bản thay DirectDraw mã nguồn mở, cho game cửa sổ thường |
| Coin | Credit của máy arcade; mặc định không tự nhét |
| Collection | Nhóm game do người dùng đặt tên |
| Core (libretro core) | Thư viện giả lập của bên thứ ba |
| Core option | Thiết lập do core tự khai báo |
| Cores & BIOS | Màn hình trạng thái và cài đặt core, BIOS |
| Cover | Ảnh của game trong thư viện |
| CRT look, LCD look | Hiệu ứng scanline hoặc lưới điểm ảnh |
| D3DMetal | Lớp dịch Direct3D của Apple; người dùng tự nhập; chỉ chip Apple |
| DAT file | Danh sách No-Intro/Redump dùng để đặt tên chính thức |
| Data directory | Thư mục duy nhất chứa mọi dữ liệu của vuretro |
| Dependency | Thư viện cài vào prefix bằng winetricks |
| Disc image | Bản sao đĩa (`.iso`, `.cue`+`.bin`, `.chd`, `.m3u`) |
| Disc protection | Dấu hiệu kiểm đĩa gốc; chỉ báo, không vượt qua |
| DXMT | Renderer Direct3D 10/11 trên Metal; macOS 14+ |
| DXVK | Renderer Direct3D trên Vulkan/MoltenVK |
| Engine | Một bản build Wine dùng để chạy game |
| Event | Một dòng JSON mà runner gửi về |
| Favorite | Cờ đánh dấu game yêu thích |
| Fix (game fix) | Thiết lập đã biết của một game, ghi một lần |
| Game window | Cửa sổ của game đang chạy |
| Generated tile art | Ảnh ô do app vẽ từ tiêu đề và màu hệ |
| Hardware rendering | Core vẽ bằng OpenGL; hệ 3D mặc định tắt |
| Helper program | Chương trình phụ (uninstaller, redist...), không phải game |
| Hero | Ảnh lớn của game đang focus trên Home |
| Home | Màn hình kiểu console, nơi app mở ra |
| Host access | Cho game thấy tệp người dùng qua `Z:`; mặc định tắt |
| Import | Chép game vào thư viện riêng |
| Installer | `setup.exe` hoặc `.msi`; loại nhận theo chữ ký |
| Launcher (port) | Port để core khởi động tiến trình game |
| libretro | Giao diện giữa frontend và core |
| Library | Bộ sưu tập game; màn Library; crate `vuretro-library` |
| Library entry | Một game trong thư viện (khái niệm, Q-01) |
| Link (ROM folder) | Đọc thư mục tại chỗ, không chép |
| Macro | Một phím làm nhiều việc (Combo, Turbo, Sequence) |
| Main exe | Chương trình mà Play khởi động |
| Mark | Từ ghi trong tệp `ready` báo một bước đã xong |
| Native game | Game là chương trình riêng, không cần core |
| Netplay, room | Chơi qua mạng (kế hoạch) |
| Override (DLL) | Mục `WINEDLLOVERRIDES`; hoặc `overrides.json` |
| Patch | Tệp vá IPS/UPS/BPS |
| `.pcgame` | Tệp JSON đại diện cho game Windows đã cài |
| PC (Windows) system | Hệ `windows`, runtime `wine` |
| Port | Trait mà core dùng để đi ra ngoài |
| Prefix | "Windows riêng" của game; chứa cả save |
| Preview | Ảnh bìa tạo bằng cách chạy thử game |
| Profile (PC profile) | `profile.json`: những gì người dùng chọn cho game |
| Rar feature | Công tắc Cargo `rar` |
| Recipe | Mục trong `pc_games.json` mô tả game đã biết |
| Recipe revision | Số phiên bản của recipe; đổi thì làm lại bước cần |
| Renderer | Thành phần vẽ Direct3D (wined3d, dxvk, dxvk9, dxmt, d3dmetal) |
| ROM | Tệp game; người dùng tự mang |
| Rosetta | Lớp dịch của Apple; Wine trên chip Apple cần nó |
| Runner | Tiến trình riêng chạy một game |
| Runtime (system) | Thứ chạy hệ khi không dùng core; hiện chỉ có `wine` |
| Save RAM | Save pin `.srm` |
| Save state, slot | Ảnh chụp trạng thái game; 10 slot |
| Scale2x | Bộ lọc "pixel mịn" |
| Settings scope | Thứ tự áp: game, hệ, All games |
| Shelf | Hàng ô ngang trên Home |
| Staging | Thư mục làm việc ẩn `native/pc/.arc-<job>/` |
| Stub | Tệp đóng thế driver trong recipe |
| System | Nền tảng game mà vuretro biết |
| Tauri | Framework của vỏ desktop |
| Tile | Ô vuông của game trên shelf |
| Tile art | Ảnh ô PC khi không có cover chọn tay |
| Torrent download | Tính năng đã lên kế hoạch, mặc định ẩn |
| Use case | Một việc core làm được (một method của `App`) |
| Window mode | `frame`, `desktop` hoặc `zoom` |
| Windows version | Phiên bản Windows mà Wine báo cho game |
| Wine | Lớp tương thích; không phải sandbox |
| winetricks | Script cài thư viện Windows vào prefix |
| Wizard | Màn hình từng bước để thêm game Windows |
| `Z:` drive | Wine ánh xạ `/`; bị gỡ nếu host access tắt |

Thuật ngữ có trong spec mới nhưng chưa có trong GLOSSARY: Steam / Steam setup / Steam game / Ready (steam.md); quick exit, run time, ended by itself (pc-quickexit.md); open, starting, busy, locked (play-lock.md); base step, recorded failure, cabextract, app tools folder (base-runtimes-retry.md).

Nguồn: docs/01-business-analysis/GLOSSARY.md (mục 4, 6), docs/01-business-analysis/spec/steam.md, docs/01-business-analysis/spec/pc-quickexit.md, docs/01-business-analysis/spec/play-lock.md, docs/01-business-analysis/spec/base-runtimes-retry.md

## 2.7 Mô hình miền

| Quan hệ | Ghi chú |
|---|---|
| System 1 — 0..* Library entry | Hệ gom các game; mỗi hệ có thể bị tắt |
| System 0..1 — Core | Hệ Windows không dùng core (`runtime: wine`) |
| System — 0..* BIOS | Một số hệ cần BIOS |
| Library entry 1 — 1 GameMeta | Ghi nhớ giờ chơi, lần chơi cuối, yêu thích, tag |
| Library entry — Cover | Với PC theo thứ tự cover, icon exe, art tự sinh |
| Library entry — 0..* Save slot | Chỉ game console; Windows và native không có |
| Library entry — 0..* Collection | Qua `tags` |
| Settings scope — Library entry | All games, hệ, hoặc game; phạm vi gần nhất thắng |
| Library entry (Windows) 1 — 1 PC game folder | `native/pc/<id>/` |
| PC game folder — Prefix, Profile, Recipe (0..1), Fix | Profile ghi đè recipe; fix áp theo tên chương trình |
| Profile — Engine, Renderer, Dependency | Engine và renderer có thể để trống |
| PC game folder ← Installer ← Archive | Folder có thể tạo từ installer; installer có thể nằm trong archive |
| Native game | Danh sách riêng (`native_games`); hiện cạnh thư viện trên Home; không phải library entry |

Hai luồng chuẩn:
- Console: nhập hoặc link, nhận dạng hệ, tạo entry, cài BIOS, có cover. Play: nếu bị chặn thì nêu lý do; nếu chỉ thiếu core thì tải; runner nạp core, game, save RAM; gửi progress mỗi 30 s; khi thoát lưu giờ chơi.
- Windows: wizard (installer, đĩa, archive), Agreement, Advanced, tải Wine, tạo prefix, chạy installer hoặc chép, chọn chương trình, ghi profile, `ready`, entry. Play qua Wine; áp fix một lần; giờ chơi là thời gian sống của tiến trình (gần đúng).

Mô hình miền chưa có: Steam setup (một prefix dùng chung, game khoá theo app ID thay vì đường dẫn) và trạng thái "đang mở/đang khởi động" của PLAY-LOCK.

Nguồn: docs/01-business-analysis/GLOSSARY.md (mục 5), docs/01-business-analysis/spec/steam.md (mục 9)

## 2.8 Quy tắc nghiệp vụ và quy tắc miền

| Nhóm ID | Nội dung chính | Trạng thái | Spec |
|---|---|---|---|
| RULE-WIZA-01 đến 08 | Bốn dạng archive game; nhận installer theo chữ ký; danh sách chương trình phụ và thư mục redist/scene; xếp hạng theo tên rồi theo kích thước; gốc game bỏ qua tệp rời; cách đặt tên | Một phần đã xác nhận; danh sách là giả thuyết cho đến khi có fixture | wiz-archive |
| RULE-WIZA-09 đến 13 | Định dạng hỗ trợ; giấy phép `unrar` (Q-07); archive có mật khẩu; staging cùng volume; APFS clone và rename | Đọc mã / giả thuyết | wiz-archive |
| RULE-WIZA-14 đến 22 (RULE-WINE-AR-01..08) | Ảnh đĩa sang luồng đĩa; không chạy `.bat/.url`; thiếu runtimes; Steam emulator chỉ là gợi ý; trùng hoa thường là lỗi; `.cue` báo "not supported yet" kèm gợi ý console | Đã xác nhận một phần | wiz-archive |
| RULE-PCART-01 đến 06 | Hệ pc không có thumbnails; cấu trúc icon exe; `pe_icon.rs` không có lệnh chỉ đọc; main exe; quy tắc Wine chưa được domain expert kiểm | Đọc mã / giả thuyết (Q-05, Q-10) | pc-tile-art |
| RULE-WINE-T01 đến T11 | Chỉ nhìn tên và header; hai cấp; crack không bao giờ được chọn; rar/iso giao nguyên trạng; không xoá khi đang seed hay đang cài | Đọc / giả thuyết | torrent-download |
| DR-1 đến DR-13 | `last_played` là lần khởi động cuối; giờ chơi của game Windows là gần đúng; game Windows và native không có slot; không cắt box art; lề an toàn 3–5 % | Đọc mã | ui-09-home |
| RULE-WINE-01 đến 11 (quick exit) | OnlineFix cần Steam client; `WINEDEBUG=-all` không giải thích được; mã thoát chỉ là byte thấp; `[S_API FAIL]` cần kênh `seh` | Đã xác nhận một phần (một lần chạy) | pc-quickexit |
| RULE-WINE-07, 09, 11, 12/13, 14, 15, 17, 19, 20, 21 (Steam) | Steam chạy trên Sikarugir 10.0, không chạy trên Staging 11.21; cần Windows 10; cần `DYLD_FALLBACK_LIBRARY_PATH`; không bao giờ dùng Steam emulator | Đã xác nhận một phần; RULE-WINE-14, 19 là giả thuyết | steam |
| RULE-WINE-57, 58; RULE-KF-01, 02 | macOS 14+ chuyển app phía trước theo kiểu hợp tác; mọi tiến trình Wine là `org.winehq.wine`; thời hạn yield không có tài liệu | Tài liệu / đã quan sát | keyfocus |
| DR-LOCK-01 đến 03 | Dừng game Steam thì Steam vẫn chạy; mỗi lúc một game; không nói Dock hiện gì | Tài liệu / quyết định | play-lock |
| Q-06 (base-runtimes-retry) | Trước khi thử lại: dừng wineserver của chính game, chỉ xoá cache của verb đó, không dùng `pkill` | Domain expert đã trả lời; chưa có rule ID | base-runtimes-retry |
| Quy tắc kinh doanh chung | Tự động trước, chỉnh tay chỉ để ghi đè; không đóng gói ROM/BIOS/GPTK; không crack, không nguồn tải; một game mỗi lúc; phạm vi và giá trị mặc định do stakeholder quyết | Quyết định | AGENT.md, các spec |

Nguồn: docs/01-business-analysis/spec/wiz-archive.md (mục 3), docs/01-business-analysis/spec/pc-tile-art.md (mục 3), docs/01-business-analysis/spec/torrent-download.md (mục 5), docs/01-business-analysis/spec/ui-09-home.md (mục 5), docs/01-business-analysis/spec/pc-quickexit.md, docs/01-business-analysis/spec/steam.md (mục 4), docs/01-business-analysis/spec/keyfocus.md (mục 2), docs/01-business-analysis/spec/play-lock.md, docs/01-business-analysis/spec/base-runtimes-retry.md

## Điểm lệch và khoảng trống

Phần này chỉ ghi lại các điểm lệch, không sửa tài liệu nào.

| # | Điểm lệch hoặc khoảng trống | Đường dẫn |
|---|---|---|
| 1 | SRS chỉ lập chỉ mục 7 spec (235 REQ). 79 REQ của 5 spec không có trong SRS: REQ-BASE (11), REQ-KEYFOCUS (9), REQ-LOCK (14), REQ-QEXIT (17), REQ-STEAM (28). base-runtimes-retry cùng ngày với SRS mà vẫn không có trong SRS. | docs/01-business-analysis/SRS.md mục 6; spec/base-runtimes-retry.md, keyfocus.md, play-lock.md, pc-quickexit.md, steam.md |
| 2 | USE-CASES (viết từ "9 specs") không có use case cho Steam, khoá Play, thoát nhanh, thử lại base runtimes, focus bàn phím; tác nhân Steam client không có trong mục 2.1. | docs/01-business-analysis/USE-CASES.md |
| 3 | UC-19 ghi REQ-TOR-01..76, nhưng REQ-TOR-55 đến 59 không tồn tại. | USE-CASES.md mục 3; spec/torrent-download.md |
| 4 | UC-14 ghi PC tile art là "spec in review", nhưng pc-tile-art đã approved từ 2026-12-14. | USE-CASES.md; spec/pc-tile-art.md |
| 5 | GLOSSARY Q-06 (10 slot) và Q-07 (mặc định không nhét xu) đã giải quyết ngày 2026-12-15, nhưng SRS OQ-07, USE-CASES Q-UC-05, Q-UC-06 và quy tắc của UC-05 vẫn ghi là đang mâu thuẫn hoặc đang mở. | SRS.md mục 10; USE-CASES.md UC-05, mục 6; GLOSSARY.md mục 7 |
| 6 | Engine mặc định: GLOSSARY và UC-13 ghi "`default`, Sikarugir Wine 10.0"; steam.md ghi Wine Staging 11.21 là "the app's default engine". | GLOSSARY.md (Engine); USE-CASES.md UC-13; spec/steam.md mục 4 |
| 7 | Phạm vi của `game_fixes.json`: GLOSSARY ghi là fix cho game Windows (chống giật dưới Rosetta); pc-game-window ghi là cho game macOS native, không phải game Wine; REQ-STEAM-21 và UC-13 lại áp nó cho game Wine. | GLOSSARY.md (Fix); spec/pc-game-window.md (REQ-WIN-12); spec/steam.md REQ-STEAM-21 |
| 8 | REQ-WIZA-62 yêu cầu sau khi duyệt, REQ-TOR-53 phải trỏ sang SPEC-WIZA; REQ-TOR-53 hiện không có chữ đó. Mục 2 của wiz-archive dẫn chiếu sai sang "REQ-WIZA-42" thay vì REQ-WIZA-62. | spec/wiz-archive.md mục 2, 4.7; spec/torrent-download.md REQ-TOR-53 |
| 9 | ID quy tắc trùng nhau: RULE-WINE-07..11 mang nghĩa khác nhau trong pc-quickexit và steam (steam.md tự nêu, Q-26). Tiền tố DR- dùng cho DR-1..13 (ui-09-home) và DR-LOCK; pc-game-window định đặt DR-WIN. | spec/pc-quickexit.md; spec/steam.md mục 4; spec/ui-09-home.md mục 5; spec/play-lock.md |
| 10 | `spec/domain-wine.md` chưa tồn tại, dù pc-quickexit, steam (REQ-STEAM-27) và keyfocus đều nói quy tắc sẽ được chuyển vào đó. | spec/pc-quickexit.md; spec/steam.md |
| 11 | `spec/CLEANROOM-LOG.md` không tồn tại, dù AGENT.md và SRS NFR-LIC-02 dẫn tới nó. Mọi spec đều ghi không dùng nguồn bị hạn chế, nên chưa có gì để ghi; tệp này chưa được tạo. | AGENT.md; SRS.md NFR-LIC-02; docs/01-business-analysis/spec/ |
| 12 | Thiếu tiêu chí chấp nhận: REQ-WIN-12 chỉ có tiêu đề và gạch đầu dòng, không có tiêu chí; REQ-WIN-07 đang pending (CD-014 Q2); phạm vi của REQ-WIN phụ thuộc CD-014 Q1 chưa trả lời. | spec/pc-game-window.md |
| 13 | Tiêu chí còn phụ thuộc con số chưa đặt: REQ-PCART-13, 22, 23, 28, 32, 50 (Q-02, Q-06, Q-07 vẫn mở); REQ-WIZA-21 (phần kiểm ở mức trang còn mở); REQ-WIZA-32 (hệ số 3 là giả thuyết); REQ-STEAM-05 (con số Q-24). | spec/pc-tile-art.md; spec/wiz-archive.md; spec/steam.md |
| 14 | Tiêu chí yếu: REQ-RM-01..04 chỉ có "existing tests stay green". Spec do Engineer viết (`author-role: engineer`), vẫn ở draft và chưa được BA hay PM xác nhận như chính spec yêu cầu. | spec/pc-game-removal.md |
| 15 | Ưu tiên M/S/C chỉ có trong WIZA, PCART, TOR, SET, ui-09-home và ui-09-home-shelf-drag. RM, LO, WIN, UI40, BASE, KEYFOCUS, LOCK, QEXIT, STEAM không ghi ưu tiên. | các spec liên quan |
| 16 | Trạng thái chưa hội tụ: ui-09-home và ui-09-home-shelf-drag vẫn ở draft dù USE-CASES ghi "Built"; torrent-download và base-runtimes-retry ở review; pc-game-window và pc-game-removal ở draft. | spec/ui-09-home.md; spec/ui-09-home-shelf-drag.md; USE-CASES.md |
| 17 | Hệ ID không thống nhất: UI-09-R<n> và DRG<n> không phải REQ- (OQ-02 còn mở); REQ-STEAM-10a chen vào trước REQ-STEAM-10; ui-09-home có mục "## 13" đứng trước "## 12". | SRS.md OQ-02; spec/steam.md; spec/ui-09-home.md |
| 18 | Có thể mâu thuẫn, cần TA hoặc domain expert đối chiếu: REQ-WIZA-58 cài base runtimes cho thư mục cài sẵn, trong khi REQ-BASE-06 nhắc "BASE-PREINST: `preinstalled` as `nobase`; today's rule… stay". Tài liệu không nói rõ quy tắc nào đang có hiệu lực. | spec/wiz-archive.md REQ-WIZA-58; spec/base-runtimes-retry.md REQ-BASE-06 |
| 19 | Quy tắc miền chưa có ID: câu trả lời Q-06 của domain expert trong base-runtimes-retry; DR-WIN của pc-game-window chưa được ghi lại. Các quy tắc Wine/macOS trong SRS mục 5 và GLOSSARY chưa được domain expert kiểm lại (OQ-06, GLOSSARY Q-09). | spec/base-runtimes-retry.md; spec/pc-game-window.md Q-06; SRS.md OQ-06 |
| 20 | GLOSSARY thiếu các thuật ngữ của spec mới (Steam setup, Ready, quick exit, busy/locked, base step, cabextract). Mô hình miền chưa có Steam setup (khoá theo app ID) hay trạng thái đang mở. | GLOSSARY.md; mục 2.6 và 2.7 của chương này |
| 21 | NFR của spec mới (kiểm SHA-256 công cụ tải về, không cài toàn hệ thống, không xử lý thông tin đăng nhập, không điều khiển app khác) không có trong bảng NFR của SRS. | SRS.md mục 7; spec/base-runtimes-retry.md; spec/steam.md; spec/keyfocus.md |
| 22 | Mục pc-game-window REQ-WIN-11 dẫn "PC-INSTALL (Wine is for macOS and Linux)", trong khi SRS mục 5 và C-02 ghi Wine trên Linux nằm ngoài phạm vi. | spec/pc-game-window.md; SRS.md mục 5 |

Câu hỏi cho PM (chưa quyết định; người quyết là stakeholder hoặc vai trò được nêu):
- Q-01: Có cập nhật SRS mục 6 và USE-CASES cho 5 spec mới không (điểm 1, 2)? Việc này thuộc BA, khi được giao.
- Q-02: Engine mặc định hiện nay là gì (điểm 6)? Domain expert hoặc TA xác nhận.
- Q-03: `game_fixes.json` áp cho loại game nào (điểm 7)? TA xác nhận.
- Q-04: Có tạo `spec/domain-wine.md` và `spec/CLEANROOM-LOG.md` không, và đánh số lại RULE-WINE (Q-26 của steam.md) không (điểm 9 đến 11)?

Chưa kiểm chứng: số ID được đếm bằng cách đọc và tìm theo mẫu, không dùng chương trình trích xuất. Câu tóm tắt tiếng Việt là bản rút gọn, không thay cho câu gốc. Không đọc mã nguồn và không chạy kiểm thử nào. Chưa xác nhận trạng thái "đã xây" của từng REQ. `scripts/docs-linkcheck.mjs` chưa chạy cho tệp này.

Nguồn: docs/01-business-analysis/SRS.md, docs/01-business-analysis/USE-CASES.md, docs/01-business-analysis/GLOSSARY.md, docs/01-business-analysis/spec/, AGENT.md
