[Thiết kế](../specs/2026-12-31-bar-hover-design.md) · [Plan](../plans/2026-12-31-bar-hover.md)

## Đã làm gì

- Tách Start về trái, giữ vòng tài nguyên và ứng dụng ở giữa, đưa trạng thái và ô media về phải trên thanh ngang mặc định.
- Mở rộng tại chỗ khi trỏ vào ổ đĩa, RAM, CPU, media hoặc thông báo trên thanh.
- Giữ hành động bấm gốc và thêm công tắc Windows 10.

## File chính

- `crates/shell/src/layout.rs` phân vị trí theo ba vùng.
- `crates/shell/src/views/bar.rs` đo và vẽ hai trạng thái.
- `crates/shell/src/input.rs` theo dõi ô dưới chuột theo màn hình.
- `crates/shell/src/render.rs` cung cấp mẫu kiểm tra trực quan.

## Khác với plan

Thêm công tắc Windows 10 trong phần Bố cục để có thể tắt chế độ mới.

## Còn dở / cần lưu ý

779 bài đạt, 9 bài bỏ qua. Đã xem ảnh render, kiểm tra định dạng và Clippy, build release và khởi động trên Windows 10. Chưa thử trực tiếp từng thao tác chuột trên desktop. Màn hình hẹp có thể đẩy nhóm ứng dụng sang trái khi mở rộng.
