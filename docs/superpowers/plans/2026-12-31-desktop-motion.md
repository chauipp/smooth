# Desktop motion implementation plan

**Goal** Cuộn đổi desktop với chuyển cảnh 200 ms.
**Architecture** Bộ đếm nấc dùng timer hiện có. COM chọn desktop, Windows Composition vẽ ảnh tạm.
**Tech Stack** Rust, Win32, Windows 10 19045.

[Thiết kế](../specs/2026-12-31-desktop-motion-design.md)

- [x] Task 1: Gom nấc và xác định đích
  - [x] Kiểm thử desktop_wheel trong acts.rs, kiểm tra COM đọc được desktop trong desks.rs.
- [x] Task 2: Chuyển cảnh
  - [x] Nối timer ở app.rs và lớp ảnh trong overlay.rs, chạy cargo test --workspace, fmt và clippy.
- [x] Task 3: Xác minh bản release
  - [x] Sao lưu, cài đặt, thử chuyển và quay lại rồi xác nhận không còn lớp ảnh.

## Kết quả
[Tổng kết](../summaries/2026-12-31-desktop-motion-summary.md)
