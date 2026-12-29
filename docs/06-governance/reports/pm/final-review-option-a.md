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

Bạn viết ngày 2026-12-28: "Tự kiểm tra hoặc chạy cho tới khi hoàn thành đi. Xong tôi sẽ tổng duyệt". File này gom mọi thứ cần bạn xem một lần ở cuối. **Ngày 2026-12-29** công việc tạm dừng một lúc rồi chạy tiếp theo lời bạn ("Làm tiếp cho xong đi"): trong 43 mục (37 mục cũ và 6 mục bạn thêm cùng ngày) có 5 mục xong, 32 mục chờ bạn thử, 6 mục chưa xong. Bạn đã duyệt thứ tự và cho làm tiếp ("Duyệt thứ tự", "Tiếp tục"); khi chạm hạn mức tuần thì phần còn lại chờ tới 2027-01-03 19:10. Bạn có thể thử bản mới nhất (phần B) bất cứ lúc nào.

Nhóm vẫn hỏi bạn ngay, không chờ tới cuối, về: phát hành, xóa dữ liệu của bạn, thay đổi bảo mật hoặc quyền, tiến trình, tài khoản và thư mục dữ liệu của bạn, điều khiển app khác, và thêm việc ngoài danh sách 43 mục.

## A. Quyết định theo khuyến nghị, chờ tổng duyệt
Nhóm làm theo khuyến nghị để không phải dừng. Dòng có **[duyệt trước]** là "đã duyệt trước theo lời bạn ngày 2026-12-28" (giải thích dưới bảng): bạn chưa xem từng dòng và vẫn đổi lại được. Các dòng còn lại bạn **chưa duyệt**.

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
| 10 | **[duyệt trước]** SEC-AUDIT-1.3: giữ tối đa 5 bản sao cho mỗi file bị hỏng, bản cũ nhất luôn được giữ | App tạo thư mục `damaged` trong dữ liệu của nó. Bản sao file cài đặt có chứa mật khẩu ScreenScraper nếu bạn đã nhập; mục SEC-AUDIT-1.1 sẽ dọn chỗ này | Đổi số bản sao; chỉ sửa một con số | |
| 11 | **[duyệt trước]** PC-HANDOFF-1: thoát game rồi mà còn một chương trình của game chạy ngầm và chưa từng làm việc gì, app chờ 10 phút, coi như bạn đã chơi xong và **không tắt nó** | Trong 10 phút đó app vẫn ghi "Playing", trừ khi bạn bấm Stop. Game bạn đã chơi thật thì không bao giờ bị bỏ, dù tạm dừng bao lâu. Chương trình ngầm từng bận một lúc thì vẫn giữ "Playing" tới khi bạn bấm Stop | Chờ mãi tới khi bạn bấm Stop, hoặc tắt luôn chương trình đó (có thể mất tiến trình) | |
| 12 | **[duyệt trước]** SEC-AUDIT-1.3: khi app bị mất thông tin về thư mục game đã liên kết (file cài đặt hỏng, thuộc bản mới hơn, hoặc khôi phục bản sao lưu), app cũng không mời dọn game Windows trong đó | File save không bị xóa nhầm. Thư mục thật sự bỏ đi vào lúc đó thì phải tự xóa bằng tay | Mời dọn lại như trước; có thể mất file save nếu bấm nhầm | |
| 13 | **[duyệt trước]** SEC-AUDIT-1.3: dấu "giữ lại" trên các thư mục game đó không bao giờ tự mất | Có thể tốn thêm dung lượng | Tự bỏ dấu khi app thấy lại game; rủi ro cao hơn một chút | |
| 14 | **[duyệt trước]** SEC-AUDIT-1.3: bản sao của file thuộc bản vuretro mới hơn được đếm riêng, cũng tối đa 5 | Bản sao của file hỏng không bị đẩy ra | Đếm chung trong 5 bản | |
| 15 | SEC-AUDIT-1.3: nếu có thay đổi chưa lưu được, app thử lưu thêm một lần khi bạn đóng app | Giảm khả năng mất thay đổi | Không thử nữa, đóng ngay | |
| 16 | **[duyệt trước]** PC-HANDOFF-1: "chưa từng làm việc gì" ở dòng 11 nghĩa là sau phút đầu tiên, chương trình không có phút nào dùng quá 1% bộ xử lý, và lúc app nhìn thấy lần đầu nó chưa dùng quá 60 giây | Các con số này được chọn, **chưa đo**. Một game rất nhẹ có thể bị coi là đã xong khi vẫn đang chạy: không mất tiến trình, nhưng mất nút Stop và phần thời gian chơi sau đó | Đổi con số | |
| 17 | **[duyệt trước]** DATA-SAFE-SAVES-1: giữ **hai** bản sao trước đó của file save do game tự lưu; không giữ cho các ô save nhanh | Nếu lần lưu mới bị hỏng, vẫn còn hai bản cũ hơn | Giữ ít hơn, hoặc giữ thêm cho từng ô (tốn dung lượng) | |
| 18 | **[duyệt trước]** DATA-SAFE-SAVES-1: nếu có file save nhưng app không đọc được, game **không mở** và app báo lý do | Tránh chơi nhiều giờ trên một file save trống rồi mất | Cho mở với save trống và không lưu | |
| 19 | **[duyệt trước]** DATA-SAFE-SAVES-1: app ghi file save xuống ổ 2 đến 4 giây sau khi game lưu | Mất điện thì mất ít hơn; trước đây tới 30 giây | Ghi thưa hơn như trước | |
| 20 | SCAN-UNREADABLE-1: thư mục game đã liên kết mà trống, hoặc không có thư mục `roms`, thì coi là "chưa biết", không mời dọn gì | Rút ổ cứng ngoài ra cũng không bị mời dọn nhầm. Đổi lại có thể tốn thêm dung lượng | Coi là trống thật và mời dọn; có thể mất file save nếu bấm nhầm | |
| 21 | SEC-AUDIT-1.1: file bị hỏng hoặc bị sửa tay có thể vẫn còn mật khẩu ScreenScraper cũ, khi app không chắc chỗ nào là mật khẩu | App ghi vào log và nói sau khi bạn tạo bản sao lưu; không chặn sao lưu hay khôi phục. Đổi mật khẩu trên trang ScreenScraper là cách chắc chắn | Báo ngay khi mở app, hoặc chặn sao lưu | |
| 22 | **[duyệt trước]** ADR-016: khi bạn bấm Stop, app **yêu cầu** game máy console tự đóng để nó kịp lưu, thay vì tắt ngang. App chỉ tắt hẳn nếu game chưa thoát sau 3 giây, hoặc chưa đóng xong sau 10 giây. Đây là một quyết định kiến trúc | Save của lần chơi đó không mất khi bấm Stop. Game bị treo thì phải chờ 3 giây; bấm Stop lần nữa không nhanh hơn. Hai con số được ước lượng, chưa đo. Trường hợp hiếm: nếu sau 10 giây bộ giả lập vẫn đang ghi lại file save riêng của nó thì cả bản cũ của file đó cũng có thể mất; nhóm chấp nhận điều này và nhờ bạn bấm giờ các hệ máy dùng đĩa ở buổi thử cuối (bước 6c). Đã có trong `main` | Đổi con số, hoặc tắt ngang như trước (mất save của lần chơi với năm bộ giả lập, có Saturn) | |
| 23 | **[duyệt trước]** DATA-SAFE-SAVES-1: game Dreamcast và GameCube không chơi tiếp từ chỗ đang dở nữa, dù đã bật "Carry on where I left off" | Game mở từ save của chính nó. Tránh việc trạng thái cũ mang save cũ trở lại; trên Dreamcast là save của mọi game. Mười ô save nhanh vẫn dùng được | Bật lại; có thể mất save mới hơn | |
| 24 | **[duyệt trước]** DATA-SAFE-SAVES-1: sau khi game bị sập, lần mở sau bắt đầu từ save của game, không phải từ chỗ dở cũ hơn; lưu không được thì báo trên thanh tiêu đề; thoát vuretro thì game console vẫn mở | Không bao giờ quay về một save cũ hơn mà bạn không biết | Đổi từng điểm; cần sửa code | |
| 25 | **[duyệt trước]** DEF-033 và PANIC-CARD-1: ba câu báo khi vuretro gặp lỗi bên trong: "Something went wrong in vuretro while setting the game up. Press Play to try again."; "… while the installer was running. Try running the installer again."; "… while adding the Windows components. Try again." | Khung "Setting the game up…" mất đi và bạn biết phải làm gì. Đã có trong `main` | Đổi câu chữ | |
| 26 | **[duyệt trước]** REN-04: khi đổi renderer, app lấy lại thư viện gốc của Wine từ engine. File lạ trùng tên được cất bên cạnh hoặc để nguyên, không xóa; chỉ ghi vào log, không báo trên màn hình | Game không còn chạy với thư viện lẫn lộn. Game không dùng file lạ đã được cất đi nữa | Để file lạ nguyên chỗ (renderer bạn chọn có thể không chạy), hoặc báo trên màn hình | |
| 27 | **[duyệt trước]** REN-04: nếu không tải được renderer mới, game vẫn mở bằng renderer của Wine, và chỉ log nói điều đó | Game có thể chậm hoặc lỗi hình mà bạn không biết vì sao | Không mở game, hoặc báo trên màn hình | |
| 28 | **[duyệt trước]** **[bạn đã cho phép ngày 2026-12-29, "Cho phép": nút Clean xóa bản cài dở, luôn hỏi trước]** WIZ-ARCHIVE-CRASH: lần cài bị đứt giữa chừng hiện trong Disk space với nút Clean. Không có gì bị xóa nếu bạn không bấm và xác nhận. App không báo lúc mở | Bạn phải tự vào Disk space mới thấy | Báo một lần khi mở app | |
| 29 | **[duyệt trước]** **[bạn đã cho phép ngày 2026-12-29, "Cho phép": nút Clean xóa bản cài dở, luôn hỏi trước]** WIZ-ARCHIVE-CRASH: Clean từ chối khi trình cài đặt còn chạy; không ghi được dấu "đang cài" thì không bắt đầu cài; thư mục có dấu "giữ lại" thì không được mời dọn | Không dọn nhầm thứ đang dùng. Có thể tốn thêm dung lượng | Tắt trình cài đặt rồi dọn luôn sau khi bạn bấm | |
| 30 | **[duyệt trước]** STEAM-STARTING-1: dữ liệu trạng thái Steam có thêm trường thứ tư `seq` (một số tăng dần), ngoài ba trường của ADR-013 mà bạn đã duyệt | Tránh việc thẻ "Opening Steam…" bị mất hoặc thông báo hiện hai lần. Bạn không thấy gì khác | Bỏ đi; lỗi hiếm đó có thể xảy ra | |
| 31 | **[duyệt trước]** STEAM-STARTING-1: nếu máy không cho đọc danh sách cửa sổ, thẻ "Opening Steam…" tự mất sau 60 giây, không phải khoảng 30 giây như đã nói với bạn | Lần mở thật đầu tiên, cửa sổ hiện sau 39 giây, nên 30 giây là quá sớm | Đổi con số | |
| 32 | **[duyệt trước]** STEAM-STARTING-1 (D-04), sau khi thử trang: bấm Open Steam từ thẻ báo lỗi hoặc từ hộp "Sign in to Steam" thì thấy dấu hiệu ngay; hộp đó không nói cửa sổ Steam đã mở khi chưa biết; thẻ không che nút Stop của game đang mở; không nói Steam đang chạy khi nó đã đóng | Bấm Open Steam ở đâu cũng có phản hồi trong 3 giây | Đổi từng điểm | |
| 33 | **[duyệt trước]** SEC-AUDIT-1.3: khôi phục bản sao lưu bị **từ chối**, không đổi gì, khi app không đánh dấu giữ lại được các thư mục game Windows đang có | Không có file save nào bị mời dọn nhầm sau khi khôi phục. Bạn phải sửa quyền của thư mục đó rồi khôi phục lại | Vẫn khôi phục và chỉ cảnh báo; có thể mất file save nếu bấm dọn nhầm | |
| 34 | **[duyệt trước]** SEC-AUDIT-1.3: file thư viện hoặc file cài đặt không có lúc mở app mà xuất hiện sau đó (ví dụ ổ đĩa được cắm lại) thì app **không ghi đè**. Thay đổi của lần chạy đó bị mất | Dữ liệu cũ của bạn còn nguyên. Tạm thời app chưa báo trên màn hình, chỉ ghi vào `logs/data.log` | Ghi đè bằng dữ liệu mới; có thể mất cả thư viện cũ | |
| 35 | **[duyệt trước]** SEC-AUDIT-1.3: thư mục được giữ lại vẫn chiếm tên của game. Cài lại game cùng tên thì app từ chối và nói thư mục cũ nằm ở đâu | File save trong đó không bị đụng tới. Tạm thời phải chọn tên khác; app sẽ không có nút giải phóng tên (dòng 58) | Dùng lại thư mục cũ, hoặc hỏi bạn có xóa không | |
| 36 | **[ngày 2026-12-29, chưa duyệt]** STEAM-1 (REQ-STEAM-27): quy tắc về phạm vi Steam lấy từ báo cáo của chuyên gia Wine ngày 2026-12-21, thay cho file `spec/domain-wine.md` mà bản bạn duyệt có nhắc tới. File đó chưa có và sẽ làm riêng (RULE-WINE-RENUM-1) | Chỉ ảnh hưởng tài liệu, app không khác gì | Làm file đó ngay, trước khi đóng tính năng Steam | |
| 37 | **[ngày 2026-12-29, chưa duyệt]** STEAM-STARTING-1 (R8): khi hết thời gian chờ, nếu Steam đã tắt và chỉ còn tiến trình nền của Wine, app báo Steam **đã đóng**. Nếu lần kiểm tra cuối của app bị lỗi, thẻ "Opening Steam…" mất đi mà **không báo gì** | App không nói Steam đang chạy khi không chắc. Đổi lại, ở trường hợp hiếm thứ hai bạn không được báo lý do | Thêm một câu báo chung; cần sửa code | |
| 38 | **[ngày 2026-12-29, chưa duyệt, chưa làm]** SEC-AUDIT-1.3 bước 2 (REQ-DATA-21): khi bạn liên kết một thư mục game mà app không lưu được cài đặt, nhóm nghiêng về **giữ lại** các game Windows trong đó, không mời dọn | File save không bị xóa nhầm. Đổi lại, một thư mục thật sự bỏ đi lúc đó có thể không còn được mời dọn, phải tự xóa | Mời dọn như bây giờ; có thể mất file save nếu bấm nhầm | |
| 39 | **[ngày 2026-12-29, chưa duyệt]** REN-04, ADR-017 (quyết định kiến trúc, còn ở trạng thái đề xuất): nếu không đổi được renderer của game, app nói điều đó trên thẻ báo **sau khi game đóng**, và chỉ cho đúng game đó | Câu báo luôn đúng và không nhầm game. Nếu bạn thoát vuretro khi đang chơi thì không thấy câu này; log vẫn có | Báo ngay lúc bấm Play; có thể báo nhầm khi hai game cùng được cài đặt | |
| 40 | **[ngày 2026-12-29, chưa duyệt]** DATA-SAFE-SAVES-1 (S15): nếu một bộ giả lập đưa bộ nhớ save ra muộn, sau khi game đã chạy, app **không** nạp save cũ vào nữa. App chỉ ghi save mới khi đã cất được save cũ sang bản sao | Mỗi lần chơi với bộ giả lập như vậy bắt đầu không có save, như trước đây, nhưng save cũ không bị mất. Chưa biết bộ nào như thế | Nạp save muộn; game có thể đã đọc bộ nhớ trống rồi | |
| 41 | **[ngày 2026-12-29, chưa duyệt]** DATA-SAFE-SAVES-1 (S14, S15): bản sao thứ hai luôn giữ save tốt **cũ nhất**. Nếu lúc bộ giả lập như dòng 40 chạy lần đầu mà cả hai bản sao đã tốt, thì save ngay trước đó chỉ được giữ trong **một** lần chơi | Trường hợp rất hiếm; save cũ nhất vẫn còn | Giữ thêm một bản sao thứ ba | |
| 42 | **[ngày 2026-12-29, chưa duyệt]** DATA-SAFE-SAVES-1: giới hạn với tên file game rất dài. Từ 242 chữ: sau khi game bị sập, có thể chơi tiếp từ chỗ cũ hơn, và với bộ giả lập tự ghi file save thì save mới có thể **mất**. Từ 246 chữ: không chơi tiếp từ chỗ dở. Từ 247 chữ: không có bản sao | Tên thường ngắn hơn nhiều; đổi tên file ngắn lại là hết. "Carry on where I left off" mặc định tắt | Sửa thêm (SAVE-LONGNAME-CARRY-1) | |
| 43 | **[ngày 2026-12-29, chưa duyệt]** REN-04: khi không có được **DXVK**, game vẫn mở bằng thư viện của Wine, và app báo trên thẻ sau khi game đóng. Lần cài đầu từ đĩa cũng không bị dừng vì thiếu DXVK nữa. Dòng này **đổi dòng 27**, vốn ghi rằng chỉ log nói điều đó | Bạn biết vì sao hình chậm hoặc lỗi, và vẫn chơi được. App thử lại ở lần Play sau | Không mở game khi thiếu DXVK, hoặc chỉ ghi log như dòng 27 | |
| 44 | **[ngày 2026-12-29, chưa duyệt]** REN-04: khi không có được **DXMT** hoặc **D3DMetal**, bấm Play thì game **không mở** và app nói lý do | Game đã chọn hai renderer này không chạy đúng nếu thiếu chúng | Mở bằng thư viện của Wine rồi báo, như với DXVK | |
| 45 | **[ngày 2026-12-29, chưa duyệt]** REN-04: nếu chỗ của một thư viện là một liên kết hoặc thư mục, app để nguyên và chỉ báo **một lần**, ở lần đổi renderer đó | Không đụng vào thứ bạn tự đặt, không báo lặp lại mỗi lần Play. Game có thể chạy không đúng | Báo ở mọi lần Play | |
| 46 | **[ngày 2026-12-29, chưa duyệt]** SCAN-UNREADABLE-1 (nói rõ thêm dòng 20): nếu bạn chỉ liên kết một thư mục và chưa từng thêm hoặc cài game nào vào vuretro, thì Disk space không mời dọn thư mục game nào | App chưa có thư mục `roms` nên không chắc đã thấy hết game. Chỉ tốn dung lượng, không mất save, và ít người gặp | Coi như không có game riêng và vẫn mời dọn | |
| 47 | **[ngày 2026-12-29, chưa duyệt]** SCAN-UNREADABLE-1, giới hạn: ổ rời đã rút mà thư mục gắn ổ còn một file thường, thì game trên ổ đó vẫn trông như đã xóa và có thể được mời dọn | App không phân biệt được với một thư mục bình thường. Clean vẫn hỏi lại trước khi xóa | Nhớ ổ nào chứa game và không mời dọn khi thiếu ổ (tốn thêm công) | |
| 48 | **[ngày 2026-12-29, chưa duyệt]** PC-HANDOFF-1 (con số thật của dòng 11 và 16): một chương trình còn sót mà không làm gì thì được bỏ qua sau khoảng **11 phút** kể từ khi trình khởi động của game đóng, hoặc khoảng **10 phút** sau khi game đóng. "Playing" tắt, và chương trình đó **không bị tắt** | Bạn không phải bấm Stop vì một chương trình quên đóng | Đổi con số, hoặc chờ mãi tới khi bấm Stop | |
| 49 | **[ngày 2026-12-29, chưa duyệt]** PC-HANDOFF-1: chương trình từng hiện cửa sổ thì **không bao giờ** bị bỏ qua. Khi app không chắc, "Playing" vẫn bật và bạn bấm Stop để kết thúc | Không bao giờ nhầm một game đang chờ bạn là đã xong. Đôi khi phải bấm Stop bằng tay | Bỏ qua sau một thời gian dài; có thể mất nút Stop của game đang chạy | |
| 50 | **[ngày 2026-12-29, chưa duyệt]** PC-HANDOFF-1, giới hạn (R8): các con số 1%, 60 giây, 10 phút được chọn, chưa đo. Một game dùng dưới 1% bộ xử lý ở mọi phút, và không lần nào app nhìn thấy cửa sổ của nó (khoảng mười một lần nhìn), vẫn có thể bị coi là đã xong | Rất hiếm. Game chạy tiếp, không mất gì; chỉ mất nút Stop và thời gian chơi từ lúc đó | Đo với game thật rồi chỉnh | |
| 51 | **[ngày 2026-12-29, chưa duyệt]** PLAY-LOCK-01: khi một game **đang mở lên**, bấm Play game khác thì hiện một câu riêng: "A is still starting. Only one game can be open." | Nói đúng lý do, thay vì nói game đã mở | Dùng chung một câu với lúc game đã mở | |
| 52 | **[ngày 2026-12-29, chưa duyệt]** PLAY-LOCK-01: khi bạn bấm Play mà game Windows còn đang được cài đặt lần đầu (có thể vài phút), các game khác cũng bị khóa, kể cả sau khi trang của app tải lại | Không mở nhầm hai game. Trong lúc đó không có nút hủy | Chỉ khóa khi game đã mở | |
| 53 | **[ngày 2026-12-29, chưa duyệt]** PLAY-LOCK-01, giới hạn: nếu trang của app tải lại đúng lúc đang tải bộ giả lập cho game A, các game khác chưa bị khóa tới khi A mở | Rất hiếm. Nếu bạn mở game B lúc đó thì B chạy, còn A không mở và không có thông báo | Cho app nhớ cả lúc đang tải (thêm việc) | |
| 54 | **[ngày 2026-12-29, chưa duyệt]** PLAY-LOCK-01, giới hạn: với game Windows có trình khởi động riêng, sau khi bấm Stop các game khác còn khóa thêm khoảng 3 giây | App chờ phần còn lại của game tắt hẳn rồi mới mở khóa | Mở khóa ngay khi bấm Stop; có thể có hai game cùng chạy trong chốc lát | |
| 55 | **[ngày 2026-12-29, chưa duyệt]** RAISE-WRONG-WINE-1: khi app không chắc cửa sổ nào là của game vừa mở, app **không đưa cửa sổ nào lên trước**. Game vẫn chạy nhưng có thể nằm sau vuretro; chỉ log và hướng dẫn nói điều này, màn hình không báo gì | Không bao giờ đưa nhầm Steam hay game khác lên. Nếu gặp, bấm icon của game trong Dock | Đưa cửa sổ có vẻ đúng nhất lên (có thể lại là Steam), hoặc hiện thông báo trên màn hình | |
| 56 | **[ngày 2026-12-29, chưa duyệt, chưa làm]** SEC-AUDIT-1.3 bước 2, ADR-014 (quyết định kiến trúc, còn ở trạng thái đề xuất): app gửi cho màn hình **một trạng thái chung** về file hỏng và thay đổi chưa lưu. Nhóm làm theo đề xuất này trước khi bạn duyệt | Bạn không thấy khác biệt; đây là cách làm bên trong để không sót thông báo nào | Chọn cách khác thì phải làm lại phần này | |
| 57 | **[ngày 2026-12-29, chưa duyệt, đã làm]** WIZ-ARCHIVE: khi bạn thoát vuretro lúc đang giải nén, hộp hỏi lại vẫn là **hộp của macOS**, không phải hộp riêng của app như bản thiết kế bạn đã duyệt | Hộp vẫn trả lời được cả khi màn hình của app bị treo. Đổi lại, trông không giống các hộp khác | Làm hộp riêng: khoảng 40 phút và một lần kiểm tra | |
| 58 | **[ngày 2026-12-29, chưa duyệt, chưa làm]** SEC-AUDIT-1.3 (nói tiếp dòng 35): app **không có nút xóa** thư mục game được giữ lại | Không ai xóa nhầm file save. Muốn dùng lại tên đó thì phải tự xóa thư mục bằng tay | Thêm nút xóa, có hỏi lại; cần bạn đồng ý trước | |
| 59 | **[ngày 2026-12-29, chưa duyệt, chưa làm]** SEC-AUDIT-1.3, thiết kế: hình dáng và câu chữ của thẻ báo file hỏng và thay đổi chưa lưu (nhóm sẽ gửi hình khi phần này vào `main`) | Một thẻ, cùng chỗ với thẻ báo game tự tắt; nút duy nhất ngoài X là "Show in folder" | Đổi câu chữ hoặc hình dáng | |
| 60 | **[ngày 2026-12-29, chưa duyệt, chưa làm]** SEC-AUDIT-1.3, thiết kế: thẻ đó ở lại tới khi bạn đóng, kể cả khi đang mở game. Riêng thẻ "chưa lưu" tự mất khi đã lưu được | Không bỏ lỡ, vì chuyện file hỏng chỉ được báo một lần | Tự mất sau vài giây | |
| 61 | **[ngày 2026-12-29, chưa duyệt, chưa làm]** SEC-AUDIT-1.3, thiết kế: khi lưu lại được, app báo "Your changes are saved now." | Bạn biết chắc đã lưu | Thẻ chỉ mất đi, không nói gì | |
| 62 | **[ngày 2026-12-29, chưa duyệt, chưa làm]** SEC-AUDIT-1.3, thiết kế: "chưa lưu" được báo **trước** "game tự tắt ngay sau khi mở" | Ổ đĩa đầy có thể chính là lý do game tắt | Đổi thứ tự | |
| 63 | **[ngày 2026-12-29, chưa duyệt, chưa làm]** SEC-AUDIT-1.3, thiết kế: file không mở được, hoặc nằm trên ổ chưa cắm, thì báo lúc mở app, và **báo thêm một lần** ở lần lưu bị từ chối đầu tiên sau khi bạn đóng thẻ | App không giấu bạn việc thay đổi mới không được giữ. Đổi lại, bạn thấy thêm một thẻ | Chỉ báo lúc mở app | |
| 64 | **[ngày 2026-12-29, chưa duyệt, chưa làm]** (Riêng việc nút Clean xóa bản cài dở sau khi hỏi: bạn đã cho phép, "Cho phép". Từng câu chữ và phần SEC-AUDIT-1.1 thì chưa duyệt.) WIZ-ARCHIVE-CRASH và SEC-AUDIT-1.1, thiết kế: câu chữ cho lần cài bị dở trong Disk space, và cho việc app không lưu mật khẩu ScreenScraper nữa | Chỉ là câu chữ, không có màn hình mới. App không hỏi mật khẩu lúc mở; bạn nhập lại ở Cores & BIOS khi cần | Đổi câu chữ | |
| 65 | **[ngày 2026-12-29, chưa duyệt, chưa làm]** SEC-AUDIT-1.1 (nói thêm dòng 21): mật khẩu ScreenScraper cũ có thể còn ở **ba chỗ**: (1) file mà app không chắc đâu là mật khẩu, nên để nguyên; (2) bản sao của file hỏng mà bạn đã đổi tên hoặc chuyển đi, app không đụng tới và log cũng không nói; (3) file tạm còn lại khi app bị sập lúc đang lưu, tới khi app dọn nó ở một lần mở sau hơn một ngày | Khi bạn trả lời "Cho phép", nhóm chưa nói với bạn về chỗ (2) và (3). Bạn được báo ngày 2026-12-29, nhưng đó **chưa phải là duyệt**. File tạm không bao giờ vào bản sao lưu. Đổi mật khẩu trên trang ScreenScraper là cách chắc chắn | Dọn file tạm sớm hơn; tìm cả file đã đổi tên (dễ đụng nhầm file của bạn) | |
| 66 | **[ngày 2026-12-29, chưa duyệt, chưa làm]** BACKUP-SYSTEM-1, ADR-018 (quyết định kiến trúc, còn ở trạng thái đề xuất): bản sao lưu **có thẻ nhớ** mang số định dạng 2, bản không có thẻ vẫn là 1. Nhóm làm theo đề xuất này trước khi bạn duyệt | vuretro bản cũ không mở được file có thẻ nhớ và bảo cập nhật, thay vì bỏ thẻ mà không nói. File không có thẻ vẫn mở được ở bản cũ | Luôn dùng số 2: bản cũ không mở được file mới nào. Giữ số 1: bản cũ bỏ thẻ mà không nói | |
| 67 | **[ngày 2026-12-29, chưa duyệt, đã làm]** BACKUP-OVERWRITE-1, thiết kế: khi thư mục bạn chọn không cho tạo thêm file tạm, app **từ chối** sao lưu đè lên bản cũ | Bản cũ không bao giờ bị hỏng. Bạn phải chọn thư mục khác | Ghi đè thẳng; lỗi giữa chừng thì mất bản cũ | |
| 68 | **[ngày 2026-12-29, chưa duyệt, đã làm]** BACKUP-OVERWRITE-1, thiết kế: bản sao lưu mới được **đọc lại để kiểm tra** rồi mới tính là xong | Chắc chắn file mở được. Sao lưu lâu hơn một chút, chưa đo | Tin là đã ghi đúng | |
| 69 | **[ngày 2026-12-29, chưa duyệt, chưa làm]** BACKUP-SYSTEM-1, thiết kế: **không tạo hình xem trước** cho game Dreamcast và PS2, kể cả sau này khi chơi được | Tạo hình xem trước phải chạy game và có thể đụng tới thẻ nhớ thật | Tạo hình trên một bản sao của thẻ; nhiều việc hơn | |
| 70 | **[ngày 2026-12-29, chưa duyệt, đã làm]** WIZ-ARCHIVE bước 3b: khi vuretro **cập nhật rồi tự mở lại**, app không đóng Steam. Bản mới thấy Steam đang chạy, nhận lại, và đóng nó khi bạn thoát. Quy tắc bạn đã duyệt (REQ-STEAM-26) nói Steam được đóng khi vuretro thoát. **Câu hỏi: tự mở lại sau cập nhật có được coi là "không phải thoát" không?** | Không phải chờ, và game Steam đang chơi không bị tắt. Nếu bản mới không mở lên được, Steam còn mở tới khi bạn mở rồi thoát vuretro, hoặc khởi động lại máy | Đóng Steam trước khi cập nhật: chờ thêm tới 35 giây, và game Steam đang chơi bị tắt | |
| 71 | **[ngày 2026-12-29, chưa duyệt, đã làm]** SEC-AUDIT-1.3 bước 2, ADR-014 (quyết định kiến trúc, còn ở trạng thái đề xuất): app báo bằng thẻ khi file thư viện hoặc cài đặt bị hỏng, hoặc khi thay đổi chưa lưu được; khi đóng app, thử lưu thêm một lần, chờ tối đa 2 giây. Nếu lúc liên kết một thư mục mà không lưu được cài đặt, game Windows trong đó không bị mời dọn sau khi mở lại | Trước đây chỉ có log nói. Bốn trường hợp hiếm chưa được bảo vệ (ghi trong data-files.md, phần Limits). Đôi khi bạn phải tự xóa một thư mục thừa | Chỉ ghi log như trước; chờ lâu hơn khi đóng | |
| 72 | **[ngày 2026-12-29, chưa duyệt, đã làm]** SEC-AUDIT-1.3 bước 2: sáu chỗ code làm khác bản thiết kế ([thiết kế, 14.10](../../../03-design/SEC-AUDIT-1.3/tech-design.md)). Kiến trúc sư chấp nhận cả sáu; riêng chỗ thứ sáu (thử lưu lần cuối) còn thiếu khi **cập nhật trên Windows** (UPDATE-WIN-LASTTRY-1) | Năm chỗ đầu là chi tiết bên trong. Trên Mac không thiếu gì theo thiết kế | Sửa code cho đúng bản thiết kế đầu | |
| 73 | **[ngày 2026-12-29, chưa duyệt, đã làm]** BACKUP-SAVES-SKIPPED-1 ([thiết kế, 2a](../../../03-design/BACKUP-SYSTEM-1/tech-design.md)): (a) có thứ không đọc được thì vẫn sao lưu phần còn lại và nói rõ thiếu gì; (b) khi bản mới thiếu mà tên file đã có, bản cũ giữ nguyên, bản mới nằm bên cạnh với chữ "(not complete)" (5a, C-13); (c) từ chối khôi phục nếu sẽ thay thứ chưa sao chép được; (d) bản sao an toàn có cả ảnh bìa khi bản sao lưu có, không bao giờ đè lên bản khác, và được xóa đi nếu khôi phục bị từ chối; (e) thông báo hiện 20 giây; (f) câu hỏi dài thì cuộn được, tiêu đề và nút luôn thấy | Không mất bản cũ còn đủ, không mất save khi khôi phục. Tốn thêm chỗ, có thêm file | (a) từ chối cả bản sao lưu; (b) từ chối, hoặc thay bản cũ; (c) cứ khôi phục và chịu mất | |

PM thêm dòng mới vào đây mỗi khi có quyết định như vậy.

**Tối 2026-12-28** bạn viết: "Tôi duyệt mọi khuyến nghị của bạn trong tối nay. Mục tiêu là làm xong tính năng này xong mai report cho tôi" ([CD-046](../../decisions/CD-046.md), phần 8). Khuyến nghị đưa ra từ lúc đó tới hết tối vẫn được ghi vào bảng trên với dấu **[duyệt trước]**, và bạn vẫn đổi lại được. Trong các dòng 1 đến 21, có trước lời này, chỉ những dòng được làm lại hoặc xác nhận trong tối đó mang dấu. Lời này không gồm: phát hành, xóa dữ liệu của bạn, và thay đổi bảo mật hoặc quyền ngoài ADR-015.

**Dòng 18, 19, 23 và 24 đã làm xong và vào `main` ngày 2026-12-29** (868a941), đúng như đã ghi: save không đọc được thì game không mở; Dreamcast và GameCube không chơi tiếp từ chỗ dở; save của chính game được ưu tiên hơn chỗ dở cũ hơn. Bạn vẫn đổi lại được.

**Từ ngày 2026-12-29** lời duyệt trước đó không còn áp dụng. Dòng ghi **[ngày 2026-12-29, chưa duyệt]** là nhóm làm theo khuyến nghị dựa trên lời bạn "Tự kiểm tra hoặc chạy cho tới khi hoàn thành đi. Xong tôi sẽ tổng duyệt", và **còn chờ bạn xác nhận**.

### Bạn đã tự quyết định, không cần duyệt lại
- 2026-12-29, "Cho phép": nút Clean được xóa bản cài game dở, luôn hỏi trước; save tạo từ trình cài đặt cũng mất, file nguồn của trình cài đặt không bị đụng tới (WIZ-ARCHIVE-CRASH, [CD-046](../../decisions/CD-046.md), phần 16).
- 2026-12-29, "Sửa luôn": khi một câu hỏi đang mở, tay cầm không bấm được thứ nằm phía sau nữa (PAD-CONFIRM-BEHIND-1, đã vào `main`, chờ bạn thử, ngoài 43 mục).
- 2026-12-29, "Chỉ làm nốt": làm xong WIN-41, WIZ-ARCHIVE bước 3b và BACKUP-OVERWRITE-1, rồi tạm dừng tới 2027-01-03 19:00. Làm tiếp khi bạn duyệt thứ tự ([kế hoạch](2026-12-28-plan-option-a.md), phần 0).
- 2026-12-29, "Sửa luôn": sửa lỗi bản sao lưu có thể thiếu file save mà không báo (BACKUP-SAVES-SKIPPED-1). Danh sách thành 43 mục ([CD-046](../../decisions/CD-046.md), phần 14).
- 2026-12-29, "Làm cả thẻ nhớ": sau khi biết game Dreamcast và PS2 hiện chưa chơi được, bạn chọn làm hết ngay: thẻ nhớ, câu chữ trong hộp, và sửa lỗi tạo bản sao lưu mới bị hỏng thì mất cả bản cũ (BACKUP-OVERWRITE-1). Danh sách thành 42 mục ([CD-046](../../decisions/CD-046.md), phần 13). Thẻ nhớ chưa thể thử với game thật cho tới khi hai máy này chơi được.
- 2026-12-29, "Bỏ luôn": thẻ báo game OnlineFix tự tắt không còn khuyên dùng bản có sẵn trình giả lập Steam (QUICKEXIT-EMULATOR-1). Đã kiểm tra và đã vào `main`; bản build hiện có chưa có thay đổi này.
- 2026-12-29, "Làm xong phần hiện tại thif merge vào main và hold lại": xong PLAY-LOCK-01 và RAISE-WRONG-WINE-1 thì tạm dừng ([CD-046](../../decisions/CD-046.md), phần 10).
- 2026-12-29, "Làm tiếp cho xong đi": làm nốt 7 mục chưa xong ([CD-046](../../decisions/CD-046.md), phần 11).
- 2026-12-29, "Đồng ý cả ba câu, làm luôn": sửa lỗi GENESIS-CRASH-1; thêm thẻ nhớ Dreamcast và PS2 vào bản sao lưu, và hộp "Back up…" nói rõ không có save của game Windows và Steam; bỏ lời khuyên về OnlineFix trong hướng dẫn (đã bỏ). Danh sách thành 41 mục ([CD-046](../../decisions/CD-046.md), phần 12).
- 2026-12-29, "Áp dụng": mỗi lúc chỉ chạy một lần build, ở mức ưu tiên thấp, để máy đỡ nóng ([quy trình](../../process.md), PRO-40).
- 2026-12-29, "Đồng ý, cứ làm tiếp tới khi xong": điểm dừng của tính năng Steam (xem "Tính năng Steam dừng ở đâu" bên dưới), và nhóm làm tiếp danh sách 37 mục theo thứ tự trong kế hoạch. Phát hành, dữ liệu của bạn, thay đổi bảo mật ngoài ADR-015 và thêm việc vào danh sách vẫn phải hỏi bạn ([CD-046](../../decisions/CD-046.md), phần 9).
- 2026-12-28, "Thôi mời dọn": khi bạn bỏ liên kết thư mục game, app không mời dọn game Windows trong đó nữa ([CD-047](../../decisions/CD-047.md)). Nhóm hiểu là đổi sang thư mục khác cũng vậy; câu hỏi lúc đó không nói rõ điểm này.
- 2026-12-28, "Cho phép": app thôi lưu mật khẩu ScreenScraper và xóa mật khẩu cũ khỏi file của vuretro ([CD-048](../../decisions/CD-048.md)). Bản sao lưu bạn cất ở nơi khác và Time Machine không được dọn; nếu từng nhập mật khẩu, nên đổi nó trên trang ScreenScraper.
- 2026-12-28, "Thêm cả ba": ba việc mới vào danh sách, nên danh sách là 37 mục ([CD-046](../../decisions/CD-046.md), phần 7): lưu file save của game an toàn (DATA-SAFE-SAVES-1); không coi game là đã xóa khi app không đọc được thư mục (SCAN-UNREADABLE-1); khung "Setting the game up…" không bị kẹt khi bấm Play (PANIC-CARD-1).

### Hai câu hỏi bạn đã trả lời
Bạn đã đồng ý cả hai ngày 2026-12-29.

| Câu hỏi | Bây giờ | Các lựa chọn | Khuyến nghị | Ý bạn |
|---|---|---|---|---|
| Bản sao lưu nên chứa những gì? | Có save của game máy console. **Không** có save của game Windows và Steam, và theo tài liệu thì không có thẻ nhớ của Dreamcast và PS2. Hộp "Back up…" không nói điều này; hướng dẫn đã nói phần game Windows và Steam | A: chỉ sửa câu chữ trong hộp. B: A, và thêm thẻ nhớ Dreamcast, PS2. C: thêm cả save của game Windows và Steam (bản sao lưu có thể rất lớn, cần thiết kế) | B: ít việc, và giữ được save dễ mất. Đây là ý kiến, chưa đo dung lượng | **B, 2026-12-29** |
| Hướng dẫn có nên khuyên dùng "bản có sẵn trình giả lập Steam" khi thấy file OnlineFix không? | Có, trong phần xử lý sự cố; không nêu nguồn nào | A: bỏ lời khuyên, chỉ nói bản này không chạy được ở đây và game mua trên Steam có thể cài qua Steam. B: giữ nguyên | A: hợp với quy tắc bạn đã duyệt là app không chỉ đường tới bản crack | **A, 2026-12-29; đã bỏ** |

### Đề nghị thêm vào danh sách, cần bạn chọn
Nhóm **không tự làm** việc ngoài danh sách, vì danh sách là cố định.

| Việc | Vì sao | Cỡ | Khuyến nghị | Ý bạn |
|---|---|---|---|---|
| **BACKUP-SAVES-SKIPPED-1: bản sao lưu có thể thiếu file save mà không báo** | Nếu app không mở được một thư mục trong `saves`, thư mục đó bị bỏ qua, không một lời nào. Bản sao an toàn trước khi khôi phục cũng vậy. Bạn tưởng save đã được giữ mà thật ra không. Thấy khi đọc code, chưa chạy thử | Nhỏ (ước lượng) | **Thêm**, làm cùng phần sao lưu đang làm. Đây là ý kiến | **Đồng ý, 2026-12-29; đã vào `main`, chờ bạn thử** |
| GENESIS-CRASH-1: game **Mega Drive, Master System và Game Gear** làm trình chạy game tắt ngay khi mở | Lỗi nặng: cả ba hệ máy có thể không chơi được. Thấy với bản bộ giả lập trong `cores/offline` và ba game tự làm, **chưa thử trong app** | Nhỏ: 1 lần sửa, 1 lần kiểm tra | **Thêm** | **Đồng ý, 2026-12-29; đã sửa và đã vào `main`, chờ bạn thử (6e, 6p)** |
| SAVE-NAME-CLASH-1: hai game trùng tên file ở hai hệ máy phải có file save riêng | Hiện chúng dùng chung file save và các ô save, nên ghi đè lên nhau và có thể mất save. Thấy khi đọc code, chưa chạy thử | lớn hơn các việc trước: phải chuyển các file save đang có, cần thiết kế riêng | Thêm vào, ưu tiên cao | |

### Việc tìm thấy thêm, không nằm trong danh sách
Đã ghi vào danh sách chờ, nhóm không đề nghị thêm: LIB-UNREADABLE-MSG-1 (báo rõ hơn khi không đọc được thư mục game; người kiểm tra thấy đáng làm, vì chỉ một liên kết hỏng cũng dừng mọi lời mời dọn mà chỉ log nói lý do), CORE-OWN-SAVES-1 (11 bộ giả lập mặc định tự ghi file save riêng; vuretro chưa bảo vệ đủ các file đó), SS-ENV-1, DOC-LEFTBEHIND-1, DATA-SAFE-CONFIG-1, SINGLE-INSTANCE-1, IMPORT-SAVE-1, QUIT-PLAYTIME-1 (thoát vuretro khi đang chơi game Windows thì mất thời gian chơi của lần đó).

Thêm tối 2026-12-28. Nhóm chưa đề nghị thêm mục nào, nhưng bốn mục đầu có thể làm mất save hoặc file nên đáng xem trước:
- BACKUP-SYSTEM-1: bản sao lưu không có thẻ nhớ chung của Dreamcast và PS2 (theo tài liệu, chưa thử). **Đã vào danh sách ngày 2026-12-29.**
- SATURN-SAVE-FORMAT-1: đổi bộ giả lập Saturn có thể làm mất save.
- REMOVE-RUNNING-1: xóa được một game Windows khi nó đang chạy.
- CLOSE-SAVE-1: thoát game từ icon của nó trong Dock, hoặc đăng xuất Mac, có thể mất lần lưu cuối (chưa kiểm tra).
- STOP-QUIT-HANG-1: thoát vuretro ngay sau khi bấm Stop thì một game đang treo sẽ không tự tắt.
- START-ERROR-LATE-1: game console không mở được mà không báo lý do.
- DXMT-EMPTY-DESKTOP-1: chương trình không mở được để lại màn hình trống và "Playing".
- STEAM-PREP-PANIC-1, STEAM-SIGNIN-TEXT-1, và hai việc của nhóm: TEST-HOMEPAD-1, SMOKE-DATA-1.

Thêm ngày 2026-12-29, từ bài kiểm tra PLAY-LOCK-01 (đều nhỏ, nhóm chưa đề nghị thêm):
- PL-T1: nếu app lỡ mất tin "game đã tắt", mọi nút Play bị khóa và Stop không gỡ được; bấm yêu thích một game thì hết. Chưa tìm thấy cách nào để việc này xảy ra thật. Người kiểm tra khuyên sửa sớm.
- PL-T2: ở Home, khi ô tìm kiếm làm ẩn game đang mở thì không thấy nút Stop nào.
- DLG-FOCUS-BACK-1: trong Library, đóng hộp hỏi lại bằng Escape thì đóng luôn cả khung chi tiết.
- TOAST-OPEN-TICK-1: thông báo "… is open" có dấu tích xanh, trông như thành công.

Thêm ngày 2026-12-29, phần lớn từ việc đọc code, chưa ai thử trên app thật:
- QUIT-CMDQ-STEAM-1: thoát bằng Cmd+Q hoặc menu Quit có thể để Steam mở. Đã sửa trong code cùng bước 3b của WIZ-ARCHIVE (01096f74), chờ bạn thử (bước 11).
- QUIT-DOCK-LOGOUT-1: thoát từ Dock hoặc đăng xuất Mac thì app không hỏi gì và không đóng Steam, cả sau bước 3b.
- RUNNER-NULL-ENV-1 và CORE-LOG-VALUES-1: hai việc nhỏ trong trình chạy game máy console. QUICKEXIT-MOCKUP-1: hình thiết kế cũ cần vẽ lại.
- EXPORT-OVERWRITE-1: "Export…" làm trống file cũ trước khi ghi xong file mới. Xuất lại được nên nhẹ.
- DEF-PADSTEAM-01: khi hộp Steam mở trên Home, tay cầm vẫn đi ra các ô phía sau; bấm B thì đóng được hộp. SHOTS-UNSTEADY-1: công cụ chụp hình của nhóm đôi khi chạy lỗi.
- DEF-BACKUPSKIP-01 (chỉ Linux, phải sửa trước khi phát hành cho Linux): file save có tên lạ bị bỏ khỏi bản sao lưu mà không báo. DEF-BACKUPSKIP-02: câu từ chối khôi phục có thể nêu tên file không có thật. BACKUP-MOVED-FOLDER-1: câu hỏi cho người phân tích.
- DEF-SEC13S2-01: khôi phục bị dừng giữa chừng, rồi đóng app, có thể ghi thư viện cũ đè lên thư viện vừa khôi phục. App có báo khôi phục lỗi, và khôi phục lại được. Người kiểm tra đã làm ra lỗi này với file tự tạo.
- NOTICE-WORDS-1: câu "Your changes are saved now." nói hơi quá khi còn một file chưa lưu được; ở cửa sổ nhỏ, thẻ che một phần dòng "Last played" trên Home.
- UPDATE-WIN-LASTTRY-1 (chỉ Windows), và ba việc của nhóm: SHOTS-STEAMOPEN-1, DATADICT-STEP1-1, TEST-HOME-IGNORED-1.
- RESTORE-QUIT-1: thoát vuretro khi đang khôi phục thì việc khôi phục dừng giữa chừng, và lần mở sau không nói gì.

### Tính năng Steam dừng ở đâu
Bạn viết ngày 2026-12-29: "còn gì nữa không, đảm bảo công việc hoặc tính năng steam feature phải co điểm dừng". **Bạn đã đồng ý** với điểm dừng này cùng ngày: "Đồng ý, cứ làm tiếp tới khi xong" ([CD-046](../../decisions/CD-046.md), phần 9). Danh sách 37 mục không đổi.

**Xong khi đủ ba việc:**
1. Sửa xong lỗi Dock có thể hiện hai icon ở lần mở Steam đầu tiên (DEF-035), đã kiểm tra và đã vào `main`. **Xong ngày 2026-12-29**, nhưng bản thử `2026-12-29-ef01b77` chưa có bản sửa này. Việc của bạn: ở lần mở Steam đầu tiên trên một bản build mới hơn, Dock chỉ có một icon Steam (bước 7).
2. Phần cuối của STEAM-1: cập nhật hướng dẫn, tài liệu giao tiếp, và dọn code theo một danh sách chốt trước. Không thêm gì mới. **Xong ngày 2026-12-29.**
3. Bạn trả lời các bước Steam (Phần 1 của `THU-NGHIEM.md` cạnh bản thử), và lỗi nặng nào gặp ở đó được sửa xong.

**Phần của nhóm đã xong. Chỉ còn việc 3, là của bạn.**

**Sau đó chỉ làm tiếp khi:** Steam không mở hoặc game Steam không chạy; mất game, file save hoặc cài đặt; còn tiến trình sót sau khi thoát; phím không vào game; hoặc vuretro nói sai về Steam. Mọi thứ khác chỉ được ghi lại, không làm nếu bạn chưa nói.

**Không nằm trong phần này:** 13 mục nhỏ về Steam đã ghi lại (có trong [kế hoạch](2026-12-28-plan-option-a.md), phần 0a). STEAM-LGPL-REL-1 chỉ cần làm trước khi đưa bản build cho người khác. PC-HANDOFF-1 và RAISE-WRONG-WINE-1 vẫn làm trong danh sách 37, nhưng không giữ tính năng Steam mở.

## B. Buổi thử cuối, chỉ bạn làm được (khoảng 35 phút, nghỉ giữa chừng được)
**Chưa bước nào được thử trên bản cuối.** Trả lời "được", "lỗi" hoặc "bỏ qua". Bước bỏ qua được ghi là chưa kiểm tra, không ghi là đạt. Đường dẫn của bản cuối: PM điền sau. **Bản thử mới nhất:** `/Users/vunguyenvu/Projects/myapp/vuretro-builds/2026-12-29-6f9ce7a/`, có `THU-NGHIEM.md` bên cạnh (chưa ai mở app này). **Bản thử trước đó, ngày 2026-12-29** (chưa phải bản cuối; có thẻ "Opening Steam…" và SEC-AUDIT-1.3 bước 1, chưa có bước 2): `/Users/vunguyenvu/Projects/myapp/vuretro-builds/2026-12-29-ef01b77/Vuretro.app`. Các bước thử của bản này nằm trong `THU-NGHIEM.md` cạnh app; bước nào đã đạt ở đó và không có thay đổi sau đó thì không phải làm lại. **Bước 6k đến 6o và 10a đến 10d cần một bản build mới hơn** (PLAY-LOCK-01 và RAISE-WRONG-WINE-1 vào `main` sau bản `2026-12-29-6f9ce7a`); PM chép chúng vào `THU-NGHIEM.md` của bản build kế tiếp.

**Bắt đầu (2 phút)**

| # | Bạn làm | Câu hỏi | Mục |
|---|---|---|---|
| 0 | Mở Terminal, chạy `ps -axo pid,lstart,command \| grep -iE '[s]team\.exe\|[s]teamwebhelper\|[w]inedevice\|[w]ineserver'`. Đừng tự tắt tiến trình nào | Có dòng nào hiện ra không? Nếu có, chép lại cho nhóm. Không có gì cũng là bình thường | DEF-034 |
| 0a | Mở vuretro, nhìn qua thư viện và Settings | Game, mục yêu thích, thời gian chơi và cài đặt có y như trước không? Nếu thiếu gì: thoát app, không đổi gì thêm, gửi nhóm `~/Library/Application Support/dev.vuvn.vuretro/logs/data.log` | SEC-AUDIT-1.3 |
| 0b | Cần bản build mới. Bật hoặc tắt yêu thích một game, đóng vuretro bằng nút đỏ rồi mở lại. Nếu muốn, làm lại với menu Quit, Cmd+Q và Quit trong Dock | Yêu thích có còn đúng không? App có đóng nhanh như trước không? Có thẻ nào nói thư viện hoặc cài đặt bị hỏng hay chưa lưu không? (Bình thường không có; nếu có, chụp lại, đừng xóa file nào.) Bước này chỉ thử lúc mọi thứ bình thường: tự tạo lỗi lưu là khó, nên bạn **không cần thử**, và nhóm **chưa bao giờ** đóng app thật khi có lỗi lưu | SEC-AUDIT-1.3, SEC-AUDIT-1.2 |

**Phần 1: game (khoảng 20 phút, chưa mở Steam)**

| # | Bạn làm | Câu hỏi | Mục |
|---|---|---|---|
| 1 | Play Need for Speed Most Wanted 2012, không bấm chuột, không chuyển app, bấm phím mũi tên | Có thanh tiêu đề ngay không? Phím có dùng được ngay không? | GFX-09, STEAM-KEYFOCUS-1 |
| 2 | Thoát, Play lần nữa. Nếu macOS hỏi quyền Accessibility thì bạn tự quyết định; không cho thì bỏ qua câu này | Cửa sổ có ở giữa không? | POS-10 |
| 3 | Play BlazBlue Centralfiction, chơi một trận ngắn, thoát rồi Play lại | Chơi được không? Lần hai có vào thẳng, không cài lại không? | BASE-RETRY, BASE-CABEXTRACT |
| 4 | Play KC Ultimate Masters, xem hình. Mở lại và thoát bằng menu của game trong 15 giây | Hình có đúng không? Có thông báo game đóng sớm không? (Game này có thể tự tắt, lỗi đã biết WIN-45) | WIN-42, PC-QUICKEXIT-1 |
| 5 | Cần bản build mới hơn `2026-12-29-6f9ce7a`. Mở GUILTY GEAR STRIVE **từ thư viện PC của vuretro, không qua Steam**, chọn Windowed trong game, thoát rồi mở lại. Sau đó chọn một lần cỡ lớn hơn màn hình | Có thanh tiêu đề với ba nút, nằm giữa và đứng yên một phút không? Tay cầm và bàn phím có dùng được ngay không? Nút xanh, thu nhỏ và nút đỏ có đúng không? Cỡ quá lớn có được thu vừa màn hình không? Bản mở qua Steam không được đưa vào giữa | WIN-41 |
| 6 | Ở Home, dùng trackpad và tay cầm lướt qua vài game | Có mượt và chọn đúng không? | UI-39, UI-40, SET-13 |
| 6a | Mở một game máy console, lưu trong game, bấm Stop trong vuretro ngay, rồi mở lại. Nếu bạn có game Saturn, Neo Geo Pocket hoặc Lynx, làm thêm một lần với game đó | Lần lưu vừa rồi có còn không? | DATA-SAFE-SAVES-1 |
| 6b | Như 6a, nhưng tạm dừng game (phím P) sau khi lưu rồi mới bấm Stop | Game có tự đóng và lần lưu có còn không? | DATA-SAFE-SAVES-1 |
| 6c | Nếu bạn có game chạy từ đĩa (PlayStation, Saturn): bấm Stop và bấm giờ tới khi cửa sổ game mất. Nên dùng game mà bạn không tiếc file save | Mất mấy giây? Gần 10 giây trở lên thì báo nhóm | DATA-SAFE-SAVES-1 |
| 6d | Trong lúc làm 6a đến 6c, nhìn thanh tiêu đề của cửa sổ game | Có câu nào về save không, ví dụ "the game's save could not be written" hoặc "started from the game's own last save"? Nếu có, chép lại và ghi bạn vừa làm gì | DATA-SAFE-SAVES-1 |
| 6e | Mở một game Mega Drive, một game Master System và một game Game Gear, nếu bạn có. Cần bản build mới hơn `2026-12-29-6f9ce7a` | Từng game có mở lên, có hình và tiếng không, hay tắt ngay? | GENESIS-CRASH-1 |
| 6f | Với một game Windows dùng Direct3D 11: chọn renderer DXMT rồi Play; đổi sang renderer của Wine rồi Play; đổi lại DXMT rồi Play | Hai lần với DXMT game có lên hình như nhau không? (Với renderer của Wine, game Direct3D 11 có thể không lên hình, đó không phải lỗi.) Có thẻ báo nào không? Gửi nhóm `~/Library/Application Support/dev.vuvn.vuretro/logs/renderer.log` | REN-04 |
| 6g | Chỉ khi máy chưa từng tải DXVK: tắt mạng, chọn DXVK cho một game Windows rồi Play, sau đó thoát game và bật mạng lại | Game có vẫn mở không? Sau khi thoát, thẻ có nói "DXVK could not be added" và đọc có dễ hiểu không? | REN-04 |
| 6h | Nếu muốn: liên kết một thư mục game nằm trong Documents. Khi macOS hỏi quyền thì từ chối. Mở Settings, Data, Disk space, nhưng **đừng bấm Clean**. Sau đó cho phép lại trong System Settings | Có mục "Left behind by a removed game" nào không? (không được có) | SCAN-UNREADABLE-1 |
| 6i | Play một game Windows **có trình khởi động riêng** (launcher mở trước, rồi game mới lên). Chơi vài phút, bấm Stop. Nếu tiện, làm lại và thoát bằng menu của game | "Playing" có còn suốt lúc chơi không? Stop có tắt game không? Thời gian chơi có đúng không? | PC-HANDOFF-1 |
| 6j | Play rồi thoát một game Windows bình thường | "Playing" có tắt nhanh như trước không? | PC-HANDOFF-1 |
| 6k | Mở một game máy console. Trong lúc nó chạy, bấm Play một game khác ở Library rồi ở Home. Làm lại với một game Windows đang mở, và với một game Steam đang mở (khi tới Phần 2) | Game thứ hai có không mở, và app có nói rõ game nào đang mở không? Không được có thông báo đỏ | PLAY-LOCK-01 |
| 6l | Tắt game đang mở bằng ba cách, mỗi lần một cách: nút "Stop game" ở Home (app hỏi lại trước), nút Stop trên thanh "Playing" ở Library, và phím `⌘⌥Q` | Game có tắt không? Các game khác có mở khóa ngay không? | PLAY-LOCK-01 |
| 6m | Khi làm bước 6i (game có trình khởi động riêng), bấm Play một game khác sau khi trình khởi động đã đóng mà game còn chạy | Game khác có vẫn bị khóa tới khi game này tắt không? | PLAY-LOCK-01, PC-HANDOFF-1 |
| 6n | Nếu muốn. Khôi phục sẽ thay file save và cài đặt bằng bản trong file sao lưu, nên: lưu và thoát mọi game, tạo **một bản sao lưu mới**, mở một game máy console nhưng **không lưu gì trong game**, rồi khôi phục đúng bản vừa tạo | Trang tải lại xong, app có còn nói game đó đang mở và còn nút Stop không? | PLAY-LOCK-01 |
| 6o | Play một game Windows dùng D3DMetal, nếu bạn có | Game có tự lên trước không? Thanh tiêu đề và vị trí cửa sổ có đúng không? | RAISE-WRONG-WINE-1 |
| 6p | Mở một game nhiều đĩa, nếu bạn có (ví dụ game PlayStation có file `.m3u`), rồi bấm F11 hoặc chọn "Change Disc" trong menu của game | Game có đổi sang đĩa kế tiếp không? | GENESIS-CRASH-1 |
| 6q | Cần bản build mới. Trong Settings, Data, bấm **Back up…** hai lần liền, lưu cùng một tên vào cùng một thư mục | Lần hai có báo "Backup saved" không? Trong thư mục có đúng một file, và mở ra xem được không? (Đừng khôi phục để thử) | BACKUP-OVERWRITE-1 |
| 6r | Cần bản build mới. Sau bước 6q, bấm **Restore…**, chọn file vừa tạo, đọc câu hỏi rồi bấm **Cancel** (khôi phục thật thì xem bước 6n). Đừng khóa hay đổi quyền file nào của bạn để thử | Câu hỏi có dễ hiểu không, tiêu đề và hai nút có thấy hết không? Có dòng nào nói bản sao lưu thiếu gì không? (Bình thường không có; nếu có, chép lại cho nhóm) | BACKUP-SAVES-SKIPPED-1 |
| 6s | Cần bản build mới và tay cầm. Trong Settings, Data, dùng tay cầm bấm **Clean** ở một dòng bất kỳ để câu hỏi hiện ra. Bấm đủ bốn hướng, cả cần gạt, vài lần. Xong bấm **B** để đóng, **đừng bấm A** (A trên nút Clean sẽ dọn thật) | Ô chọn có luôn nằm trong câu hỏi không? Sau khi đóng, tay cầm có đi lại trên trang bình thường không? | PAD-CONFIRM-BEHIND-1 |

**Phần 2: Steam (khoảng 15 phút)**

| # | Bạn làm | Câu hỏi | Mục |
|---|---|---|---|
| 7 | Bấm Open Steam **một lần**, chờ cửa sổ | Có thẻ "Opening Steam…" cho tới khi cửa sổ hiện không? Thẻ có hiện ngay khi bấm không? Có một icon trong Dock và không có mục Steam trên thanh menu không? Nếu macOS hỏi cấp quyền gì: đừng bấm gì, báo nhóm | STEAM-STARTING-1, STEAM-TRAY-1 |
| 7a | Mở `~/Library/Application Support/dev.vuvn.vuretro/logs/steam.log`, gửi nhóm các dòng có `before the start of Steam:`, `leftover processes` và `Steam's engine:` | Có `the patched copy` không? Số ms thêm vào: tối đa 20 khi không có chương trình Windows nào chạy, khoảng 1000 khi có tiến trình sót. `ended … leftover processes` chỉ có khi bước 0 thấy tiến trình sót của Steam | DEF-034 |
| 8 | Thu nhỏ Steam rồi bấm icon; nhấn Cmd+H, chờ 5 giây rồi bấm icon; chuyển qua lại app khác 3 lần, thêm 1 lần khi Steam ở Space khác | Icon có luôn còn và Steam có hiện lại không? Cmd+H có ẩn được Steam không? | STEAM-DOCK-2 |
| 9 | Để Steam toàn màn hình 30 giây rồi đóng bằng nút X | Icon có mất sau khoảng 2 giây, không còn Space trống không? | STEAM-DOCK-2 |
| 10 | Play một game Steam từ vuretro, bấm phím ngay, rồi bấm Stop | Chỉ có icon của game không? Phím có dùng được ngay không? | STEAM-KEYFOCUS-1, STEAM-DOCK-2 |
| 10a | Để cửa sổ Steam mở, quay lại vuretro và Play một game Windows (không phải game Steam) | Game có lên trước và nhận phím ngay không? Cửa sổ Steam có đứng yên, không bị dời hay phóng to không? | RAISE-WRONG-WINE-1 |
| 10b | Vẫn để cửa sổ Steam mở, Play một game máy console | Cửa sổ game có ở trước suốt không? Steam có nhảy lên không? (không được) | RAISE-WRONG-WINE-1 |
| 10c | Vẫn để cửa sổ Steam mở, Play một game Windows mà app phóng to bằng màn hình, nếu bạn có | Game có được phóng to không, và cửa sổ Steam có giữ nguyên không? | RAISE-WRONG-WINE-1 |
| 10d | Chỉ khi ở 6o hoặc 10a đến 10c game nằm sau vuretro: bấm icon của game trong Dock, rồi mở `~/Library/Application Support/dev.vuvn.vuretro/logs/native.log` | Có dòng "no window was proven to be this game's" không? Chép lại và gửi nhóm | RAISE-WRONG-WINE-1 |
| 11 | Khi Steam đang mở và không có game nào chưa lưu, thoát vuretro bằng Cmd+Q và bấm giờ. Mở lại và thử thêm với **Quit Vuretro** trong menu và với nút đỏ. (Cần bản build mới hơn `2026-12-29-6f9ce7a`: các bản tới đó có thể **để Steam mở** khi thoát bằng Cmd+Q. Bản sửa chưa ai thử trong app thật.) Rồi chạy lại lệnh ở bước 0, và tìm `steam` trong Activity Monitor | Thoát có xong trong 35 giây không? Còn tiến trình nào của Steam không? (`winedevice.exe` của một game Windows khác có thể còn) | STEAM-TRAY-1, DEF-034, QUIT-CMDQ-STEAM-1 |
| 11a | Mở lại vuretro, bấm Open Steam rồi bấm thêm lần nữa khi Steam đang mở lên (nếu nút còn bấm được). Xem lại `steam.log` | Có đúng một dòng `Steam's engine:`, và là `the patched copy` không? | DEF-034 |
| 11b | Nếu muốn: thoát vuretro và chờ nó tắt hẳn, mở lại, bấm Open Steam rồi thoát vuretro ngay trong vài giây | Steam có tự hiện lên sau đó không? (không được hiện, và không có thông báo nào) | DEF-034 |
| 11c | Đóng hẳn Steam (thoát vuretro rồi mở lại). Trong menu của một game Steam chọn "Uninstall in Steam…". Khi Steam hỏi, bấm **Cancel** | Có thẻ "Opening Steam…" nói về việc gỡ game, và mất khi câu hỏi của Steam hiện ra không? Game còn nguyên không? | STEAM-STARTING-1 |
| 11d | Chỉ khi hộp "Sign in to Steam" tự hiện: bấm Open Steam trong hộp đó | Hộp có báo Steam đang mở không? Không hiện thì bỏ qua, đừng đăng xuất để thử | STEAM-STARTING-1 |
| 11e | Cần bản build mới. Cài một game Windows từ file nén lớn (zip, 7z hoặc rar). Khi đang giải nén, thoát bằng Cmd+Q, chọn tiếp tục làm việc; rồi thử với menu Quit và với nút đỏ. Lần cuối chọn thoát, mở lại vuretro và cài lại từ đầu | Lần nào app cũng hỏi trước không? Hộp hỏi có hiện lên trước không? Sau khi mở lại, cài có xong không, file nén có còn nguyên không? | WIZ-ARCHIVE bước 3b |
| 11f | Chỉ khi có bản cập nhật thật: để Steam mở rồi cập nhật vuretro từ cửa sổ About | vuretro có tự mở lại, Steam có vẫn mở, và khi bạn thoát vuretro sau đó Steam có đóng không? | WIZ-ARCHIVE bước 3b |
| 12 | Nếu muốn, không tính trong 35 phút: mở cửa hàng, cài một game nhỏ; chơi 5 phút toàn màn hình; chơi một game Direct3D 11 | Có chạy được không? | STEAM-TRAY-1 |

## C. Chưa bao giờ được kiểm tra
Danh sách tính tới 2026-12-28. Nhóm bớt dòng khi có bằng chứng, và ghi rõ bằng chứng nào.
- Mọi bước ở phần B, trên bản cuối.
- **Buổi thử 1** chỉ có một câu trả lời "Đều được" cho sáu câu hỏi, không có bản ghi. Những điểm chưa hỏi: [kết quả buổi 1](2026-12-28-trial-option-a.md).
- Windows, Linux, Mac chip Intel, và một Mac chưa từng cài vuretro. Tất cả chỉ chạy trên một máy.
- Trình đọc màn hình và tay cầm thật trong app.
- Khôi phục bản sao lưu trên dữ liệu thật.
- SEC-AUDIT-1.3 bước 1 (đọc và lưu thư viện an toàn): mới chạy với dữ liệu giả, chưa chạy trong app hoặc với thư viện thật. Từ bước 2, app báo lưu lỗi bằng thẻ.
- Bản sao lưu báo thiếu gì, và khôi phục bị từ chối (BACKUP-SAVES-SKIPPED-1): thử với file tự tạo và trang thử trong Chrome. Chưa thử trong app, với ổ đĩa bị rút ra, hoặc tay cầm thật.
- SEC-AUDIT-1.3 bước 2 (thẻ báo và lần lưu cuối khi đóng app): thử bằng bài kiểm tra tự động và trang thử với dữ liệu mẫu trong Chrome. **Chưa ai đóng app thật khi có thay đổi chưa lưu được**, bằng bất cứ cách nào (nút đỏ, menu, Cmd+Q, Dock, đăng xuất, cập nhật). Cũng chưa thử với đĩa đầy thật, ổ mạng bị treo, hoặc nút Show in folder trong Finder.
- File save mà 11 bộ giả lập mặc định tự ghi (có Saturn, DS, Dreamcast, GameCube, PS2, PSP, 3DS): mới biết qua đọc code và tài liệu, và vuretro chưa bảo vệ đủ.
- Game Windows có trình khởi động riêng (PC-HANDOFF-1): thử với Wine thật và chương trình nhỏ tự làm. Chưa thử với game thật, game toàn màn hình, hoặc khi máy ngủ giữa chừng (bước 6i, 6j).
- Thư mục game không đọc được (SCAN-UNREADABLE-1): thử với thư mục thật và ảnh đĩa nhỏ. Chưa thử trong app, với ổ USB thật, ổ mạng, iCloud, hoặc khi chính macOS từ chối quyền (bước 6h).
- Khóa game khác khi một game đang mở (PLAY-LOCK-01): thử bằng bài kiểm tra tự động và trang thử với dữ liệu mẫu trong Chrome. Chưa thử trong app, với game thật, Steam, phím tắt Stop hoặc tay cầm thật (bước 6k đến 6n).
- Chỉ đưa cửa sổ của đúng game vừa mở lên trước (RAISE-WRONG-WINE-1): thử bằng bài kiểm tra tự động và Wine thật không có cửa sổ. **Chưa ai thấy một game thật lên trước với bản này**, kể cả khi Steam đang mở (bước 6o, 10a đến 10d).
- Đổi renderer của game Windows (REN-04): thử với file tự làm, Wine thật ngoài app và trang thử với dữ liệu mẫu. Chưa thử trong app, với game thật, hoặc với DXVK, DXMT, D3DMetal thật (bước 6f, 6g). Game từng đổi renderer bằng bản cũ mà không còn dấu nào thì app không tự sửa được.
- Stop đóng game máy console đúng cách, và ghi save an toàn với hai bản sao: mới chạy với bộ giả lập giả và, không có cửa sổ, với ba bộ thật (Game Boy, Game Boy Advance, và Mega Drive chỉ sau khi người kiểm tra tạm sửa lỗi GENESIS-CRASH-1 trong bản riêng), dùng game tự làm. Chưa thử trong app hoặc với game thật (bước 6a đến 6d).
- Lần mở đầu tiên của một game Windows mới, nhìn tận mắt trên bản này.
- Steam: đăng nhập lại và Big Picture (bạn đã cho bỏ qua), thông báo của Steam hiện lên khi đang chơi, cửa sổ Steam tự cập nhật, thẻ "Opening Steam…" trong app thật (nhóm mới mở Steam thật một lần, ngoài app), thông báo Steam chạy thiếu bản vá, bản sửa DEF-034 (phần A đã vào `main` ngày 2026-12-28, mới chạy trong bài kiểm tra tự động) trên một tiến trình Wine sót lại thật và trên Steam thật (hai lần gặp ngày 2026-12-28 đều được dừng bằng tay, theo lời bạn).
- Nguyên nhân KC Ultimate Masters tự tắt (WIN-45, không nằm trong danh sách).
- Toàn bộ bộ kiểm tra tự động ("test all"): chưa chạy, cần bạn nói.

## D. Câu trả lời của bạn
| Phần | Ngày | Trả lời |
|---|---|---|
| A | | |
| B | | |
| Bản này là hoàn chỉnh cho Mac chưa? | | |
