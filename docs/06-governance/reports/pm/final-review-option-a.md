---
id: FINAL-REVIEW-OPTION-A
status: open, filled in while the work goes on
date: 2026-12-28
author-role: pm
language: Vietnamese, an exception to the English rule for documents, because the user reads and answers it
sources: docs/06-governance/decisions/CD-046.md (section 6); docs/06-governance/PENDING-DECISIONS.md; docs/04-wbs/backlog.md; docs/06-governance/reports/pm/2026-12-28-trial-option-a.md; docs/06-governance/reports/pm/2026-12-24-trial-steam-user-round.md
links: docs/06-governance/reports/pm/2026-12-28-plan-option-a.md
---
Role: pm

# Bản tổng duyệt cho bản hoàn chỉnh trên Mac

Bạn viết ngày 2026-12-28: "Tự kiểm tra hoặc chạy cho tới khi hoàn thành đi. Xong tôi sẽ tổng duyệt". File này gom mọi thứ cần bạn xem một lần ở cuối. **Chưa cần làm gì bây giờ**: công việc còn đang chạy, nhóm sẽ báo khi có bản cuối.

Nhóm vẫn hỏi bạn ngay, không chờ tới cuối, về: phát hành, xóa dữ liệu của bạn, thay đổi bảo mật hoặc quyền, tiến trình, tài khoản và thư mục dữ liệu của bạn, điều khiển app khác, và thêm việc ngoài danh sách 37 mục.

## A. Quyết định theo khuyến nghị, chờ tổng duyệt
Bạn **chưa duyệt** các mục này. Nhóm làm theo khuyến nghị để không phải dừng.

| # | Quyết định | Nghĩa là gì | Muốn đổi lại thì sao | Ý bạn |
|---|---|---|---|---|
| 1 | P-32: nếu vuretro bị tắt đột ngột khi Steam đang chạy thiếu bản vá icon, thông báo chỉ hiện ở lần mở Steam sau | Có thể có một lúc Steam hiện hai icon mà app không nói gì | Làm thêm một bước kiểm tra khi app mở lại; cần sửa code | |
| 2 | P-11: chạy lại bài kiểm tra lúc được lúc không của phần giải nén khi máy rảnh, chưa cài thêm công cụ | Nếu không lặp lại, coi là do máy lúc đó quá tải; nguyên nhân thật vẫn chưa biết | Cho phép cài bộ công cụ khác rồi đo lại | |
| 3 | P-25: cửa sổ GUILTY GEAR STRIVE nằm giữa, có thanh tiêu đề, nút xanh không đổi cỡ | Muốn toàn màn hình phải chọn trong game. Bạn cũng phải tự chọn Windowed một lần trong game | Đổi để nút xanh phóng toàn màn hình; cần sửa code và thử lại | |
| 4 | T-02: không thử trường hợp công cụ `cabextract` được tải ngoài app | App tự tải bản của nó, và đã chạy trên máy bạn ngày 2026-12-15 | Thử sau, không phải sửa gì trước | |
| 5 | T-03: không thử trên Mac chip Intel | Chỉ cam kết cho máy của bạn | Cần một máy Mac Intel | |
| 6 | Ổ đĩa đầy khi giải nén: được để "chưa thử" nếu nhóm không giả lập được | App có kiểm tra chỗ trống, nhưng mới chỉ chạy trong bài kiểm tra tự động | Thử trên một ổ gần đầy | |
| 7 | PLAY-LOCK-01: chỉ ghi dữ liệu mới vào tài liệu giao tiếp, không viết bản quyết định kiến trúc riêng | Chỉ ảnh hưởng tài liệu, app không khác gì | Viết thêm một tài liệu ngắn | |
| 8 | ZIP-ZSTD: bỏ qua việc build thử trên Windows và Linux | Bản này chỉ dành cho Mac; chưa biết hai hệ kia có build được không | Bật lại hệ thống build tự động trên GitHub rồi sửa nếu lỗi | |
| 9 | SEC-AUDIT-1.3: app báo cho bạn khi file thư viện hoặc file cài đặt bị hỏng, và khi không lưu được thay đổi | Hai loại thông báo mới, chỉ hiện khi có chuyện. Nếu không báo, bạn chỉ thấy mục yêu thích hoặc cài đặt biến mất mà không biết vì sao | Bỏ thông báo, chỉ ghi vào file log | |
| 10 | SEC-AUDIT-1.3: giữ tối đa 5 bản sao cho mỗi file bị hỏng, bản cũ nhất luôn được giữ | App tạo thư mục `damaged` trong dữ liệu của nó. Bản sao file cài đặt có chứa mật khẩu ScreenScraper nếu bạn đã nhập; mục SEC-AUDIT-1.1 sẽ dọn chỗ này | Đổi số bản sao; chỉ sửa một con số | |
| 11 | PC-HANDOFF-1: thoát game rồi mà còn một chương trình lạ của game chạy ngầm, app chờ tới khi nó gần như không làm gì trong 10 phút, rồi coi như bạn đã chơi xong và **không tắt nó** | Trong lúc chờ, app vẫn ghi "Playing" và chưa mở được game khác, trừ khi bạn bấm Stop. Chương trình đó có thể còn chạy tới khi tự tắt hoặc bạn khởi động lại máy | Chọn cách khác: chờ mãi tới khi bạn bấm Stop, hoặc tắt luôn chương trình đó (có thể mất tiến trình nếu bạn chỉ đang tạm dừng game) | |
| 12 | SEC-AUDIT-1.3: khi app bị mất thông tin về thư mục game đã liên kết (file cài đặt hỏng, thuộc bản mới hơn, hoặc khôi phục bản sao lưu), app cũng không mời dọn game Windows trong đó | File save không bị xóa nhầm. Thư mục thật sự bỏ đi vào lúc đó thì phải tự xóa bằng tay | Mời dọn lại như trước; có thể mất file save nếu bấm nhầm | |
| 13 | SEC-AUDIT-1.3: dấu "giữ lại" trên các thư mục game đó không bao giờ tự mất | Có thể tốn thêm dung lượng | Tự bỏ dấu khi app thấy lại game; rủi ro cao hơn một chút | |
| 14 | SEC-AUDIT-1.3: bản sao của file thuộc bản vuretro mới hơn được đếm riêng, cũng tối đa 5 | Bản sao của file hỏng không bị đẩy ra | Đếm chung trong 5 bản | |
| 15 | SEC-AUDIT-1.3: nếu có thay đổi chưa lưu được, app thử lưu thêm một lần khi bạn đóng app | Giảm khả năng mất thay đổi | Không thử nữa, đóng ngay | |
| 16 | PC-HANDOFF-1: cách đo "gần như không làm gì" ở dòng 11 | **Chưa chốt**, kiến trúc sư chốt sau; PM sẽ ghi con số vào đây | Đổi con số | |
| 17 | DATA-SAFE-SAVES-1: giữ một bản sao trước đó của file save do game tự lưu; không giữ cho các ô save nhanh | Nếu lần lưu mới bị hỏng, vẫn còn bản lúc bạn mở game | Giữ thêm bản sao cho từng ô, tốn thêm dung lượng | |
| 18 | DATA-SAFE-SAVES-1: nếu có file save nhưng app không đọc được, game **không mở** và app báo lý do | Tránh chơi nhiều giờ trên một file save trống rồi mất | Cho mở với save trống và không lưu | |
| 19 | DATA-SAFE-SAVES-1: app ghi file save xuống ổ ngay sau khi game lưu, không chờ lâu | Mất điện thì mất ít hơn | Ghi thưa hơn như trước | |
| 20 | SCAN-UNREADABLE-1: thư mục game đã liên kết mà trống, hoặc không có thư mục `roms`, thì coi là "chưa biết", không mời dọn gì | Rút ổ cứng ngoài ra cũng không bị mời dọn nhầm. Đổi lại có thể tốn thêm dung lượng | Coi là trống thật và mời dọn; có thể mất file save nếu bấm nhầm | |
| 21 | SEC-AUDIT-1.1: file bị hỏng hoặc bị sửa tay có thể vẫn còn mật khẩu ScreenScraper cũ, khi app không chắc chỗ nào là mật khẩu | App ghi vào log và nói sau khi bạn tạo bản sao lưu; không chặn sao lưu hay khôi phục. Đổi mật khẩu trên trang ScreenScraper là cách chắc chắn | Báo ngay khi mở app, hoặc chặn sao lưu | |

PM thêm dòng mới vào đây mỗi khi có quyết định như vậy.

**Tối 2026-12-28** bạn viết: "Tôi duyệt mọi khuyến nghị của bạn trong tối nay. Mục tiêu là làm xong tính năng này xong mai report cho tôi" ([CD-046](../../decisions/CD-046.md), phần 8). Khuyến nghị đưa ra từ lúc đó tới hết tối vẫn được ghi vào bảng trên, với dấu "đã duyệt trước theo lời bạn ngày 2026-12-28", và bạn vẫn đổi lại được. Dòng 1 đến 21 có trước lời này nên chưa mang dấu đó.

### Bạn đã tự quyết định, không cần duyệt lại
- 2026-12-28, "Thôi mời dọn": khi bạn bỏ liên kết thư mục game, app không mời dọn game Windows trong đó nữa ([CD-047](../../decisions/CD-047.md)). Nhóm hiểu là đổi sang thư mục khác cũng vậy; câu hỏi lúc đó không nói rõ điểm này.
- 2026-12-28, "Cho phép": app thôi lưu mật khẩu ScreenScraper và xóa mật khẩu cũ khỏi file của vuretro ([CD-048](../../decisions/CD-048.md)). Bản sao lưu bạn cất ở nơi khác và Time Machine không được dọn; nếu từng nhập mật khẩu, nên đổi nó trên trang ScreenScraper.
- 2026-12-28, "Thêm cả ba": ba việc mới vào danh sách, nên danh sách là 37 mục ([CD-046](../../decisions/CD-046.md), phần 7): lưu file save của game an toàn (DATA-SAFE-SAVES-1); không coi game là đã xóa khi app không đọc được thư mục (SCAN-UNREADABLE-1); khung "Setting the game up…" không bị kẹt khi bấm Play (PANIC-CARD-1).

### Đề nghị thêm vào danh sách, cần bạn chọn
Nhóm **chưa làm** việc này, vì danh sách 37 mục là cố định.

| Việc | Vì sao | Cỡ | Khuyến nghị | Ý bạn |
|---|---|---|---|---|
| SAVE-NAME-CLASH-1: hai game trùng tên file ở hai hệ máy phải có file save riêng | Hiện chúng dùng chung file save và các ô save, nên ghi đè lên nhau và có thể mất save. Thấy khi đọc code, chưa chạy thử | lớn hơn các việc trước: phải chuyển các file save đang có, cần thiết kế riêng | Thêm vào, ưu tiên cao | |

### Việc tìm thấy thêm, không nằm trong danh sách
Đã ghi vào danh sách chờ, nhóm không đề nghị thêm: LIB-UNREADABLE-MSG-1 (báo rõ hơn khi không đọc được thư mục game), CORE-OWN-SAVES-1 (tìm xem bộ giả lập nào tự ghi file save riêng, vì vuretro chưa bảo vệ các file đó), SS-ENV-1, DOC-LEFTBEHIND-1, DATA-SAFE-CONFIG-1, SINGLE-INSTANCE-1, IMPORT-SAVE-1, QUIT-PLAYTIME-1 (thoát vuretro khi đang chơi game Windows thì mất thời gian chơi của lần đó).

## B. Buổi thử cuối, chỉ bạn làm được (khoảng 30 phút, nghỉ giữa chừng được)
**Chưa bước nào được thử trên bản cuối.** Trả lời "được", "lỗi" hoặc "bỏ qua". Bước bỏ qua được ghi là chưa kiểm tra, không ghi là đạt. Đường dẫn của bản cuối: PM điền sau.

**Trước khi mở vuretro (1 phút)**

| # | Bạn làm | Câu hỏi | Mục |
|---|---|---|---|
| 0 | Mở Terminal, chạy `ps -axo pid,lstart,command \| grep -i '[w]inedevice'`. Đừng tự tắt tiến trình nào | Có dòng nào hiện ra không? Nếu có, chép lại cho nhóm. Không có gì cũng là bình thường | DEF-034 |

**Phần 1: game (khoảng 15 phút, chưa mở Steam)**

| # | Bạn làm | Câu hỏi | Mục |
|---|---|---|---|
| 1 | Play Need for Speed Most Wanted 2012, không bấm chuột, không chuyển app, bấm phím mũi tên | Có thanh tiêu đề ngay không? Phím có dùng được ngay không? | GFX-09, STEAM-KEYFOCUS-1 |
| 2 | Thoát, Play lần nữa. Nếu macOS hỏi quyền Accessibility thì bạn tự quyết định; không cho thì bỏ qua câu này | Cửa sổ có ở giữa không? | POS-10 |
| 3 | Play BlazBlue Centralfiction, chơi một trận ngắn, thoát rồi Play lại | Chơi được không? Lần hai có vào thẳng, không cài lại không? | BASE-RETRY, BASE-CABEXTRACT |
| 4 | Play KC Ultimate Masters, xem hình. Mở lại và thoát bằng menu của game trong 15 giây | Hình có đúng không? Có thông báo game đóng sớm không? (Game này có thể tự tắt, lỗi đã biết WIN-45) | WIN-42, PC-QUICKEXIT-1 |
| 5 | Mở GUILTY GEAR STRIVE, chọn Windowed trong game | Có ba nút, nằm giữa không? Tay cầm có dùng được không? | WIN-41 |
| 6 | Ở Home, dùng trackpad và tay cầm lướt qua vài game | Có mượt và chọn đúng không? | UI-39, UI-40, SET-13 |

**Phần 2: Steam (khoảng 15 phút)**

| # | Bạn làm | Câu hỏi | Mục |
|---|---|---|---|
| 7 | Bấm Open Steam **một lần**, chờ cửa sổ | Có thẻ "Opening Steam…" cho tới khi cửa sổ hiện không? Có một icon trong Dock và không có mục Steam trên thanh menu không? | STEAM-STARTING-1, STEAM-TRAY-1 |
| 7a | Mở `~/Library/Application Support/dev.vuvn.vuretro/logs/steam.log`, gửi nhóm các dòng có `before the start of Steam:`, `leftover processes` và `Steam's engine:` | Có `the patched copy` không? Số ms thêm vào: tối đa 20 khi không có chương trình Windows nào chạy, khoảng 1000 khi có tiến trình sót. `ended … leftover processes` chỉ có khi bước 0 thấy tiến trình sót của Steam | DEF-034 |
| 8 | Thu nhỏ Steam rồi bấm icon; nhấn Cmd+H, chờ 5 giây rồi bấm icon; chuyển qua lại app khác 3 lần, thêm 1 lần khi Steam ở Space khác | Icon có luôn còn và Steam có hiện lại không? Cmd+H có ẩn được Steam không? | STEAM-DOCK-2 |
| 9 | Để Steam toàn màn hình 30 giây rồi đóng bằng nút X | Icon có mất sau khoảng 2 giây, không còn Space trống không? | STEAM-DOCK-2 |
| 10 | Play một game Steam từ vuretro, bấm phím ngay, rồi bấm Stop | Chỉ có icon của game không? Phím có dùng được ngay không? | STEAM-KEYFOCUS-1, STEAM-DOCK-2 |
| 11 | Khi Steam đang mở và không có game nào chưa lưu, thoát vuretro bằng Cmd+Q và bấm giờ. Rồi chạy lại lệnh ở bước 0, và tìm `steam` trong Activity Monitor | Thoát có xong trong 35 giây không? Còn tiến trình nào của Steam không? (`winedevice.exe` của một game Windows khác có thể còn) | STEAM-TRAY-1, DEF-034 |
| 11a | Mở lại vuretro, bấm Open Steam rồi bấm thêm lần nữa khi Steam đang mở lên (nếu nút còn bấm được). Xem lại `steam.log` | Có đúng một dòng `Steam's engine:`, và là `the patched copy` không? | DEF-034 |
| 11b | Nếu muốn: thoát vuretro và chờ nó tắt hẳn, mở lại, bấm Open Steam rồi thoát vuretro ngay trong vài giây | Steam có tự hiện lên sau đó không? (không được hiện, và không có thông báo nào) | DEF-034 |
| 12 | Nếu muốn, không tính trong 30 phút: mở cửa hàng, cài một game nhỏ; chơi 5 phút toàn màn hình; chơi một game Direct3D 11 | Có chạy được không? | STEAM-TRAY-1 |

## C. Chưa bao giờ được kiểm tra
Danh sách tính tới 2026-12-28. Nhóm bớt dòng khi có bằng chứng, và ghi rõ bằng chứng nào.
- Mọi bước ở phần B, trên bản cuối.
- **Buổi thử 1** chỉ có một câu trả lời "Đều được" cho sáu câu hỏi, không có bản ghi. Những điểm chưa hỏi: [kết quả buổi 1](2026-12-28-trial-option-a.md).
- Windows, Linux, Mac chip Intel, và một Mac chưa từng cài vuretro. Tất cả chỉ chạy trên một máy.
- Trình đọc màn hình và tay cầm thật trong app.
- Khôi phục bản sao lưu trên dữ liệu thật.
- File save mà một số bộ giả lập tự ghi: chưa biết là những bộ nào, và vuretro chưa bảo vệ chúng.
- Lần mở đầu tiên của một game Windows mới, nhìn tận mắt trên bản này.
- Steam: đăng nhập lại và Big Picture (bạn đã cho bỏ qua), thông báo của Steam hiện lên khi đang chơi, cửa sổ Steam tự cập nhật, bản sửa DEF-034 (phần A đã vào `main` ngày 2026-12-28, mới chạy trong bài kiểm tra tự động) trên một tiến trình Wine sót lại thật và trên Steam thật (hai lần gặp ngày 2026-12-28 đều được dừng bằng tay, theo lời bạn).
- Nguyên nhân KC Ultimate Masters tự tắt (WIN-45, không nằm trong 37 mục).
- Toàn bộ bộ kiểm tra tự động ("test all"): chưa chạy, cần bạn nói.

## D. Câu trả lời của bạn
| Phần | Ngày | Trả lời |
|---|---|---|
| A | | |
| B | | |
| Bản này là hoàn chỉnh cho Mac chưa? | | |
