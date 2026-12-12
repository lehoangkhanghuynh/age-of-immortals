# Age of Immortals

Game chiến thuật xây thành + chinh phục bản đồ, **online nhiều người chơi**, bối cảnh **tu tiên**, lối chơi tương tự Rise of Kingdoms.

Vòng lặp cốt lõi: thu tài nguyên → nâng cấp công trình → huấn luyện quân → săn yêu thú / thu thập mỏ → giao dịch ở **Chợ Linh Thú** → mạnh hơn.

> Thiết kế chi tiết xem [`CLAUDE.md`](./CLAUDE.md). Luật chung của project xem [`RULES.md`](./RULES.md).

---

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
│   │   └── 0004_army_training.sql
│   └── src/
│       ├── main.rs            # Khởi động server, khai báo routes
│       ├── auth.rs            # Đăng ký, đăng nhập, xác thực JWT, /api/me
│       ├── buildings.rs       # Routes công trình
│       ├── world.rs           # Routes bản đồ, quân và hành quân
│       ├── market.rs          # Routes Chợ Linh Thú
│       ├── training.rs        # Routes huấn luyện quân
│       ├── training_service.rs # Logic huấn luyện quân
│       └── error.rs           # Lỗi API
└── client/
    └── AgeOfImmortals/        # Bevy desktop client với giao diện game 2D thử nghiệm
        ├── Cargo.toml
        └── src/               # api.rs, models.rs, ui.rs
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

Nhập API URL (mặc định `http://localhost:8080`) trong cửa sổ Bevy. Sau khi đăng nhập, client hiển thị giao diện 2D phong cách tiên hiệp, cảnh thành và bản đồ lân cận bằng hình vẽ vector/isometric tạo trực tiếp trong game. Đây vẫn là đồ họa prototype, chưa dùng sprite hoàn chỉnh; các tính năng chưa có hình ảnh riêng có thể tiếp tục dùng phần hiển thị tạm. Client hỗ trợ đăng ký/đăng nhập và các thao tác nâng cấp, hành quân, huấn luyện, giao dịch qua API; yêu cầu HTTP chạy trên worker riêng và token chỉ được giữ trong bộ nhớ. Xem thêm [client/AgeOfImmortals/README.md](./client/AgeOfImmortals/README.md).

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
| POST | `/api/auth/register` | Tạo tài khoản, thành phố, tài nguyên ban đầu và Tông Môn Đại Điện cấp 1 |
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
| POST | `/api/training` | Bắt đầu huấn luyện quân; cần JWT |
| POST | `/api/training/{training_id}/claim` | Nhận quân sau khi huấn luyện hoàn tất; cần JWT |

Đăng ký và đăng nhập nhận JSON gồm `username` (3–20 ký tự, chỉ chữ/số/dấu gạch dưới) và `password` (8–128 ký tự). Dashboard ở `/` là giao diện phát triển local. Bevy client hỗ trợ đăng nhập và các thao tác chính qua API; mọi yêu cầu thay đổi dữ liệu đều được máy chủ xác thực và xử lý.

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

Mỗi đợt huấn luyện gồm 1–100 quân cùng loại. Mỗi quân tốn 10 `LINH_COC` và 5 `LINH_MOC`, thời gian là 10 giây mỗi quân. Một thành chỉ có một đợt chưa nhận kết quả tại một thời điểm. Server trừ đủ tài nguyên trong transaction lúc bắt đầu; sau khi `finish_at` đến, người chơi gọi API nhận quân. Hằng số cân bằng nằm trong `server/src/game_balance.rs`. MVP chưa có tổn thất quân.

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
| `map_nodes` | Mỏ/yêu thú trên bản đồ, trữ lượng và thời điểm hồi phục |
| `expeditions` | Nhiệm vụ, thời gian hành quân và kết quả |
| `expedition_units` | Quân tham gia từng nhiệm vụ |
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
- [x] Chợ Linh Thú: đăng/hủy tin, mua trọn tin, phí 5% và log giao dịch
- [x] Bevy client desktop: đăng nhập, thao tác nâng cấp/hành quân/huấn luyện/chợ và giao diện prototype phong cách tiên hiệp

---

## Xử lý sự cố thường gặp

| Lỗi | Cách xử lý |
|---|---|
| `docker : The term 'docker' is not recognized` | Cài Docker Desktop, khởi động lại máy, mở PowerShell mới |
| `connection refused` khi chạy server | Chưa bật database: chạy `docker compose up -d` |
| Lỗi thiếu `DATABASE_URL` hoặc `JWT_SECRET` | Tạo file `server/.env` với cả hai biến như phần Cấu hình |
| `linker 'link.exe' not found` | Cài Visual Studio Build Tools (C++) |
| Build chậm / lỗi khóa file khi repo nằm trong OneDrive | Tạm dừng đồng bộ OneDrive hoặc dời repo ra `C:\dev` |
