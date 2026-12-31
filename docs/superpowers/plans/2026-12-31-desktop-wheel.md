# Desktop wheel implementation plan

**Goal** Chuyển desktop theo hướng lăn kể cả khi Windows 10 không báo desktop hiện tại.
**Architecture** Tách tính bước cuộn khỏi chọn theo chỉ số. Dùng desks::go và bộ lọc Steps hiện có.
**Tech Stack** Rust, Win32, Windows 10 22H2 x64.

[Thiết kế](../specs/2026-12-31-desktop-wheel-design.md)

- [x] Task 1: Kiểm tra và sửa hướng cuộn
  - [x] Tại crates/shell/src/acts.rs chạy cargo test -p smooth-shell desktop_wheel với chỉ số mặc định, xác nhận lăn lên bị chặn rồi bỏ giới hạn cho Win10 và chạy lại. Giữ chọn theo tên và giới hạn Win11.
- [x] Task 2: Giới hạn theo khung đỏ
  - [x] Chạy kiểm thử desktop_wheel_zone trong crates/shell/src/input.rs trước và sau khi giới hạn vùng nhận cuộn Win10 ở Apps và Ai.
- [x] Task 3: Kiểm tra bản phát hành
  - [x] Chạy cargo test --workspace, fmt, clippy, build release, quét Defender, sao lưu, thay bản chạy và kiểm tra tiến trình.

## Kết quả
[Tổng kết](../summaries/2026-12-31-desktop-wheel-summary.md)
