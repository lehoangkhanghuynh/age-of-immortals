# RULES.md — Luật chung của project Age of Immortals

Áp dụng cho mọi người (và AI) làm việc trong repo. Thiết kế game và kiến trúc xem ở [`CLAUDE.md`](./CLAUDE.md).

## 1. Cách làm việc

1. **Đọc trước khi sửa.** Xem file liên quan và `CLAUDE.md` trước khi viết code.
2. **Làm từng bước nhỏ, chạy được.** Mỗi bước phải build và chạy được trước khi sang bước sau.
3. **Không làm thêm ngoài yêu cầu.** Không tự thêm tính năng, thư viện hay refactor lớn khi chưa được đồng ý.
4. **Khi sửa file, đưa ra toàn bộ file** (không chỉ đoạn diff) để dễ copy và thay thế.
5. **Nói rõ giả định.** Nếu yêu cầu chưa rõ, hỏi một câu ngắn hoặc nêu giả định đang dùng.
6. **Báo lỗi trung thực.** Không chạy được hoặc chưa test thì nói rõ, không khẳng định "đã chạy ổn".

## 2. Quy ước đặt tên

| Thứ | Quy ước | Ví dụ |
|---|---|---|
| Package Java | `com.ageofimmortals.<layer>` | `com.ageofimmortals.service` |
| Class | PascalCase | `MarketService` |
| Method / biến | camelCase | `startUpgrade` |
| Hằng số / enum | UPPER_SNAKE_CASE | `LINH_THACH`, `FEE_RATE` |
| Bảng / cột DB | snake_case | `market_listing`, `last_updated` |
| Endpoint REST | kebab-case, số nhiều | `/api/buildings/{id}/upgrade` |
| Class C# (Unity) | PascalCase | `CityController` |

Tên tiếng Việt chỉ dùng cho **tên hiển thị trong game** và enum tài nguyên (`LINH_COC`...). Code, comment kỹ thuật và tên biến dùng tiếng Anh nhất quán, comment giải thích logic game có thể viết tiếng Việt.

## 3. Luật code server (Spring Boot)

1. Phân lớp rõ: `api` (controller, DTO) → `service` (logic) → `repo` (truy vấn) → `domain` (entity). Controller **không** chứa logic nghiệp vụ.
2. **Không trả entity trực tiếp** ra API khi đã có DTO; không để lộ `passwordHash`.
3. Mọi thao tác thay đổi tài nguyên, vật phẩm, tiền phải ở trong `@Transactional`.
4. Khóa dòng khi tranh chấp (`PESSIMISTIC_WRITE`) với thao tác mua bán, nhận thưởng. Khi khóa nhiều bản ghi, **khóa theo thứ tự id tăng dần** để tránh deadlock.
5. **Không tin dữ liệu từ client.** Giá, số lượng, thời gian, chi phí đều do server tính hoặc kiểm tra. Số lượng và giá phải `> 0`.
6. **Không dùng vòng lặp tick** cho từng người chơi. Dùng timestamp (`lastUpdated`, `finishAt`, `arriveAt`).
7. Kiểm tra **đủ tất cả tài nguyên** trước khi trừ bất kỳ loại nào.
8. Hằng số cân bằng game (chi phí, thời gian, tỉ lệ rớt, phí chợ) đặt ở cấu hình, không rải rác trong code.
9. Lỗi nghiệp vụ trả về mã HTTP và thông điệp rõ ràng (400 sai dữ liệu, 401/403 quyền, 404 không tồn tại, 409 xung đột), không để lộ stack trace.
10. Viết test cho logic kinh tế (tính tài nguyên, mua bán, phí). Đây là chỗ dễ lỗi và dễ bị khai thác nhất.

## 4. Luật code client (Unity)

1. Client **chỉ hiển thị và gửi yêu cầu**, không tự tính tài nguyên làm kết quả cuối. Hiển thị đếm ngược/dự đoán là được, nhưng dữ liệu thật lấy từ server.
2. Gọi API bất đồng bộ, không chặn main thread. Luôn xử lý lỗi mạng và hiển thị thông báo.
3. Tách code gọi API (`Api/`), dữ liệu (`Models/`), giao diện (`UI/`) thành thư mục riêng.
4. Không hard-code URL server, đặt trong một file cấu hình.

## 5. Bảo mật

1. **Không commit** mật khẩu, khóa JWT, token. Dùng biến môi trường hoặc file `.env` (đã nằm trong `.gitignore`).
2. Mật khẩu người chơi lưu bằng **BCrypt**, không lưu dạng thô.
3. Mọi API (trừ đăng ký/đăng nhập) yêu cầu JWT. Luôn kiểm tra **người gọi có sở hữu** thành/công trình/tin đăng mà họ thao tác.
4. Thông tin tài khoản dev trong `docker-compose.yml` chỉ dùng cho máy cá nhân, không dùng khi triển khai thật.

## 6. Git

1. Nhánh: `main` luôn chạy được. Làm tính năng trên nhánh riêng: `feature/<tên-ngắn>`, sửa lỗi: `fix/<tên-ngắn>`.
2. Commit nhỏ, một ý một commit. Thông điệp dạng: `feat: thêm Chợ Linh Thú`, `fix: sửa tính tài nguyên khi offline`, `refactor: ...`, `docs: ...`.
3. Không commit file build và rác: `target/`, `Library/`, `Temp/`, `Logs/`, `.idea/`, `*.log`.

## 7. Luật nền kinh tế (không được phá)

1. **Linh thạch là tiền tệ duy nhất** của chợ, không thể bán linh thạch bằng linh thạch.
2. Chỉ `QUANG_THIET` và `TINH_THE` được giao dịch. Muốn thêm loại mới phải sửa `ResourceType.TRADABLE` và cập nhật `CLAUDE.md`.
3. Phí chợ 5% **bị hủy khỏi hệ thống**, không chuyển cho ai.
4. Không có cách nào tạo ra tài nguyên ngoài: tự sinh theo giờ, thu thập từ mỏ, thưởng săn yêu thú, và giao dịch. Mọi đường khác là lỗi.
5. Tổng tiền/hàng trước và sau mỗi giao dịch phải khớp (trừ phí). Ghi log giao dịch để kiểm tra gian lận.

## 8. Checklist trước khi coi một việc là xong

- [ ] Build thành công (`./mvnw test` hoặc Unity không báo lỗi)
- [ ] Đã chạy thử luồng chính và ít nhất một trường hợp lỗi (thiếu tài nguyên, sai quyền...)
- [ ] Không có bí mật nào bị commit
- [ ] Đã cập nhật mục "Trạng thái hiện tại" trong `CLAUDE.md`
