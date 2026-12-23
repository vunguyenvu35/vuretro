---
id: REF-FRONT
status: draft
date: 2026-12-23
author-role: pm
sources: docs/06-governance/process.md, the eight chapter files of the reference document (2026-12-23-reference-ch1..ch8)
links: docs/presentation/vuretro-reference-2026-12-23.docx, docs/06-governance/reports/pm/2026-12-23-reference-appendix-a.md, scripts/docs-reference/build.sh
---
# Thông tin tài liệu

## Phiên bản

| Phiên bản | Ngày | Trạng thái | Nội dung |
|---|---|---|---|
| v0.1 | 2026-12-23 | draft — chưa được stakeholder duyệt | Bản biên soạn đầu tiên, từ nhánh `main` tại commit `68672eb`, gồm tám chương do các vai trò viết ngày 2026-12-23 và Phụ lục A do PM tổng hợp |

Tài liệu này là bản đối chiếu, không phải tài liệu gốc. Tài liệu gốc vẫn nằm trong kho mã (thư mục `docs/` và các tệp dữ liệu); khi bản đối chiếu và tài liệu gốc khác nhau, tài liệu gốc là nguồn. Tại thời điểm biên soạn, tám tệp chương chưa được commit vào `main`; nội dung tài liệu gốc được các vai trò đọc tại commit `68672eb`.

## Phạm vi

Bản đối chiếu tổng hợp **tài liệu nền** của dự án: tổng quan và kế hoạch, yêu cầu, kiến thức miền, kiến trúc, thiết kế giao diện, chất lượng, triển khai và hướng dẫn sử dụng, quản trị. Các báo cáo kiểm thử và báo cáo bàn giao không được chép lại từng tệp; chương 6 và chương 7 tóm tắt chúng theo hạng mục.

## Chương, vai trò viết và tệp nguồn

Mỗi chương do vai trò sở hữu mảng đó viết, theo bảng phân quyền trong `docs/06-governance/process.md`. PM chỉ ghép các chương, thêm phần này và Phụ lục A, và chỉ sửa định dạng Markdown để hiển thị đúng (thêm dòng trống quanh bảng, bỏ front matter và dòng `Role:`); nội dung các chương giữ nguyên.

| Chương | Vai trò viết | Tệp nguồn trong kho |
|---|---|---|
| 1. Tổng quan dự án và kế hoạch | PM | `docs/06-governance/reports/pm/2026-12-23-reference-ch1-overview.md` |
| 2. Yêu cầu nghiệp vụ | BA | `docs/01-business-analysis/reports/ba/2026-12-23-reference-ch2-requirements.md` |
| 3. Kiến thức miền và quy tắc kỹ thuật | Domain expert | `docs/01-business-analysis/reports/domain-expert/2026-12-23-reference-ch3-domain.md` |
| 4. Kiến trúc hệ thống | TA | `docs/02-architecture/reports/ta/2026-12-23-reference-ch4-architecture.md` |
| 5. Thiết kế giao diện | Designer | `docs/03-design/reports/designer/2026-12-23-reference-ch5-design.md` |
| 6. Chất lượng và kiểm thử | Tester | `docs/05-quality/reports/tester/2026-12-23-reference-ch6-quality.md` |
| 7. Triển khai, phát hành và hướng dẫn sử dụng | Engineer | `docs/08-implementation/reports/engineer/2026-12-23-reference-ch7-implementation.md` |
| 8. Quản trị dự án | PM | `docs/06-governance/reports/pm/2026-12-23-reference-ch8-governance.md` |
| Phụ lục A. Tổng hợp điểm lệch và câu hỏi chờ quyết định | PM | biên soạn trong bản này, từ mục cuối của tám chương |

## Cách đọc

- **Dòng "Nguồn:"** (chữ nghiêng, màu xám) đứng cuối mỗi mục, liệt kê các tệp mà mục đó được tóm tắt từ. Đường dẫn tính từ thư mục gốc của kho mã (ví dụ `docs/01-business-analysis/SRS.md`). Muốn kiểm một điểm, mở tệp được nêu.
- **Mục "Điểm lệch và khoảng trống"** ở cuối mỗi chương ghi lại chỗ các tài liệu nói khác nhau, chỗ tài liệu khác với mã trên `main`, và chỗ còn thiếu. Các mục này chỉ là sổ ghi nhận: không tài liệu gốc nào được sửa và không điểm nào được quyết định khi lập bản đối chiếu.
- **"Chưa có trong tài liệu"** nghĩa là tài liệu gốc không nói đến điểm đó; bản đối chiếu không tự điền.
- **"Chưa kiểm chứng"** nghĩa là điều đó được ghi từ tài liệu hoặc từ việc đọc mã, chưa được chạy thử. Khi viết các chương, không vai trò nào chạy lệnh build hay test.
- Mã định danh (REQ-…, CD-…, ADR-…, tên tệp, tên lệnh) giữ nguyên tiếng Anh như trong tài liệu gốc.
- Quyết định về phạm vi, ưu tiên, mặc định và phát hành thuộc về stakeholder. Các câu hỏi còn mở được gom ở Phụ lục A.
