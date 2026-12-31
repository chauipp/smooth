[Thiết kế](../specs/2026-12-31-hover-stability-design.md) · [Plan](../plans/2026-12-31-hover-stability.md)

## Đã làm gì

- Chờ 150 ms trước khi mở số liệu, 90 ms trước khi thu gọn.
- Dùng khoảng trống bên trái để hạn chế dịch hàng ứng dụng.
- Cập nhật khung và chữ cùng lúc khi đổi kích thước vòng trên thanh.

## File chính

- `input.rs` và `app.rs` xử lý thời gian chờ, hoãn thay đổi trong khi bấm.
- `layout.rs` tính vị trí và kiểm tra vùng trỏ trên thanh đông ứng dụng.
- `overlay.rs` đồng bộ kích thước nền với nội dung mới.

## Khác với plan

Bổ sung kiểm thử 40 ứng dụng ở 59 chiều rộng sau khi tái hiện lỗi vùng trỏ tại 1017 px.

## Còn dở / cần lưu ý

782 bài đạt, 9 bài bỏ qua. Đã xem ảnh render và xác nhận bản release khởi động. Chưa thử lại chính xác đường chuột trong video. Khi thiếu chỗ, thanh có thể cần thu bớt ứng dụng vào menu.
