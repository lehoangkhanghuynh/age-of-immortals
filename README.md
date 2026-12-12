# Age of Immortals

Game chiến thuật xây thành + chinh phục bản đồ, **online nhiều người chơi**, bối cảnh **tu tiên**, lối chơi tương tự Rise of Kingdoms.

Vòng lặp cốt lõi: thu tài nguyên → nâng cấp công trình → huấn luyện quân → săn yêu thú / thu thập mỏ → giao dịch ở **Chợ Linh Thú** → mạnh hơn.

> Thiết kế chi tiết xem [`CLAUDE.md`](./CLAUDE.md). Luật chung của project xem [`RULES.md`](./RULES.md).

---

## Tech stack

| Thành phần | Công nghệ | Ghi chú |
|---|---|---|
| Ngôn ngữ server | **Rust** (edition 2021+) | |
| Web framework | **axum** | REST API |
| Async runtime | **tokio** | |
| Truy cập database | **sqlx** | SQL thật, có migration |
| Database | **PostgreSQL 16** | chạy bằng Docker |
| Serialize | **serde**, **serde_json** | JSON |
| Cấu hình | **dotenvy** (`.env`) | |
| Log | **tracing**, **tracing-subscriber** | |
| Xử lý lỗi | **anyhow** | |
| Client | **Unity (C#)** | gọi server qua REST (WebSocket sau) |
| Hạ tầng dev | **Docker Desktop** | |

Dự kiến thêm: `jsonwebtoken` + `argon2` (đăng nhập), WebSocket của axum (đẩy sự kiện).

---

## Yêu cầu cài đặt

| Công cụ | Kiểm tra | Cài đặt (Windows) |
|---|---|---|
| Rust (cargo) | `cargo --version` | `winget install Rustlang.Rustup` |
| Visual Studio Build Tools (C++) | trình cài Rust sẽ nhắc | cần để compile trên Windows |
| Docker Desktop | `docker --version` | tải từ docker.com, bật WSL 2 |
| Git | `git --version` | Git for Windows |
| Unity Hub + Unity | | chỉ cần khi làm client |

---

## Cấu trúc thư mục

```
age-of-immortals/
├── README.md
├── CLAUDE.md                  # Thiết kế game, kiến trúc, tiến độ
├── RULES.md                   # Luật chung của project
├── docker-compose.yml         # PostgreSQL cho môi trường dev
├── .gitignore
├── server/                    # Server Rust
│   ├── Cargo.toml
│   ├── .env                   # Cấu hình cục bộ (KHÔNG commit)
│   ├── migrations/
│   │   └── 0001_init.sql      # Tạo bảng
│   └── src/
│       └── main.rs
└── client/                    # Unity project: AgeOfImmortals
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
```

| Biến | Ý nghĩa |
|---|---|
| `DATABASE_URL` | Chuỗi kết nối PostgreSQL |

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
| GET | `/health` | Kiểm tra server và kết nối database |

---

## Mô hình dữ liệu

| Bảng | Nội dung |
|---|---|
| `players` | Tài khoản người chơi |
| `cities` | Thành của người chơi (tọa độ trên bản đồ) |
| `resources` | Tài nguyên mỗi thành: số lượng, sản lượng/giờ, lần cập nhật cuối |
| `buildings` | Công trình, cấp độ, thời điểm nâng cấp xong |
| `market_listings` | Tin đăng bán ở Chợ Linh Thú |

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
- [ ] Đăng ký / đăng nhập (JWT)
- [ ] API thành phố, nâng cấp công trình
- [ ] Chợ Linh Thú
- [ ] Săn yêu thú + hành quân
- [ ] Unity client gọi API

---

## Xử lý sự cố thường gặp

| Lỗi | Cách xử lý |
|---|---|
| `docker : The term 'docker' is not recognized` | Cài Docker Desktop, khởi động lại máy, mở PowerShell mới |
| `connection refused` khi chạy server | Chưa bật database: chạy `docker compose up -d` |
| Lỗi thiếu `DATABASE_URL` | Tạo file `server/.env` đúng như phần Cấu hình |
| `linker 'link.exe' not found` | Cài Visual Studio Build Tools (C++) |
| Build chậm / lỗi khóa file khi repo nằm trong OneDrive | Tạm dừng đồng bộ OneDrive hoặc dời repo ra `C:\dev` |
