---
id: TRIAL-OPTION-A
status: open
date: 2026-12-28
author-role: pm
language: Vietnamese, an exception to the English rule for documents, because only the user reads and fills in this list
sources: docs/06-governance/decisions/CD-046.md (section 3, part 2); docs/04-wbs/backlog.md (the 18 rows); docs/01-business-analysis/spec/pc-quickexit.md; labels read in ui/src at 63aa192
links: docs/06-governance/reports/pm/2026-12-28-plan-option-a.md, docs/06-governance/reports/pm/2026-12-24-trial-steam-user-round.md
---
Role: pm

# Danh sách thử cho bản hoàn chỉnh trên Mac

**Buổi 1 đã xong. Buổi 2 đến 5 không cần làm riêng nữa** (2026-12-28: "Tự kiểm tra hoặc chạy cho tới khi hoàn thành đi. Xong tôi sẽ tổng duyệt"): phần cần bạn được gộp vào [bản tổng duyệt](final-review-option-a.md). Các bước dưới đây giữ lại để tra cứu; bước nào chưa có kết quả là **chưa thử**.

18 mục, 5 buổi, mỗi buổi 15 phút trở xuống. Mỗi bước chỉ cần trả lời "được" hoặc "lỗi", kèm một câu mô tả nếu lỗi.

Bản dùng cho buổi 1 đến 4: `/Users/vunguyenvu/Projects/myapp/vuretro-builds/2026-12-24-49f0d16/Vuretro.app`

## Buổi 1: nhìn giao diện (khoảng 10 phút, làm hôm nay)
Chuẩn bị: mở app. Không cần mở game.

| # | Bạn làm | Câu hỏi | Mục |
|---|---|---|---|
| 1 | Ở Home, bấm mũi tên trái, phải qua vài game | Khung chọn có đứng yên bên trái không? Cỡ hình có vừa mắt không? | UI-39 |
| 2 | Bấm **System: All**, chọn **PC (Windows)**, rồi chọn lại All | Có chỉ còn game Windows, rồi hiện lại đủ không? | UI-40 |
| 3 | Nhìn các game Windows ở Home và Library (lưới, danh sách, bảng chi tiết) | Mỗi game có hình riêng, dễ nhận ra và không mờ không? | UI-PCART |
| 4 | Mở **Settings**, xem 6 tab, bấm **Data** | Có dễ tìm không? Phần sao lưu và dung lượng có ở Data không? | SET-13 |
| 5 | Bấm **Add games**, chọn **Install a Windows game…**, bấm tới bước có **Choose a file…**, đọc rồi đóng lại | Có hiểu ngay là chọn được file zip, 7z, rar không? | WIZ-PICKER-TEXT |

## Câu hỏi về BlazBlue (không cần chạy lại 17,4 GB)
**Câu để đóng ZIP-ZSTD:** "Ngày 14/12, file BlazBlue-Centralfiction-AnkerGames.zip (17,4 GB) được giải nén bằng chính vuretro, không phải app khác, chạy tới hết không báo lỗi, và game cài từ file đó mở được, đúng không?" Trả lời "đúng" thì ZIP-ZSTD xong phần trên Mac. Phần còn lại của mục này (build thử trên Windows và Linux) xin bỏ qua cho bản Mac.

Hỏi thêm cùng lúc, không nhớ thì nói không nhớ:
- Lúc giải nén, app có ghi dung lượng khoảng 17 GB và nói có thể lâu không? (ZIP-PROGRESS)
- App có báo nhầm là thiếu chỗ trống không? Trường hợp ổ đĩa đầy chưa ai thử; bỏ qua cho bản này được không? (ZIP-SPACE)
- Lần mở BlazBlue đầu tiên, khung "Setting the game up…" có chữ dễ hiểu và không tràn ra ngoài không? (UI-LAUNCHCARD-TEXT)

## Kết quả buổi 1, ngày 2026-12-28
Bạn trả lời **"Đều được"** cho cả 6 câu: 5 bước của buổi 1 và câu để đóng ZIP-ZSTD. Đây là một câu trả lời cho sáu câu hỏi, không có bản ghi nào đi kèm. Bản dùng là bản nhóm đã gửi, bạn không xác nhận riêng.

| Mục | Đạt theo lời bạn | Chưa hỏi hoặc chưa thử | Trạng thái |
|---|---|---|---|
| WIZ-PICKER-TEXT | Hiểu là chọn được file zip, 7z, rar | không | **Xong** |
| UI-39 | Khung chọn đứng yên, cỡ hình vừa mắt | Kéo bằng chuột hoặc trackpad; giao diện sáng; các cỡ cửa sổ khác | còn mở |
| UI-40 | Lọc PC (Windows) rồi về All đúng | Chỉ dùng bàn phím, tay cầm; lọc kèm tìm kiếm | còn mở |
| UI-PCART | Mỗi game Windows có hình riêng, rõ | Dạng danh sách, bảng chi tiết, ô Continue; game mới mở lần đầu | còn mở |
| SET-13 | 6 tab dễ tìm, sao lưu và dung lượng nằm ở Data | Cửa sổ hẹp, nhớ tab, cài đặt riêng từng hệ máy, sao lưu và khôi phục thật, tay cầm | còn mở |
| ZIP-ZSTD | File 17,4 GB giải nén bằng vuretro tới hết, game mở được | Build thử trên Windows và Linux | chờ tổng duyệt |
| ZIP-SPACE | File thật không bị báo nhầm là thiếu chỗ | Ổ đĩa thiếu chỗ thật | còn mở |
| ZIP-PROGRESS | không | App có ghi khoảng 17 GB và nói có thể lâu không | còn mở |
| BASE-RETRY, BASE-CABEXTRACT | BlazBlue mở được | Chơi được; lần mở thứ hai không cài lại | còn mở |

## Buổi 2: Need for Speed Most Wanted 2012 (khoảng 10 phút, làm hôm nay)
Chuẩn bị: **đừng mở Steam**. Nếu macOS hỏi quyền Accessibility cho Vuretro, quyền này chỉ dùng để đưa cửa sổ game ra giữa màn hình; bạn quyết định. Nếu không cho, bỏ qua câu về vị trí ở bước 3.

| # | Bạn làm | Câu hỏi | Mục |
|---|---|---|---|
| 1 | Bấm Play. Khi cửa sổ game hiện ra, **không bấm chuột, không chuyển app** | Có thanh tiêu đề với ba nút ngay không? | GFX-09 |
| 2 | Vẫn không bấm chuột, bấm phím mũi tên hoặc Enter | Game có nhận phím ngay không? | STEAM-KEYFOCUS-1 (nửa đầu) |
| 3 | Thoát game, rồi Play lần nữa | Cửa sổ có ở giữa màn hình không? | POS-10 |

## Buổi 3: BlazBlue Centralfiction và KC Ultimate Masters (khoảng 15 phút, làm hôm nay)
Chuẩn bị: không mở Steam. Trong Options của KC, đừng chọn WINDOW.

| # | Bạn làm | Câu hỏi | Mục |
|---|---|---|---|
| 1 | Play BlazBlue, vào một trận ngắn | Cửa sổ có hiện và chơi được không? | BASE-RETRY, BASE-CABEXTRACT |
| 2 | Thoát, Play BlazBlue lần nữa | Có vào thẳng, không phải chờ cài đặt vài phút không? | BASE-RETRY |
| 3 | Play KC, vào một trận | Hình có đúng, cửa sổ có nằm trên cùng không? Nếu tự tắt sau 8 đến 20 giây thì đó là lỗi đã biết (WIN-45): ghi lại rồi thử lại một lần | WIN-42 |
| 4 | Play KC, rồi thoát bằng menu của game **trong vòng 15 giây**, đừng bấm Stop | Vuretro có hiện thông báo rằng game đã đóng sớm, dễ hiểu và đóng được không? | PC-QUICKEXIT-1 |

## Buổi 4: hai việc cần chuẩn bị (khoảng 15 phút, hôm nay hoặc hôm khác)
| # | Bạn làm | Câu hỏi | Mục |
|---|---|---|---|
| 1 | Mở GUILTY GEAR STRIVE, chọn **Windowed** một lần trong Display options của game | Có ba nút trên thanh tiêu đề không? Tay cầm có dùng được không? Bạn muốn cửa sổ nằm giữa và giữ nguyên cỡ không? | WIN-41 (không thuộc 18 mục, nhưng cần câu trả lời này) |
| 2 | Chỉ làm nếu bạn không nhớ khung cài đặt của BlazBlue: thêm một game Windows nhỏ **chưa từng mở** (thư mục hoặc file zip đã cài sẵn), rồi bấm Play | Khung "Setting the game up…" có chữ dễ hiểu và không tràn không? | UI-LAUNCHCARD-TEXT |

Đừng xóa BlazBlue để thử lại: xóa game là xóa luôn file lưu của game đó.

## Buổi 5: Steam (chờ bản tiếp theo, chia hai lần 15 phút)
Làm bước 3 đến 9 và phần còn lại của bước 10 trong [danh sách thử Steam](2026-12-24-trial-steam-user-round.md). Kết quả ghi ở đó, không ghi lại ở đây. Mục: STEAM-TRAY-1, STEAM-DOCK-2 và nửa còn lại của STEAM-KEYFOCUS-1 (bước 3: game Steam nhận phím ngay, không cần bấm chuột).
- Lần 1: bước 1b, rồi 3 đến 7. Lần 2: bước 8, 9 và 10.
- Bước 9 (một game Windows không phải Steam) có thể dùng lại BlazBlue.

Trước đó, nhóm sẽ nhờ bạn mở Steam **một lần** trên một bản thử (khoảng 5 phút), để biết cửa sổ Steam có kích thước nào.

## Kết quả
| Buổi | Ngày | Bản | Trả lời của bạn |
|---|---|---|---|
| 1 | 2026-12-28 | 49f0d16 | "Đều được" (một câu trả lời chung cho cả 6 câu) |
| Câu hỏi BlazBlue | 2026-12-28 | | Câu để đóng ZIP-ZSTD: "Đều được" (cùng câu trả lời trên). Ba câu hỏi thêm: chưa gửi |
| 2 | | | chưa thử |
| 3 | | | chưa thử |
| 4 | | | chưa thử |
| 5 | | | xem danh sách thử Steam |
