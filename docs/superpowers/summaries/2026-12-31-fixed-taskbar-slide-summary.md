[Thiết kế](../specs/2026-12-31-fixed-taskbar-slide-design.md) · [Kế hoạch](../plans/2026-12-31-fixed-taskbar-slide.md)

## Đã làm gì
- Trượt ngang toàn chiều rộng trong 300 ms, không pha mờ.
- Giữ vùng thanh Smooth bên ngoài cửa sổ chuyển cảnh.
- Dãy app vẫn cập nhật khi đổi desktop.
- Đã thử chuyển hai hướng, hai nấc và quay về desktop ban đầu.

## File chính
- slide.rs dịch hai ảnh cùng nhau.
- overlay.rs xác định vùng màn hình ngoài thanh.
- acts.rs điều phối hai lượt lấy ảnh và thời hạn dọn dẹp.

## Khác với plan
Không lệch.

## Còn dở / cần lưu ý
Trên build 19045, lớp tạm được loại khỏi ảnh chụp khi lấy khung hình đích. Có độ trễ trước khi trượt. Đã đo chuyển động trên màn chính, kiểm tra vòng đời lớp tạm ở cả hai màn hình. Chưa đo FPS.
