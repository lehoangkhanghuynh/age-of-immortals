# Age of Immortals

Game chiến thuật xây thành + chinh phục bản đồ, **online nhiều người chơi**, bối cảnh **tu tiên**.

Vòng lặp cốt lõi: thu tài nguyên → nâng cấp công trình → huấn luyện quân → săn yêu thú / thu thập mỏ → giao dịch ở **Chợ Linh Thú** → mạnh hơn.

> Thiết kế chi tiết xem [`CLAUDE.md`](./CLAUDE.md). Luật chung của project xem [`RULES.md`](./RULES.md).

---
[![Architecture diagram of lehoangkhanghuynh/age-of-immortals](https://gitdiagram.com/lehoangkhanghuynh/age-of-immortals/diagram.png)](https://gitdiagram.com/lehoangkhanghuynh/age-of-immortals?utm_source=readme&utm_medium=picture)
## Tech stack

| Thành phần | Công nghệ | Ghi chú |
|---|---|---|
| Ngôn ngữ server | **Rust** (edition 2024) | |
| Web framework | **axum** | REST API |
| Async runtime | **tokio** | |
| Truy cập database | **sqlx** | SQL thật, có migration |
| Database | **PostgreSQL 16** | chạy bằng Docker |
| Serialize | **serde**, **serde_json** | JSON |
| Cấu hình | **dotenvy** (`.env`) | |
| Log | **tracing**, **tracing-subscriber** | |
| Xử lý lỗi | **anyhow** | |
| Client | **Bevy (Rust)** | ứng dụng desktop Windows, gọi server qua REST |
| Hạ tầng dev | **Docker Desktop** | |

Đã có xác thực JWT (`jsonwebtoken`) và băm mật khẩu bằng `argon2`. Dự kiến thêm WebSocket của axum (đẩy sự kiện).

---

## Yêu cầu cài đặt

| Công cụ | Kiểm tra | Cài đặt (Windows) |
|---|---|---|
| Rust (cargo) | `cargo --version` | `winget install Rustlang.Rustup` |
| Visual Studio Build Tools (C++) | trình cài Rust sẽ nhắc | cần để compile trên Windows |
| Docker Desktop | `docker --version` | tải từ docker.com, bật WSL 2 |
| Git | `git --version` | Git for Windows |

---

## Cấu trúc thư mục

```
age-of-immortals/
├── README.md
├── CLAUDE.md                  # Thiết kế game, kiến trúc, tiến độ
├── RULES.md                   # Luật chung của project
├── docker-compose.yml         # PostgreSQL cho môi trường dev
├── .gitignore
├── dev-dashboard/
│   └── index.html             # Dashboard web local để thử API
├── server/                    # Server Rust
│   ├── Cargo.toml
│   ├── .env                   # Cấu hình cục bộ (KHÔNG commit)
│   ├── migrations/
│   │   ├── 0001_init.sql      # Tạo bảng nền tảng
│   │   ├── 0002_world_expeditions.sql
│   │   ├── 0003_market_transactions.sql
│   │   ├── 0004_army_training.sql
│   │   ├── 0005_research_and_training_halls.sql
│   │   ├── 0006_companions_inventory_chat.sql
│   │   └── 0007_mining_hospital_mail.sql
│   └── src/
│       ├── main.rs            # Khởi động server, khai báo routes
│       ├── auth.rs            # Đăng ký, đăng nhập, xác thực JWT, /api/me
│       ├── buildings.rs       # Routes công trình
│       ├── world.rs           # Routes bản đồ, quân và hành quân
│       ├── market.rs          # Routes Chợ Linh Thú
│       ├── training.rs        # Routes huấn luyện quân
│       ├── training_service.rs # Logic huấn luyện quân
│       ├── research.rs        # Routes nghiên cứu
│       ├── research_service.rs # Logic nghiên cứu
│       └── error.rs           # Lỗi API
└── client/
    └── AgeOfImmortals/        # Bevy desktop client với giao diện game 2D thử nghiệm
        ├── Cargo.toml
        ├── Assets/
        │   ├── city_hotspots.json # Vùng bấm và vầng sáng của cảnh thành
        │   └── world/         # city_bg.png, lớp mây, glow/spark và sprite runtime
        ├── assets_src/
        │   └── svg/           # Nguồn SVG
        ├── preview/
        │   ├── scene_mockup.webp
        │   └── sprites_overview.png
        └── src/               # api.rs, models.rs, ui.rs, world.rs
```

---

## Cấu hình

### Database (`docker-compose.yml`)

| Thông số | Giá trị (chỉ dùng cho dev) |
|---|---|
| Image | `postgres:16` |
| Database | `immortals` |
| User | `immortals` |
| Password | `immortals` |
| Cổng | `5432` |
| Volume | `dbdata` |

### Server (`server/.env`)

```env
DATABASE_URL=postgres://immortals:immortals@localhost:5432/immortals
JWT_SECRET=replace-with-a-random-secret-at-least-32-characters
```

| Biến | Ý nghĩa |
|---|---|
| `DATABASE_URL` | Chuỗi kết nối PostgreSQL |
| `JWT_SECRET` | Khóa ký JWT, bắt buộc dài ít nhất 32 ký tự; tạo giá trị ngẫu nhiên riêng cho môi trường local |

Cổng server hiện đặt cứng là **8080** trong `main.rs`.

> File `.env` nằm trong `.gitignore`, không commit. Mật khẩu ở trên chỉ dùng cho máy cá nhân, không dùng khi triển khai thật.

---

## Chạy dự án

```powershell
# 1. Bật PostgreSQL (ở thư mục gốc)
docker compose up -d

# 2. Chạy server
cd server
cargo run
```

Lần đầu compile sẽ lâu vài phút. Server tự chạy migration khi khởi động.

**Kiểm tra:** mở `http://localhost:8080/health`, kết quả đúng là:
```json
{"status":"ok"}
```

Mở `http://localhost:8080/` để dùng dashboard local: đăng nhập/đăng ký, xem thành, tài nguyên, công trình, quân đội, bản đồ gần thành, gửi hành quân, nhận kết quả và giao dịch ở Chợ Linh Thú. Dashboard được nhúng trực tiếp vào server, không cần cài thêm thư viện frontend. Token chỉ được giữ trong bộ nhớ trang.

### Bevy client 2D thử nghiệm

Mở PowerShell ở thư mục gốc rồi chạy:

```powershell
cd client/AgeOfImmortals
cargo run
```

Nhập API URL (mặc định `http://localhost:8080`) trong cửa sổ Bevy. Sau khi đăng nhập, client hiển thị giao diện 2D phong cách tiên hiệp; cảnh thành dùng ảnh nền `client/AgeOfImmortals/Assets/world/city_bg.png` cùng mây trôi, vầng sáng và hạt sáng, có thể kéo chuột và lăn chuột để di chuyển/phóng to; vùng bấm công trình cấu hình trong `client/AgeOfImmortals/Assets/city_hotspots.json`. SVG gốc nằm trong `client/AgeOfImmortals/assets_src/svg/`, sprite PNG runtime trong `Assets/world/`. Bấm Kiếm Các, Pháp Các hoặc Thể Tu Đường để mở nơi chỉ huấn luyện đúng loại quân tương ứng; server cũng xác thực nhà và loại quân. Bấm Tàng Kinh Các để mở bảng nghiên cứu, Bệnh Viện để xem quân bị thương, hoặc nút thư ở góc dưới bên phải để mở Hộp Thư. Nút quả địa cầu ở góc dưới bên phải cảnh thành để xem bản đồ thế giới; nút hình thành ở cùng vị trí trên bản đồ sẽ đưa bạn về thành. Đây vẫn là đồ họa prototype. Client hỗ trợ đăng ký/đăng nhập và các thao tác nâng cấp, hành quân, huấn luyện, nghiên cứu, giao dịch qua API; yêu cầu HTTP chạy trên worker riêng và token chỉ được giữ trong bộ nhớ. Xem thêm [client/AgeOfImmortals/README.md](./client/AgeOfImmortals/README.md).

### Lệnh thường dùng

| Lệnh | Tác dụng |
|---|---|
| `cargo run` | Chạy server |
| `cargo build --release` | Build bản tối ưu |
| `cargo test` | Chạy test |
| `cargo fmt` | Format code |
| `cargo clippy` | Kiểm tra lỗi và gợi ý code |
| `docker compose down` | Tắt database (giữ dữ liệu) |
| `docker compose down -v` | Tắt và **xóa** dữ liệu database |

---

## API hiện có

| Method | Đường dẫn | Mô tả |
|---|---|---|
| GET | `/` | Dashboard web local để quản lý/thử API |
| GET | `/health` | Kiểm tra server và kết nối database; không cần JWT |
| POST | `/api/auth/register` | Tạo tài khoản, thành phố, tài nguyên ban đầu và công trình khởi đầu |
| POST | `/api/auth/login` | Đăng nhập, trả về JWT |
| GET | `/api/me` | Trả về tài khoản, thành phố và tài nguyên; cần `Authorization: Bearer <token>` |
| GET | `/api/buildings` | Liệt kê công trình của người chơi; cần JWT |
| POST | `/api/buildings/{building_id}/upgrade` | Nâng cấp công trình của người chơi; cần JWT, không cần request body |
| GET | `/api/armies` | Xem quân sẵn sàng của thành; cần JWT |
| GET | `/api/map` | Liệt kê các mỏ/yêu thú gần thành; cần JWT |
| GET | `/api/expeditions` | Liệt kê tối đa 20 đợt hành quân gần nhất; cần JWT |
| POST | `/api/expeditions` | Gửi quân đi thu thập hoặc săn yêu thú; cần JWT |
| POST | `/api/expeditions/{expedition_id}/claim` | Nhận thưởng và hoàn quân sau khi trở về; cần JWT |
| GET | `/api/market` | Liệt kê tối đa 100 tin đăng đang hoạt động; cần JWT |
| POST | `/api/market/listings` | Ký gửi tài nguyên và tạo tin đăng; cần JWT |
| POST | `/api/market/listings/{listing_id}/buy` | Mua trọn tin đăng; cần JWT |
| POST | `/api/market/listings/{listing_id}/cancel` | Hủy tin của mình và hoàn hàng ký gửi; cần JWT |
| GET | `/api/training` | Liệt kê các đợt huấn luyện của người chơi; cần JWT |
| POST | `/api/training` | Bắt đầu huấn luyện tại nhà tương ứng (`building_id`, `unit_type`, `unit_count`); cần JWT |
| POST | `/api/training/{training_id}/claim` | Nhận quân sau khi huấn luyện hoàn tất; cần JWT |
| GET | `/api/research` | Xem cấp nghiên cứu và hàng đợi; cần JWT |
| POST | `/api/research` | Bắt đầu nâng cấp một nhánh nghiên cứu; cần JWT |
| POST | `/api/research/{research_id}/claim` | Nhận nghiên cứu hoàn tất; cần JWT |
| GET | `/api/heroes` | Xem tướng trong thành; cần JWT |
| POST | `/api/heroes/recruit` | Chiêu mộ tướng tại Tòa Chiêu Mộ; cần JWT |
| GET | `/api/spirit-beasts` | Xem linh thú trong thành; cần JWT |
| GET | `/api/inventory` | Xem tài nguyên, vật phẩm, tướng và linh thú; cần JWT |
| GET | `/api/chat` | Xem 100 tin nhắn toàn server gần nhất; cần JWT |
| POST | `/api/chat` | Gửi tin nhắn toàn server (1–300 ký tự); cần JWT |
| GET | `/api/mail` | Xem thư, trạng thái quân bị thương và ticket CSKH; cần JWT |
| POST | `/api/mail/{mail_id}/read` | Đánh dấu thư đã đọc; cần JWT |
| POST | `/api/mail/support` | Tạo ticket hỗ trợ CSKH; cần JWT |

Đăng ký và đăng nhập nhận JSON gồm `username` (3–20 ký tự, chỉ chữ/số/dấu gạch dưới) và `password` (8–128 ký tự). Dashboard ở `/` là giao diện phát triển local. Bevy client hỗ trợ đăng nhập, hành quân kèm tướng/linh thú, chiêu mộ, túi trữ vật và chat; mọi yêu cầu thay đổi dữ liệu đều được máy chủ xác thực và xử lý.

Tướng chiêu mộ tại Tòa Chiêu Mộ với giá 100 `LINH_THACH` (tối đa 10 mỗi thành). Thắng săn yêu thú sẽ thu phục một Linh thú cùng cấp/hệ và nhận một Yêu đan. Tướng và Linh thú có thể theo một hành quân mỗi lần. Chat dùng REST polling khi cửa sổ chat mở, giới hạn 300 ký tự và giữ 100 tin mới nhất.

### Đào mỏ, thương tích và Hộp Thư

Mỏ có cấp 1–10. Máy chủ tự lấy lượng tối đa theo sức chứa đội quân và tính thời gian đào `ceil(số lượng × 60 / (tổng số lính × 100 × cấp mỏ))`, tối thiểu 10 giây. Khi săn thắng, 10% quân bị thương; khi thua, 30%. Quân không chết vĩnh viễn và tự hồi sau 10 phút; mỗi cấp Bệnh Viện giảm thời gian hồi 5%. Hồi phục được xử lý khi xem quân hoặc bắt đầu hành quân.

Nút thư ở góc dưới bên phải mở Hộp Thư với các danh mục Hệ Thống, Chiến Tích, Thông Báo và Hỗ trợ CSKH. Báo cáo hành quân và thư hệ thống được lưu trong hộp thư; biểu mẫu hỗ trợ tạo ticket để nhân viên CSKH xử lý. MVP chưa có giao diện nhân viên phản hồi ticket.

### Cân bằng nâng cấp công trình MVP

Chi phí tính theo cấp đích `n`: `LINH_COC = 25n²`, `LINH_MOC = 20n²`; từ cấp 5 thêm `QUANG_THIET = 50(n−4)²`, từ cấp 7 thêm `LINH_THACH = 25(n−6)²`, từ cấp 9 thêm `TINH_THE = 10(n−8)²`. Thời gian nâng cấp là `30n²` giây. Cấp tối đa là 10. Các công thức được khai báo trong `server/src/game_balance.rs`.

Khi bắt đầu nâng cấp, API trừ tài nguyên và đặt cấp đích ngay lập tức; `upgrade_finish_at` cho biết khi nào công trình hoàn tất. Trong lúc chờ, `is_upgrading` là `true` và không thể bắt đầu nâng cấp tiếp.

### Quân đội, bản đồ và hành quân MVP

Tài khoản mới bắt đầu với 20 quân mỗi loại: `SWORD_TU`, `SPELL_TU`, `BODY_TU`. Các thành đã tồn tại trước migration được bổ sung quân ban đầu một lần khi server khởi động. Bản đồ 200×200 được tạo node idempotent: mỏ có 1.000 đơn vị trữ lượng và hồi 100/giờ; yêu thú cấp 1–10 hồi sau một giờ khi bị đánh bại.

Ví dụ gửi 10 Kiếm tu đi tới node `42`:

```json
{
  "node_id": 42,
  "units": { "SWORD_TU": 10, "SPELL_TU": 0, "BODY_TU": 0 }
}
```

Server khóa quân và mục tiêu trong transaction, trừ quân/trữ lượng khi xuất phát, sau đó hoàn quân và ghi tài nguyên khi người chơi nhận kết quả. Tốc độ hành quân là 3.600/4.200/3.000 ô mỗi giờ (Kiếm tu/Pháp tu/Thể tu), tối thiểu 15 giây mỗi chiều. Thu thập mất 60 giây tại mỏ; săn mất 30 giây. Sức mạnh mỗi quân là 10; yêu thú có sức mạnh `100 × cấp`, thưởng thắng là `10 × cấp` Tinh thể. Mỗi quân mang tối đa 100 tài nguyên. Các hằng số nằm trong `server/src/game_balance.rs`.

`POST /api/expeditions` chỉ nhận quân còn sẵn sàng. Đợt hành quân phải về đến thành mới nhận kết quả; nhận kết quả lặp lại hoặc nhận trước thời gian sẽ bị từ chối.

### Huấn luyện quân MVP

Mỗi đợt huấn luyện gồm 1–100 quân cùng loại. Kiếm Các chỉ huấn luyện Kiếm tu, Pháp Các chỉ huấn luyện Pháp tu, Thể Tu Đường chỉ huấn luyện Thể tu; server yêu cầu `building_id` và từ chối nếu nhà không thuộc thành hoặc không khớp loại quân. Mỗi quân tốn 10 `LINH_COC` và 5 `LINH_MOC`, thời gian là 10 giây mỗi quân. Một thành chỉ có một đợt chưa nhận kết quả tại một thời điểm. Server trừ đủ tài nguyên trong transaction lúc bắt đầu; sau khi `finish_at` đến, người chơi gọi API nhận quân. Hằng số cân bằng nằm trong `server/src/game_balance.rs`. MVP chưa có tổn thất quân.

### Nghiên cứu MVP

Tàng Kinh Các mở hai nhánh nghiên cứu, mỗi thành chỉ có một nghiên cứu đang chờ nhận:

- **Khai Thác:** mỗi cấp tăng 5% sức chứa thu thập mỗi quân, tối đa +50%.
- **Cường Binh:** mỗi cấp tăng 5% sức mạnh quân khi săn yêu thú, tối đa +50%.

Nghiên cứu bắt đầu ở cấp 0, tối đa cấp 10. Cấp đích `n` dùng cùng công thức chi phí công trình (`LINH_COC = 25n²`, `LINH_MOC = 20n²`, thêm tài nguyên cao cấp theo các mốc cấp 5/7/9) và thời gian `30n²` giây. Server kiểm tra và trừ đủ tài nguyên trong transaction; hiệu ứng chỉ có hiệu lực sau khi nhận nghiên cứu hoàn tất. Cân bằng được cấu hình trong `server/src/game_balance.rs`.

### Chợ Linh Thú MVP

Chỉ `QUANG_THIET` và `TINH_THE` được bán; giá là số `LINH_THACH` nguyên cho mỗi đơn vị. Ví dụ tạo tin:

```json
{
  "resource_type": "QUANG_THIET",
  "quantity": 10,
  "price_per_unit": 25
}
```

Khi đăng bán, server khóa tài nguyên và trừ số hàng khỏi kho ngay trong transaction. Hủy tin chỉ người bán được phép và hoàn lại hàng. Người mua phải có đủ linh thạch, không thể tự mua tin của mình, và chỉ mua được trọn tin. Người mua trả tổng giá niêm yết; người bán nhận 95%, phần 5% còn lại bị hủy khỏi nền kinh tế (người bán chịu phí). Số dư linh thạch hỗ trợ phần lẻ để giữ chính xác mức phí. Giao dịch thành công được ghi vào `market_transactions`.

---

## Mô hình dữ liệu

| Bảng | Nội dung |
|---|---|
| `players` | Tài khoản người chơi |
| `cities` | Thành của người chơi (tọa độ trên bản đồ) |
| `resources` | Tài nguyên mỗi thành: số lượng, sản lượng/giờ, lần cập nhật cuối |
| `buildings` | Công trình, cấp độ, thời điểm nâng cấp xong |
| `army_units` | Số quân khả dụng theo thành và loại quân |
| `army_training` | Các đợt huấn luyện, thời gian hoàn tất và trạng thái nhận quân |
| `city_research` | Cấp từng nhánh nghiên cứu theo thành |
| `research_queue` | Nghiên cứu đang tiến hành và lịch sử nhận kết quả |
| `map_nodes` | Mỏ/yêu thú trên bản đồ, trữ lượng và thời điểm hồi phục |
| `expeditions` | Nhiệm vụ, thời gian hành quân và kết quả |
| `expedition_units` | Quân tham gia từng nhiệm vụ |
| `city_heroes` | Tướng thuộc từng thành |
| `city_spirit_beasts` | Linh thú đã thu phục |
| `inventory_items` | Vật phẩm có thể xếp chồng trong túi |
| `global_chat_messages` | 100 tin chat toàn server gần nhất |
| `market_listings` | Tin đăng bán ở Chợ Linh Thú |
| `market_transactions` | Lịch sử giao dịch, tổng tiền và phí bị hủy |

### Tài nguyên

| Tên | Mã | Tự sinh | Bán ở chợ |
|---|---|---|---|
| Linh cốc | `LINH_COC` | Có | Không |
| Linh mộc | `LINH_MOC` | Có | Không |
| Quặng thiết | `QUANG_THIET` | Không (mỏ trên map) | Có |
| Linh thạch | `LINH_THACH` | Không (mỏ trên map) | Là tiền tệ |
| Tinh thể | `TINH_THE` | Không (săn yêu thú) | Có |

---

## Nguyên tắc kiến trúc

1. **Server là nguồn sự thật.** Client chỉ gửi yêu cầu.
2. **Không tick từng người chơi.** Tài nguyên tính lười từ `amount + rate × (now − last_updated)`; xây dựng/hành quân lưu thời điểm hoàn thành.
3. **Mọi thay đổi tiền/hàng nằm trong một transaction**, khóa dòng khi nhiều người tranh cùng bản ghi.
4. Chi phí dùng nhiều loại tài nguyên, kiểm tra đủ tất cả trước khi trừ.

---

## Tiến độ

- [x] Thiết kế game MVP
- [x] Dựng môi trường: Rust + PostgreSQL (Docker)
- [x] Migration tạo bảng, endpoint `/health`
- [x] Đăng ký / đăng nhập (JWT), tự tạo thành phố và tài nguyên ban đầu
- [x] API xem thông tin người chơi, thành phố và tài nguyên (`GET /api/me`)
- [x] API xem và nâng cấp công trình (`GET /api/buildings`, `POST /api/buildings/{building_id}/upgrade`)
- [x] Dashboard web local để quản lý và thử API
- [x] Quân đội, bản đồ gần thành, thu thập mỏ và săn yêu thú
- [x] API huấn luyện quân theo lô và nhận quân sau khi hoàn tất
- [x] Ba nhà huấn luyện theo loại quân và nghiên cứu Khai Thác/Cường Binh có hiệu ứng server
- [x] Chợ Linh Thú: đăng/hủy tin, mua trọn tin, phí 5% và log giao dịch
- [x] Bevy client desktop: đăng nhập, thao tác nâng cấp/hành quân/huấn luyện/chợ và giao diện prototype phong cách tiên hiệp
- [x] Cảnh thành Bevy dùng ảnh nền toàn cảnh `Assets/world/city_bg.png` với kéo/zoom, mây trôi, vầng sáng, hạt sáng và vùng bấm trong `Assets/city_hotspots.json`
- [x] Tướng, Linh thú, Túi trữ vật và chat toàn server; gán đồng hành khi gửi hành quân

---

## Xử lý sự cố thường gặp

| Lỗi | Cách xử lý |
|---|---|
| `docker : The term 'docker' is not recognized` | Cài Docker Desktop, khởi động lại máy, mở PowerShell mới |
| `connection refused` khi chạy server | Chưa bật database: chạy `docker compose up -d` |
| Lỗi thiếu `DATABASE_URL` hoặc `JWT_SECRET` | Tạo file `server/.env` với cả hai biến như phần Cấu hình |
| `linker 'link.exe' not found` | Cài Visual Studio Build Tools (C++) |
| Build chậm / lỗi khóa file khi repo nằm trong OneDrive | Tạm dừng đồng bộ OneDrive hoặc dời repo ra `C:\dev` |


