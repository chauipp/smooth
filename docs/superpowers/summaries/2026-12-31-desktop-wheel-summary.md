[Thiết kế](../specs/2026-12-31-desktop-wheel-design.md) · [Kế hoạch](../plans/2026-12-31-desktop-wheel.md)

## Đã làm gì
- Cuộn xuống sang phải, cuộn lên sang trái ngay cả khi thiếu chỉ số desktop trên Windows 10.
- Giới hạn vùng chuyển ở dãy app và nút AI trong bố cục Win10 mặc định.
- Giữ chỉnh âm lượng ở cụm trạng thái và media.
- Đã thay bản chạy sau khi sao lưu và quét Defender.

## File chính
- crates/shell/src/input.rs lọc vùng cuộn.
- crates/shell/src/acts.rs tính bước tương đối.
- README.md mô tả tùy chọn.

## Khác với plan
Không lệch so với phạm vi cập nhật theo khung đỏ.

## Còn dở / cần lưu ý
786 kiểm thử đạt, 9 bỏ qua. Chưa thử lăn chuột vật lý trên máy.
