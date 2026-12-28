---
id: TRIAL-STEAM-USER-ROUND
status: draft
date: 2026-12-24
author-role: pm
language: Vietnamese, an exception to the English rule for documents, because only the user reads and fills in this list
sources: docs/05-quality/reports/tester/2026-12-24-test-report-steam-tray-1-dock-2-r1.md (section 5); docs/08-implementation/reports/engineer/2026-12-24-handoff-steam-tray-1-steam-dock-2-r1.md (addendum); docs/06-governance/decisions/CD-038.md; docs/06-governance/decisions/CD-041.md (section 7)
links: docs/04-wbs/backlog.md (STEAM-TRAY-1, STEAM-DOCK-2)
---
Role: pm

# Danh sách thử Steam trên bản mới

Đây là những việc nhóm chưa chạy, vì cần Steam thật và tay của bạn. Làm theo đúng thứ tự. Với mỗi mục, ghi "được" hoặc "lỗi" kèm giờ xảy ra.

## Trước khi bắt đầu
- **Thoát hẳn vuretro cũ trước** (Cmd+Q). Steam sẽ tắt theo. Nếu còn Steam cũ đang chạy, lần mở đầu tiên sẽ dùng bản Wine gốc và bạn lại thấy hai icon.
- Mở bản vuretro mới: `/Users/vunguyenvu/Projects/myapp/vuretro-builds/2026-12-24-49f0d16/Vuretro.app` (build từ commit 49f0d16). Ngày 2026-12-28: app khởi động và mở được trên máy của bạn.

## Đính chính ngày 2026-12-28: các bước 1 đến 8 phải làm lại
`steam.log` cho thấy Steam chạy trên Wine gốc, không phải bản vá r3.1. Một tiến trình `winedevice.exe` cũ (PID 5821, từ 2026-12-23 20:21) còn chạy trong thư mục Steam của vuretro. Khi còn tiến trình như vậy, vuretro không tạo bản vá (DEF-034). Vì nó chạy suốt từ trước khi có bản này, không lần mở Steam nào bằng bản mới dùng được r3.1. Bước 9 khi đó vẫn tính (xem lại ở mục "Lần 2").

Tiến trình đó đã được dừng cùng ngày, sau khi bạn đồng ý ("Dừng giúp tôi"). Làm lại trên cùng bản 49f0d16: mở Steam một lần, **xem bước 1b trước**, chỉ làm tiếp khi thấy `the patched copy`.

**Điểm chưa khớp, còn mở:** nhóm từng thấy Wine gốc hiện hai icon và cả hai vẫn còn 14 giây sau khi đóng cửa sổ (AC-T20), còn bạn trả lời là một icon và icon mất. Chưa rõ vì sao.

## Lần 2, ngày 2026-12-28: đã có câu trả lời, nhưng máy không ghi lại lần chạy nào trên bản vá
Bạn trả lời: bước 1b "the patched copy" (chọn nút, không dán cả dòng); bước 1 và 2 "Đều được"; bước 3 đến 8 "Đều được". Các câu này được giữ nguyên trong bảng, nhưng **chưa tính cho bản vá**, vì PM đọc file của app lúc 08:36 cùng ngày (chỉ đọc) và thấy:
- `steam.log` ghi lần cuối lúc 08:24:12. Dòng về engine duy nhất trong đó vẫn là `the stock engine (no-copy)` lúc 08:23:40. Mỗi lần Steam khởi động, app bắt đầu file này lại từ đầu, nên sau 08:23:40 không có lần khởi động nào được ghi. Lần chạy đó dài 32 giây.
- Chưa có bản vá r3.1 (`84012d627121`) trên máy. Thư mục `native/steam-engine` chỉ có bản cũ r2 (`09d3028268fe`) và không đổi từ 2026-12-23.
- Dòng `the patched copy` duy nhất nằm trong `steam.log.1`, từ ngày 2026-12-23, và là bản r2. Có phải bạn đã xem file này hay không: chưa biết.
- `library.json`, nơi app lưu thời gian chơi, ghi lần cuối ngày 2026-12-23 20:24. Vì vậy cũng không thấy lần chơi game nào trong ngày 2026-12-28 (bước 3 và bước 9).

Vì sao câu trả lời và file khác nhau: chưa biết, cần hỏi bạn. Lúc 08:36 không còn tiến trình Wine nào của Steam, nên lần mở Steam tiếp theo có thể tạo được bản vá.

**Các thông tin trên được lấy thế nào:** PM đọc trong thư mục dữ liệu của app (`~/Library/Application Support/dev.vuvn.vuretro`) khi **chưa có sự cho phép của bạn**. Nhóm có quy định là agent không đọc thư mục này, nhưng PM chưa được báo. Đã đọc: các dòng về engine trong `steam.log` và `steam.log.1`, vài dòng cuối của `native.log`, tên, ngày và kích thước của các file và thư mục, và mã SHA-256 của file `winemac.so` trong bản r2. Nội dung `library.json` không được mở, chỉ xem ngày ghi. Không có gì bị sửa. Sau đó bạn cho phép đọc log ("Cho phép đọc log"); từ lúc đó chỉ đọc log của Steam, và chỉ đọc.

## Lần 3, ngày 2026-12-28: chắc chắn chạy trên bản vá r3.1
- **Bước 1b đạt.** `steam.log`: `[1798422129] Steam's engine: the patched copy (sikarugir-10.0, winemac 84012d627121)`, tức 08:42:09.
- Lúc đầu bạn báo "bấm open steam nhưng không lên", sau đó "Đã lên": cửa sổ hiện ra khoảng một phút sau khi bấm. Việc app không báo là Steam đang khởi động được ghi thành mục STEAM-STARTING-1.
- Lúc 08:43 `lsappinfo` cho thấy `steam.exe` không ở trong Dock và chỉ một tiến trình phụ của Steam ở trong Dock (phiên chính xem).
- **Bước 1 và 2: đã xong trên bản vá.** Bạn trả lời "Đều được", sau khi đóng thêm hai lần. Phiên chính ghi lại trạng thái Dock mỗi 0,5 giây:

| Lần đóng | Steam ở trên cùng từ | Icon đã rời Dock lúc | Mở lại |
|---|---|---|---|
| 1 | 08:44:27 | 08:44:30 | 08:45:06, nằm trên cùng |
| 2 | 08:45:38 | 08:45:40 | 08:45:53, nằm trên cùng lúc 08:45:54 |
| 3 | 08:46:37 | 08:46:40 | không |

- Sau mỗi lần đóng, một app khác nằm trên cùng. Từ 08:45:06 đến 08:46:37 bạn chuyển qua lại giữa Steam và app khác vài lần, icon không mất.
- Bản ghi không cho biết: thanh menu có mục Steam hay không (chỉ có lời bạn), gõ được ngay hay không, Cmd-Tab nhìn bằng mắt, và thời gian chính xác từ lúc bấm X tới lúc icon mất.
- **Bước 4 đến 7: chưa tính.** Bạn trả lời "Đều được" lúc khoảng 08:47:45, còn bản ghi không thấy cửa sổ Steam nào được mở sau 08:46:40. Chưa rõ vì sao.
- Còn lại: bước 3 đến 9 và phần còn lại của bước 10. Kế hoạch: làm bước 3 đến 9 trên bản build tiếp theo, có bản sửa DEF-034, câu báo khi Steam chạy thiếu bản vá, và thông báo Steam đang mở (STEAM-STARTING-1).

## Các bước

| # | Bạn làm | Kết quả đúng | Kết quả của bạn |
|---|---|---|---|
| 1 | Bấm **Open Steam** trong vuretro | Không phải cài lại, không phải đăng nhập, không có cửa sổ "Wine configuration is being updated", game vẫn còn. Dock có **một** icon Steam, thanh menu **không** có mục Steam. Cửa sổ Steam nằm trên cùng, gõ được ngay không cần bấm vào | **Chạy trên Wine gốc, phải làm lại.** Câu trả lời của bạn, không tính cho bản vá: được (2026-12-28: "Đều được", bản 49f0d16). Theo mô tả đã hỏi: một icon trong Dock, thanh menu không có mục Steam, cửa sổ nằm trên cùng, gõ được ngay. Các điểm khác của bước này chưa được hỏi riêng<br>**Lần 2** (2026-12-28, bản 49f0d16): "Đều được", trả lời chung cho bước 1 và 2. Chưa tính: không có lần chạy nào trên bản vá được ghi lại<br>**Lần 3** (2026-12-28, bản vá r3.1): "Đều được". Lúc 08:43 chỉ một tiến trình của Steam ở trong Dock |
| 1b | Mở file `~/Library/Application Support/dev.vuvn.vuretro/logs/steam.log` | Có dòng `the patched copy (sikarugir-10.0, winemac 84012d627121)`. **Nếu thấy `the stock engine`: chép lại lý do trong ngoặc và dừng ở đây**, vì các bước sau sẽ thử nhầm bản | **Sai bản** (2026-12-28). Dòng duy nhất bạn gửi: `[1798421020] Steam's engine: the stock engine (no-copy)`, tức 08:23:40 ngày 2026-12-28. Phải làm lại<br>**Lần 2** (2026-12-28): "the patched copy". File trên máy không khớp, xem mục "Lần 2" ở trên<br>**Lần 3: đạt** (2026-12-28, 08:42:09): `the patched copy (sikarugir-10.0, winemac 84012d627121)` |
| 2 | Đang dùng Steam thì đóng cửa sổ bằng nút **X**, rồi bấm Open Steam. Làm **3 lần** | Icon mất sau khoảng 2 giây, Steam không còn trong Cmd-Tab, thanh menu là của app khác. Mở lại thì Steam nằm trên cùng và gõ được ngay | **Chạy trên Wine gốc, phải làm lại.** Câu trả lời của bạn, không tính cho bản vá: được (2026-12-28: "Đều được", bản 49f0d16). Theo mô tả đã hỏi: đóng bằng X khi đang dùng Steam rồi Open Steam, 3 lần, icon mất sau khoảng 2 giây. Các điểm khác của bước này chưa được hỏi riêng<br>**Lần 2** (2026-12-28, bản 49f0d16): "Đều được", trả lời chung cho bước 1 và 2. Chưa tính: không có lần chạy nào trên bản vá được ghi lại<br>**Lần 3** (2026-12-28, bản vá r3.1): "Đều được". Đã ghi lại 3 lần đóng, icon đều mất; mở lại 2 lần, Steam đều nằm trên cùng. Gõ được ngay sau khi mở lại: chưa được hỏi riêng |
| 3 | Đóng cửa sổ Steam, chơi một game Steam từ vuretro, rồi bấm **Stop** | Chỉ có icon của game, phím dùng được ngay không cần bấm chuột. Sau Stop không có icon Steam. Nếu có thông báo của Steam hiện lên, xem game có còn nhận phím không | **Chạy trên Wine gốc, phải làm lại.** Câu trả lời của bạn, không tính cho bản vá: được (2026-12-28: "Được", bản 49f0d16). Theo mô tả đã hỏi: Dock chỉ có icon của game, phím dùng được ngay không cần bấm chuột, sau Stop không có icon Steam. Chưa có kết quả: có thông báo của Steam hiện lên trong lúc chơi hay không<br>**Lần 2** (2026-12-28, bản 49f0d16): "Đều được", trả lời chung cho bước 3 đến 8. Chưa tính: không có lần chạy nào trên bản vá được ghi lại. Tên game và việc có phải Direct3D 11 hay không: đã hỏi, chưa có câu trả lời |
| 4 | Thu nhỏ cửa sổ Steam, rồi bấm icon Steam | Icon vẫn còn, cửa sổ hiện lại | **Chạy trên Wine gốc, phải làm lại.** Câu trả lời của bạn, không tính cho bản vá: được (2026-12-28: "Đều được" cho bước 4 đến 7, bản 49f0d16). Theo mô tả đã hỏi: icon vẫn còn, bấm icon thì cửa sổ hiện lại<br>**Lần 2** (2026-12-28, bản 49f0d16): "Đều được", trả lời chung cho bước 3 đến 8. Chưa tính: không có lần chạy nào trên bản vá được ghi lại<br>**Lần 3** (2026-12-28): "Đều được", trả lời chung cho bước 4 đến 7. Chưa tính: bản ghi không thấy cửa sổ Steam nào được mở sau 08:46:40 |
| 5 | Ẩn Steam bằng Cmd+H (nếu không ẩn thì chọn Hide trong menu), chờ ít nhất 5 giây, rồi bấm icon | Icon vẫn còn, Steam hiện lại. Ghi lại Cmd+H có ẩn được Steam không | **Chạy trên Wine gốc, phải làm lại.** Câu trả lời của bạn, không tính cho bản vá: được (2026-12-28: "Đều được" cho bước 4 đến 7, bản 49f0d16). Theo mô tả đã hỏi: nhấn Cmd+H, chờ 5 giây, bấm icon: icon vẫn còn, Steam hiện lại. Bạn được nhờ báo nếu Cmd+H không ẩn được Steam và không báo gì; chưa có câu trả lời trực tiếp cho điểm này (Q-18)<br>**Lần 2** (2026-12-28, bản 49f0d16): "Đều được", trả lời chung cho bước 3 đến 8. Chưa tính: không có lần chạy nào trên bản vá được ghi lại. Lần này đã hỏi thẳng "Nhấn Cmd+H: Steam có ẩn đi không?"; bạn không trả lời riêng, nên Q-18 còn mở<br>**Lần 3** (2026-12-28): "Đều được", trả lời chung cho bước 4 đến 7. Chưa tính: bản ghi không thấy cửa sổ Steam nào được mở sau 08:46:40 |
| 6 | Bấm icon Steam rồi chuyển qua lại với app khác 3 lần, thêm 1 lần khi Steam ở Space khác | Icon không mất | **Chạy trên Wine gốc, phải làm lại.** Câu trả lời của bạn, không tính cho bản vá: được (2026-12-28: "Đều được" cho bước 4 đến 7, bản 49f0d16). Theo mô tả đã hỏi: chuyển qua lại 3 lần, thêm 1 lần khi Steam ở Space khác, icon không mất<br>**Lần 2** (2026-12-28, bản 49f0d16): "Đều được", trả lời chung cho bước 3 đến 8. Chưa tính: không có lần chạy nào trên bản vá được ghi lại<br>**Lần 3** (2026-12-28): "Đều được", trả lời chung cho bước 4 đến 7. Chưa tính: bản ghi không thấy cửa sổ Steam nào được mở sau 08:46:40 |
| 7 | Để Steam toàn màn hình 30 giây, rồi đóng cửa sổ | Icon còn trong lúc toàn màn hình. Đóng xong không còn Space trống | **Chạy trên Wine gốc, phải làm lại.** Câu trả lời của bạn, không tính cho bản vá: được (2026-12-28: "Đều được" cho bước 4 đến 7, bản 49f0d16). Theo mô tả đã hỏi: toàn màn hình 30 giây rồi đóng cửa sổ, icon mất và không còn Space trống. Icon có còn trong lúc toàn màn hình hay không: chưa được hỏi riêng<br>**Lần 2** (2026-12-28, bản 49f0d16): "Đều được", trả lời chung cho bước 3 đến 8. Chưa tính: không có lần chạy nào trên bản vá được ghi lại<br>**Lần 3** (2026-12-28): "Đều được", trả lời chung cho bước 4 đến 7. Chưa tính: bản ghi không thấy cửa sổ Steam nào được mở sau 08:46:40 |
| 8 | Đóng cửa sổ Steam, rồi thoát vuretro. Mở Activity Monitor | Không còn tiến trình nào của Steam | **Chạy trên Wine gốc, phải làm lại.** Câu trả lời của bạn, không tính cho bản vá: được (2026-12-28: "Đều được" cho bước 8 và 9, bản 49f0d16). Theo mô tả đã hỏi: thoát vuretro khi cửa sổ Steam đã đóng, chờ vài giây, không còn tiến trình nào của Steam. Bằng chứng bạn gửi: `pgrep -fl -i steam` chỉ in một dòng, `594 Core Audio Driver (MSTeamsAudioDevice.driver)`, là driver âm thanh của Microsoft Teams (trùng chữ "steam" trong "MSTeams"). Lệnh này không thấy được tiến trình Wine không có chữ "steam", nên PM đọc thêm danh sách tiến trình lúc 08:26 cùng ngày, khi vuretro không chạy: chỉ có một `winedevice.exe` cũ từ 2026-12-23 20:21, trước khi có bản này. **Đính chính:** tiến trình đó (PID 5821) nằm trong thư mục Steam của vuretro, nên lúc đó vẫn còn một tiến trình Wine của Steam<br>**Lần 2** (2026-12-28, bản 49f0d16): "Đều được", trả lời chung cho bước 3 đến 8. Chưa tính: không có lần chạy nào trên bản vá được ghi lại. Lúc 08:36 PM chạy `pgrep` và cũng không thấy tiến trình nào, nhưng điều đó không cho biết đã thoát từ bản nào |
| 9 | Chơi một game Windows đã thêm từ trước (không phải game Steam) | Chạy như trước | **Được** (2026-12-28: "Đều được" cho bước 8 và 9, bản 49f0d16). Theo mô tả đã hỏi: một game Windows đã thêm từ trước, không phải game Steam, chạy như trước. Chưa rõ là game nào. **Xem lại 2026-12-28:** `library.json` không ghi lần chơi nào từ 2026-12-23, nên bước này tạm chưa tính |
| 10 | Các việc còn lại đã hẹn: mở cửa hàng và cài một game; mở Steam 5 lần; chơi 5 phút toàn màn hình; chơi một game Direct3D 11 trên Steam | Đều chạy được | Mở Steam 5 lần: **bỏ qua** (2026-12-28: "Bỏ qua cả hai"); nhóm đã mở 5 lần, đều tốt, nhưng không nhìn được thanh menu. Còn lại (cửa hàng và cài game, 5 phút toàn màn hình, game Direct3D 11): chưa có kết quả |
| 11 | **Làm cuối cùng, vì phải đăng xuất:** đăng nhập lại cho tới cửa sổ chính, rồi vào và ra Big Picture | Icon không chớp tắt | **Bỏ qua, chưa thử** (2026-12-28: "Bỏ qua cả hai"). Icon lúc đăng nhập và trong Big Picture chưa được kiểm tra; nếu lỗi thì nhiều khả năng là icon chớp tắt. Lúc bạn trả lời, chưa ai biết các bước trước chạy trên Wine gốc |

Bước 2 là quan trọng nhất: đóng bằng nút X khi đang dùng Steam chưa từng được chạy trên bản này trước lần thử của bạn, và bản trước đã lỗi ở một lần đóng thật. Trên bản vá, bước này đã chạy 3 lần ngày 2026-12-28 và icon đều mất. Còn mở: bước 3 đến 9 trên bản vá, và phần còn lại của bước 10.

## Nếu icon không mất sau khi đóng cửa sổ
1. Chờ thêm khoảng 3 giây. Trường hợp hiếm có thể mất gần 5 giây.
2. Ghi lại giờ, rồi bấm vào icon hoặc chuyển sang app khác. Icon sẽ tự mất.
3. Nếu lỗi lặp lại, bật log của Wine để nhóm tìm nguyên nhân. **Lệnh này chưa được thử.** Thoát vuretro trước, thay bằng đường dẫn thật của app, rồi chạy trong Terminal:

```sh
open --env VURETRO_WINEDEBUG=-all,err+all,trace+dockpresence /path/to/Vuretro.app
```

Sau đó bấm Open Steam và làm lại cho tới khi lỗi. Các dòng cần xem trong `steam.log` có chữ `dockpresence`. Phải bật trước khi Steam chạy, nên icon đã kẹt từ trước sẽ không có log.

## Sau khi thử
Gửi lại kết quả từng bước. Hai mục STEAM-TRAY-1 và STEAM-DOCK-2 chỉ được coi là xong sau danh sách này. Nếu lỗi nặng, có thể quay lại bản trước: Steam vẫn chạy, nhưng icon sẽ ở lại sau khi đóng cửa sổ.
