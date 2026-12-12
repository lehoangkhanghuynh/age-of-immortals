# Age of Immortals — Bevy client

Client desktop Windows dùng Bevy và `bevy_egui`, có giao diện 2D prototype phong cách tiên hiệp với cảnh thành isometric và bản đồ lân cận được vẽ vector trực tiếp. Sau khi đăng nhập, client tải dữ liệu thật và hỗ trợ nâng cấp công trình, điều quân/nhận kết quả hành quân, huấn luyện quân, đăng/hủy/mua tin chợ. Hình ảnh hiện tại chưa dùng sprite hoàn chỉnh; các tính năng chưa có hình ảnh riêng vẫn có thể dùng phần hiển thị tạm. Client không tự tạo người chơi hay thành giả.

## Chạy

Khởi động PostgreSQL và server trước, sau đó chạy:

```powershell
cd client/AgeOfImmortals
cargo run
```

Nhập API URL trong cửa sổ (mặc định `http://localhost:8080`). Client dùng font hệ thống Windows để hiển thị tiếng Việt; nếu không tìm thấy font, trạng thái sẽ báo lỗi và giao diện dùng font mặc định. Yêu cầu HTTP chạy trên worker riêng để không chặn Bevy main thread; API URL và JWT chỉ lưu trong bộ nhớ. Mọi thao tác chỉ áp dụng cho thành của tài khoản đang đăng nhập; chi phí, số quân, quyền sở hữu và thời gian đều được server kiểm tra.
