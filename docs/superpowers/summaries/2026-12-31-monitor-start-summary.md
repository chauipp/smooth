[Spec](../specs/2026-12-31-monitor-start-design.md) · [Plan](../plans/2026-12-31-monitor-start.md)

## Đã làm gì
- Dải Lụa hiện và tự ẩn trên cả màn hình ngang và dọc.
- Nút bên trái nở thành menu Start và thu về khi đóng.
- Đã kiểm tra đổi desktop và quay lại, phím Windows trên màn hình chính và nút Start trên màn hình phụ.

## File chính
- crates/shell/src/app.rs gửi sự kiện cho mọi màn hình có Smooth.
- crates/core/src/config.rs chọn nút Start làm vị trí mặc định.
- crates/shell/src/overlay.rs kiểm thử vị trí mặc định và tùy chọn cũ.

## Khác với plan
Không lệch.

## Còn dở / cần lưu ý
Cấu hình đã lưu được ưu tiên. Máy đang dùng đã chuyển sang tùy chọn button.
