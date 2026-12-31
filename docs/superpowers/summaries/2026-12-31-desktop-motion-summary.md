[Thiết kế](../specs/2026-12-31-desktop-motion-design.md) · [Kế hoạch](../plans/2026-12-31-desktop-motion.md)

## Đã làm gì
- Cuộn trên nhóm app chuyển thẳng đến desktop đích trên build 19045.
- Ảnh cũ trượt ngắn và mờ trong 200 ms bên dưới thanh Smooth.
- Gộp nấc liên tiếp, triệt tiêu khi đảo chiều trước khi chuyển.
- Đọc ảnh trên luồng nền, dọn lớp tạm sau khi chuyển.

## File chính
- desks.rs chọn desktop đích bằng COM.
- image.rs lấy khung hình trong bộ nhớ.
- acts.rs, app.rs và jobs.rs điều phối sự kiện, giới hạn thời gian chờ.
- overlay.rs vẽ chuyển cảnh từng màn hình.

## Khác với plan
Đưa đọc ảnh ra luồng nền sau khi đo trên hai màn hình.

## Còn dở / cần lưu ý
Giao diện COM nội bộ chỉ dùng trên build 19045. Phím tắt dự phòng giới hạn nhịp. Đã thử một nấc, hai nấc và đảo chiều bằng sự kiện con lăn trên hai màn hình. Windows báo đổi desktop sau 158–165 ms. Chưa đo FPS.
