# Age of Immortals — Bevy client

Client desktop Windows dùng Bevy và `bevy_egui`, có giao diện 2D prototype phong cách tiên hiệp. Cảnh thành hiển thị ảnh mockup WebP toàn cảnh tại `Assets/world/scene_mockup.webp`, giữ đúng tỉ lệ và có vùng bấm phủ lên công trình. Bản tham khảo `preview/scene_mockup.webp` và ảnh tổng quan `preview/sprites_overview.png`; khi thay mockup, cần đồng bộ bản runtime trong `Assets/world/`. Các sprite PNG riêng nằm trong `Assets/world/`, SVG gốc ở `assets_src/svg/`. Logo được nhúng từ `dev-dashboard/assets/logo.png`. Sau khi đăng nhập, client tải dữ liệu thật và hỗ trợ nâng cấp công trình, điều quân/nhận kết quả hành quân, huấn luyện quân, nghiên cứu, đăng/hủy/mua tin chợ, chiêu mộ tướng, xem Túi trữ vật và Linh thú, cùng chat toàn server. Có thể chọn tướng/Linh thú đi theo hành quân; chiến thắng khi săn yêu thú thu phục Linh thú. Kiếm Các chỉ huấn luyện Kiếm tu, Pháp Các chỉ huấn luyện Pháp tu, Thể Tu Đường chỉ huấn luyện Thể tu; server xác thực loại nhà và quân. Bấm Tòa Chiêu Mộ để mở bảng chiêu mộ. Các nút Tướng, Túi, Linh thú và Chat nằm ở góc dưới bên trái cảnh thành/bản đồ; nút quả địa cầu ở góc dưới bên phải cảnh thành mở bản đồ, nút hình thành cùng vị trí trên bản đồ đưa người chơi về thành. Bấm Tàng Kinh Các để mở nghiên cứu. Khi phân phối client, cần kèm thư mục `Assets/` cạnh ứng dụng. Client không tự tạo người chơi hay thành giả.

## Chạy

Khởi động PostgreSQL và server trước, sau đó chạy:

```powershell
cd client/AgeOfImmortals
cargo run
```

Nhập API URL trong cửa sổ (mặc định `http://localhost:8080`). Client dùng font hệ thống Windows để hiển thị tiếng Việt; nếu không tìm thấy font, trạng thái sẽ báo lỗi và giao diện dùng font mặc định. Yêu cầu HTTP chạy trên worker riêng để không chặn Bevy main thread; API URL và JWT chỉ lưu trong bộ nhớ. Mọi thao tác chỉ áp dụng cho thành của tài khoản đang đăng nhập; chi phí, số quân, quyền sở hữu và thời gian đều được server kiểm tra.

Hộp Thư nằm ở góc dưới bên phải cảnh thành và bản đồ, gồm các mục Hệ Thống, Chiến Tích, Thông Báo và Hỗ trợ CSKH. Bệnh Viện trong cảnh thành hiển thị quân đang bị thương và thời điểm hồi phục; bản đồ hiển thị cấp mỏ và thời lượng đào do server tính.
