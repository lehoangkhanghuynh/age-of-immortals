# CLAUDE.md — Age of Immortals

> Đọc file này trước khi làm bất kỳ việc gì trong repo. Luật chung nằm ở [`RULES.md`](./RULES.md), phải tuân thủ cả hai file.

## 1. Tổng quan

**Age of Immortals** là game chiến thuật xây thành + chinh phục bản đồ, online, nhiều người chơi chung một map. Bối cảnh **tu tiên**, lối chơi tương tự Rise of Kingdoms.

Vòng lặp cốt lõi: thu tài nguyên → nâng cấp công trình → huấn luyện quân → gửi quân đi thu thập / săn yêu thú → nhận phần thưởng → giao dịch ở Chợ Linh Thú → mạnh hơn.

## 2. Tech stack

| Phần | Công nghệ |
|---|---|
| Server | Java 21, Spring Boot, Spring Data JPA, Spring Security (JWT), WebSocket |
| Database | PostgreSQL 16 (chạy bằng Docker) |
| Client | Unity (C#), gọi server qua REST + WebSocket |
| Build | Maven (`./mvnw`) |

## 3. Cấu trúc repo

```
age-of-immortals/
├── CLAUDE.md
├── RULES.md
├── docker-compose.yml
├── server/                    # Spring Boot
│   └── src/main/java/com/ageofimmortals/
│       ├── domain/            # Entity, enum
│       ├── repo/              # JpaRepository
│       ├── service/           # Logic nghiệp vụ
│       └── api/               # Controller, DTO
└── client/                    # Unity project: AgeOfImmortals
```

## 4. Lệnh thường dùng

```bash
docker compose up -d                 # bật PostgreSQL
cd server && ./mvnw spring-boot:run  # chạy server (port 8080)
cd server && ./mvnw test             # chạy test
```

Database: `immortals` / user `immortals` / password `immortals` (chỉ dùng cho môi trường dev).

## 5. Thiết kế game (MVP)

### Tài nguyên

| Tên | Enum | Nguồn | Tự sinh | Bán ở chợ |
|---|---|---|---|---|
| Linh cốc | `LINH_COC` | Linh Điền trong thành | Có | Không |
| Linh mộc | `LINH_MOC` | Linh Mộc Viên trong thành | Có | Không |
| Quặng thiết | `QUANG_THIET` | Mỏ trên map | Không | Có |
| Linh thạch | `LINH_THACH` | Mỏ trên map, **là tiền tệ** | Không | Là đơn vị giá |
| Tinh thể | `TINH_THE` | Săn yêu thú | Không | Có |

Tinh thể là một loại quặng (nằm trong bảng `resource`, `ratePerHour = 0`).

### Công trình

Tông Môn Đại Điện (Town Hall), Linh Điền, Linh Mộc Viên, Thiết Quặng Trường, Kiếm Các, Pháp Các, Thể Tu Đường, Tàng Bảo Các (kho), Giao Dịch Phường (mở Chợ Linh Thú). Cấp tối đa MVP: 10. Chi phí nâng cấp dùng **nhiều loại tài nguyên**, cấp thấp dùng tài nguyên cơ bản, cấp cao mới đòi quặng, linh thạch, tinh thể.

### Quân đội

Vòng khắc chế: **Kiếm tu → Pháp tu → Thể tu → Kiếm tu**. Sát thương ×1.5 khi khắc, ×0.75 khi bị khắc.

### Bản đồ

Lưới 200×200. Mỗi ô: trống, thành người chơi, mỏ tài nguyên, hoặc yêu thú. Mỏ có trữ lượng giới hạn và hồi lại sau một thời gian. Yêu thú cấp 1-10, thắng thì rớt tinh thể.

### Hành quân

Server tính `arriveAt = now + khoảng cách / tốc độ chậm nhất`. Lưu `arrive_at`, `return_at` trong DB.

### Chợ Linh Thú

- Chỉ bán `QUANG_THIET` và `TINH_THE`, định giá bằng `LINH_THACH`.
- Đăng bán thì hàng bị trừ khỏi kho ngay (ký gửi). Hủy tin thì hoàn lại.
- Phí 5% trên tổng tiền, người bán chịu, **bị hủy khỏi nền kinh tế** (chống lạm phát).
- Mua trọn tin đăng (chưa hỗ trợ mua một phần). Không được tự mua hàng của mình.

## 6. Nguyên tắc kiến trúc bắt buộc

1. **Server là nguồn sự thật.** Client chỉ gửi yêu cầu, server kiểm tra và tính toán.
2. **Không dùng tick cho từng người chơi.** Tài nguyên lưu `amount` + `lastUpdated` + `ratePerHour`, tính lười: `amount + rate × (now − lastUpdated)`. Xây dựng, huấn luyện, hành quân lưu `finishAt` / `arriveAt`.
3. **Chi phí là một `Map<ResourceType, Double>`**, phải kiểm tra đủ **tất cả** loại trước khi trừ (thiếu một loại là hủy hết).
4. **Mọi thay đổi tiền/hàng nằm trong một `@Transactional`**, dùng khóa dòng (`PESSIMISTIC_WRITE`) khi nhiều người có thể tranh cùng một bản ghi (ví dụ listing chợ).
5. Số liệu cân bằng (chi phí, thời gian, sản lượng, chỉ số quân) đặt ở file cấu hình, không hard-code trong logic.

## 7. Trạng thái hiện tại

- [x] Thiết kế game MVP
- [ ] Dựng môi trường: Spring Boot + PostgreSQL (Docker)
- [ ] Entity + repository
- [ ] JWT đăng ký/đăng nhập (đăng ký xong tự tạo thành phố + 5 dòng tài nguyên)
- [ ] API thành phố, nâng cấp công trình
- [ ] Chợ Linh Thú (`MarketService`)
- [ ] Săn yêu thú + hành quân
- [ ] Unity client gọi API

Cập nhật danh sách này khi hoàn thành mỗi mục.

## 8. Ngoài phạm vi MVP

Liên minh, chat, xếp hạng, tướng (hero), tấn công thành người chơi, mua một phần ở chợ, nạp tiền. Không làm trừ khi được yêu cầu.
