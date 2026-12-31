[Spec](../specs/2026-12-31-wheel-strip-design.md) · [Plan](../plans/2026-12-31-wheel-strip.md)

## Đã làm gì
- Khoảng trống giữa Start và cụm hệ thống nhận cuộn để đổi desktop.
- Các vòng ổ đĩa, RAM và CPU dùng cùng cách cuộn với dãy ứng dụng.
- Đã thử trên hai màn hình và quay lại desktop ban đầu.

## File chính
- overlay.rs tính vùng nhận chuột theo vị trí các nút từng màn hình.
- input.rs xử lý cuộn trên khoảng trống và vòng chỉ số.

## Khác với plan
Không lệch.

## Còn dở / cần lưu ý
Khoảng trống thuộc vùng nhận chuột của Smooth khi bật cuộn desktop. Một lần thử đầu trên vòng ổ đĩa không đổi desktop, hai lần thử lại đều đạt.
