# CLAUDE.md — Age of Immortals

> Đọc file này trước khi làm bất kỳ việc gì trong repo. Luật chung nằm ở [`RULES.md`](./RULES.md), phải tuân thủ cả hai file. Cấu hình và cách chạy xem [`README.md`](./README.md).

@RULES.md

## 1. Tổng quan

**Age of Immortals** là game chiến thuật xây thành + chinh phục bản đồ, online, nhiều người chơi chung một map. Bối cảnh **tu tiên**, lối chơi tương tự Rise of Kingdoms.

Vòng lặp cốt lõi: thu tài nguyên → nâng cấp công trình → huấn luyện quân → gửi quân đi thu thập / săn yêu thú → nhận phần thưởng → giao dịch ở Chợ Linh Thú → mạnh hơn.

## 2. Tech stack

| Phần | Công nghệ |
|---|---|
| Server | **Rust**, axum, tokio |
| Truy cập DB | **sqlx** (SQL thật + migration trong `server/migrations/`) |
| Database | PostgreSQL 16 (Docker) |
| Serialize / config / log | serde, serde_json, dotenvy, tracing, anyhow |
| Auth | JWT với `jsonwebtoken`, mật khẩu băm bằng `argon2` |
| Client | Bevy (Rust), desktop Windows gọi server qua REST |
| Dashboard dev | HTML/CSS/JavaScript tĩnh, được server phục vụ tại `/` |

## 3. Cấu trúc repo

```
age-of-immortals/
├── CLAUDE.md
├── RULES.md
├── README.md
├── docker-compose.yml
├── dev-dashboard/
│   └── index.html             # Dashboard web local để thử API
├── server/                    # Server Rust
│   ├── Cargo.toml
│   ├── .env                   # DATABASE_URL, JWT_SECRET (không commit)
│   ├── migrations/            # File .sql theo thứ tự: 0001_... đến 0004_...
│   └── src/
│       ├── main.rs            # Khởi động server và khai báo routes
│       ├── auth.rs            # Đăng ký, đăng nhập, xác thực JWT, /api/me
│       ├── buildings.rs       # Routes công trình
│       ├── world.rs           # Routes bản đồ, quân và hành quân
│       ├── market.rs         # Routes Chợ Linh Thú
│       ├── training.rs        # Routes huấn luyện quân
│       ├── training_service.rs # Logic huấn luyện quân
│       └── error.rs           # Lỗi API
└── client/
    └── AgeOfImmortals/        # Bevy desktop client với giao diện game 2D thử nghiệm
        ├── Cargo.toml
        └── src/               # api, models, ui
```

Server tách routes, services và models theo trách nhiệm; Bevy client tách API, models và UI theo module. Chạy server từ `server/`, chạy client từ `client/AgeOfImmortals/`; mỗi phần có manifest Cargo riêng.

## 4. Lệnh thường dùng

```powershell
docker compose up -d          # bật PostgreSQL (ở thư mục gốc)
cd server
cargo run                     # chạy server, cổng 8080, tự chạy migration
cargo test                    # test
cargo fmt                     # format
cargo clippy                  # kiểm tra
```

Database dev: `immortals` / user `immortals` / password `immortals`. `DATABASE_URL` và `JWT_SECRET` đặt trong `server/.env`. `JWT_SECRET` phải dài ít nhất 32 ký tự.

## 5. Thiết kế game (MVP)

### Tài nguyên

| Tên | Mã | Nguồn | Tự sinh | Bán ở chợ |
|---|---|---|---|---|
| Linh cốc | `LINH_COC` | Linh Điền trong thành | Có | Không |
| Linh mộc | `LINH_MOC` | Linh Mộc Viên trong thành | Có | Không |
| Quặng thiết | `QUANG_THIET` | Mỏ trên map | Không | Có |
| Linh thạch | `LINH_THACH` | Mỏ trên map, **là tiền tệ** | Không | Là đơn vị giá |
| Tinh thể | `TINH_THE` | Săn yêu thú | Không | Có |

Tinh thể là một loại quặng (nằm trong bảng `resources`, `rate_per_hour = 0`).

### Công trình

Tông Môn Đại Điện (Town Hall), Linh Điền, Linh Mộc Viên, Thiết Quặng Trường, Kiếm Các, Pháp Các, Thể Tu Đường, Tàng Bảo Các (kho), Giao Dịch Phường (mở Chợ Linh Thú). Cấp tối đa MVP: 10. Chi phí nâng cấp dùng **nhiều loại tài nguyên**: cấp thấp dùng tài nguyên cơ bản, cấp cao mới đòi quặng, linh thạch, tinh thể.

Chi phí và thời gian nâng cấp MVP được cấu hình trong `server/src/game_balance.rs`. Với cấp đích `n`: `LINH_COC = 25n²`, `LINH_MOC = 20n²`; từ cấp 5 thêm `QUANG_THIET = 50(n−4)²`, từ cấp 7 thêm `LINH_THACH = 25(n−6)²`, từ cấp 9 thêm `TINH_THE = 10(n−8)²`. Thời gian nâng cấp là `30n²` giây. Khi bắt đầu, cấp được chuyển sang cấp đích và `upgrade_finish_at` đánh dấu thời điểm hoàn tất; không thể bắt đầu lần nâng cấp tiếp theo trước thời điểm đó.

### Quân đội

Vòng khắc chế: **Kiếm tu → Pháp tu → Thể tu → Kiếm tu**. Sát thương ×1.5 khi khắc, ×0.75 khi bị khắc.

### Bản đồ

Lưới 200×200. Mỗi ô: trống, thành người chơi, mỏ tài nguyên, hoặc yêu thú. Mỏ có trữ lượng giới hạn và hồi lại sau một thời gian. Yêu thú cấp 1-10, thắng thì rớt tinh thể.

### Hành quân

Server tính `arrive_at = now + khoảng cách / tốc độ chậm nhất`. Lưu `arrive_at`, `return_at` trong DB.

MVP có API xem quân/bản đồ, gửi hành quân thu thập hoặc săn, nhận kết quả khi quân trở về, và huấn luyện quân. Mỗi thành bắt đầu với 20 quân mỗi loại; mỏ được trừ trữ lượng khi gửi quân, phần thưởng được cộng vào tài nguyên khi nhận kết quả. Huấn luyện tối đa 100 quân mỗi đợt; mỗi quân tốn 10 `LINH_COC` + 5 `LINH_MOC`, mất 10 giây. Mỗi thành chỉ có một đợt huấn luyện chưa nhận; khi hoàn tất, người chơi nhận quân qua API. Quân không bị tiêu hao.

### Chợ Linh Thú

- Chỉ bán `QUANG_THIET` và `TINH_THE`, định giá bằng `LINH_THACH`.
- Đăng bán thì hàng bị trừ khỏi kho ngay (ký gửi). Hủy tin thì hoàn lại.
- Phí 5% trên tổng tiền, người bán chịu, **bị hủy khỏi nền kinh tế** (chống lạm phát).
- Mua trọn tin đăng (chưa hỗ trợ mua một phần). Không được tự mua hàng của mình.

## 6. Nguyên tắc kiến trúc bắt buộc

1. **Server là nguồn sự thật.** Client chỉ gửi yêu cầu, server kiểm tra và tính toán.
2. **Không tick từng người chơi.** Tài nguyên lưu `amount` + `last_updated` + `rate_per_hour`, tính lười: `amount + rate × (now − last_updated)`. Xây dựng, huấn luyện, hành quân lưu `finish_at` / `arrive_at`.
3. **Chi phí là tập hợp nhiều loại tài nguyên**, phải kiểm tra đủ **tất cả** trước khi trừ (thiếu một loại là hủy hết, không trừ gì).
4. **Mọi thay đổi tiền/hàng nằm trong một transaction sqlx**, dùng `SELECT ... FOR UPDATE` khi nhiều người có thể tranh cùng một bản ghi (ví dụ tin đăng ở chợ).
5. Số liệu cân bằng (chi phí, thời gian, sản lượng, chỉ số quân) đặt ở file cấu hình, không hard-code trong logic.
6. Database có ràng buộc `CHECK` (số lượng không âm, giá > 0...) làm lớp bảo vệ cuối. Không bỏ các ràng buộc này.

## 7. Trạng thái hiện tại

- [x] Thiết kế game MVP
- [x] Dựng môi trường: Rust + PostgreSQL (Docker)
- [x] Migration tạo bảng, endpoint `/health`
- [x] Đăng ký / đăng nhập (JWT); đăng ký xong tự tạo thành phố, 5 dòng tài nguyên và Tông Môn Đại Điện cấp 1
- [x] API xem thông tin người chơi, thành phố và tài nguyên (`GET /api/me`)
- [x] API xem và nâng cấp công trình (`GET /api/buildings`, `POST /api/buildings/{building_id}/upgrade`)
- [x] Dashboard web local để đăng nhập, xem dữ liệu và thử nâng cấp công trình
- [x] API và dashboard cho quân đội, bản đồ, thu thập mỏ, săn yêu thú và nhận kết quả hành quân
- [x] API huấn luyện quân: chi phí, thời gian, hàng đợi theo thành và nhận quân sau khi hoàn tất
- [x] API và dashboard Chợ Linh Thú: đăng/hủy tin, mua trọn tin, phí 5% bị hủy và ghi log
- [x] Bevy client desktop: đăng nhập, nâng cấp công trình, điều quân/nhận thưởng, huấn luyện và giao dịch; giao diện 2D prototype phong cách tiên hiệp cho thành trì và bản đồ lân cận

Cập nhật danh sách này khi hoàn thành mỗi mục.

## 8. Ngoài phạm vi MVP

Liên minh, chat, xếp hạng, tướng (hero), tấn công thành người chơi, mua một phần ở chợ, nạp tiền. Không làm trừ khi được yêu cầu.