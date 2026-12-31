# Fixed taskbar slide implementation plan

**Goal** Giữ vị trí Start và cụm trạng thái trong khi trượt qua desktop.
**Architecture** Tách vùng chuyển cảnh khỏi taskbar, dịch hai ảnh cạnh nhau trong cùng một lớp.
**Tech Stack** Rust, Windows Composition, Windows 10 19045.

[Thiết kế](../specs/2026-12-31-fixed-taskbar-slide-design.md)

- [x] Task 1: So sánh với slide mặc định
  - [x] Đo biến động ở Start, giữa và cụm trạng thái khi đổi desktop bằng phím tắt.
- [x] Task 2: Tách cửa sổ chuyển cảnh
  - [x] Dùng slide.rs và overlay.rs cho vùng hiển thị, acts.rs cho hai lượt lấy ảnh.
- [x] Task 3: Xác minh
  - [x] Chạy kiểm thử, kiểm tra chuyển động hai hướng và quay lại màn hình ban đầu.

## Kết quả
[Tổng kết](../summaries/2026-12-31-fixed-taskbar-slide-summary.md)
