[Spec](../specs/2026-12-31-silk-design.md) · [Plan](../plans/2026-12-31-silk.md)

## Đã làm gì
- Dải Lụa hiện ở giữa phía dưới màn hình chính.
- Vệt sáng theo desktop thực tế và tự ẩn sau một giây.
- Đã thử chuyển từ desktop 1 sang 2, kiểm tra tự ẩn và quay về 1.

## File chính
- crates/platform/src/desks.rs theo dõi desktop theo phiên Windows.
- crates/shell/src/silk.rs vẽ và điều khiển chuyển động.
- crates/shell/src/app.rs và overlay.rs nối sự kiện với lớp hiển thị.

## Khác với plan
Không lệch.

## Còn dở / cần lưu ý
Dải chỉ báo dùng chung quy tắc ẩn khi toàn màn hình với taskbar.
