[Spec](../specs/2026-12-31-desktop-buttons-design.md) · [Plan](../plans/2026-12-31-desktop-buttons.md)

## Đã làm gì

- Ctrl + Back/Forward dùng chung đường chuyển desktop với con lăn.
- Có công tắc trong Bar.
- Bấm ngoài bảng tài nguyên để đóng.
- Đã cài thử và dừng riêng script. 793 test đạt, 9 bỏ qua.

## File chính

- win.rs nhận sự kiện chuột.
- app.rs xác định vùng bấm và điều phối chuyển desktop.
- config.rs và views/settings.rs quản lý công tắc.

## Khác với plan

Không lệch.

## Còn dở / cần lưu ý

Giữ nguyên startup của script. Đã kiểm tra desktop 1 → 2 → 1 và mở rồi đóng CPU trên máy. Bản cũ ở target/release/smooth-before-buttons.exe.
