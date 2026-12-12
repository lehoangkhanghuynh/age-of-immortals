# RULES.md — Luật chung của project Age of Immortals

Áp dụng cho mọi người (và AI) làm việc trong repo. Thiết kế game và kiến trúc xem ở [`CLAUDE.md`](./CLAUDE.md).

## 1. Cách làm việc

1. **Đọc trước khi sửa.** Xem file liên quan và `CLAUDE.md` trước khi viết code.
2. **Làm từng bước nhỏ, chạy được.** Mỗi bước phải compile và chạy được trước khi sang bước sau.
3. **Không làm thêm ngoài yêu cầu.** Không tự thêm tính năng, thư viện hay refactor lớn khi chưa được đồng ý.
4. **Khi sửa file, đưa ra toàn bộ file** (không chỉ đoạn diff) để dễ copy và thay thế.
5. **Nói rõ giả định.** Nếu yêu cầu chưa rõ, hỏi một câu ngắn hoặc nêu giả định đang dùng.
6. **Báo lỗi trung thực.** Không chạy được hoặc chưa test thì nói rõ, không khẳng định "đã chạy ổn".

## 2. Quy ước đặt tên

| Thứ | Quy ước | Ví dụ |
|---|---|---|
| Module / file / hàm / biến Rust | snake_case | `market_service`, `start_upgrade` |
| Struct / enum / trait | PascalCase | `MarketListing`, `ResourceType` |
| Hằng số | UPPER_SNAKE_CASE | `FEE_RATE` |
| Bảng / cột DB | snake_case, bảng số nhiều | `market_listings`, `last_updated` |
| Mã tài nguyên (giá trị trong DB) | UPPER_SNAKE_CASE | `LINH_THACH` |
| Endpoint REST | kebab-case, số nhiều | `/api/buildings/{id}/upgrade` |

Tên tiếng Việt chỉ dùng cho **tên hiển thị trong game** và mã tài nguyên (`LINH_COC`...). Code, tên biến, tên hàm dùng tiếng Anh nhất quán; comment giải thích logic game có thể viết tiếng Việt.

## 3. Luật code server (Rust)

1. **Phân lớp rõ:** `routes` (handler axum, DTO) → `services` (logic nghiệp vụ) → truy vấn sqlx → bảng DB. Handler **không** chứa logic nghiệp vụ.
2. **Không dùng `unwrap()` / `expect()` / `panic!` trong code xử lý request.** Trả `Result` với kiểu lỗi riêng của app và chuyển thành mã HTTP phù hợp. `unwrap` chỉ chấp nhận trong test và lúc khởi động (đọc cấu hình).
3. **Không bao giờ dùng `format!` để ghép SQL.** Luôn dùng tham số bind của sqlx (`$1`, `$2`...) để tránh SQL injection.
4. **Mọi thao tác thay đổi tài nguyên, tiền, hàng phải nằm trong một transaction** (`pool.begin()` ... `tx.commit()`). Lỗi giữa chừng thì không commit.
5. **Khóa dòng khi tranh chấp** (`SELECT ... FOR UPDATE`) với mua bán, nhận thưởng. Khi khóa nhiều bản ghi, **khóa theo thứ tự id tăng dần** để tránh deadlock.
6. **Không tin dữ liệu từ client.** Giá, số lượng, thời gian, chi phí đều do server tính hoặc kiểm tra. Số lượng và giá phải `> 0`. Kiểm tra quyền sở hữu: người gọi phải sở hữu thành/công trình/tin đăng họ thao tác.
7. **Không dùng vòng lặp tick** cho từng người chơi. Dùng timestamp (`last_updated`, `finish_at`, `arrive_at`).
8. **Kiểm tra đủ tất cả tài nguyên** trước khi trừ bất kỳ loại nào.
9. Hằng số cân bằng game (chi phí, thời gian, tỉ lệ rớt, phí chợ) đặt ở cấu hình, không rải rác trong code.
10. Lỗi nghiệp vụ trả mã HTTP và thông điệp rõ ràng (400 sai dữ liệu, 401/403 quyền, 404 không tồn tại, 409 xung đột), **không lộ chi tiết lỗi nội bộ hoặc lỗi SQL** cho client.
11. **Thay đổi cấu trúc DB chỉ qua file migration mới** trong `server/migrations/` (đánh số tăng dần). Không sửa file migration đã chạy.
12. Viết test cho logic kinh tế (tính tài nguyên, mua bán, phí). Đây là chỗ dễ lỗi và dễ bị khai thác nhất.
13. Trước khi commit phải chạy `cargo fmt` và `cargo clippy`, không để warning mới.

## 4. Luật code client (Bevy / Rust)

1. Client **chỉ hiển thị và gửi yêu cầu**, không tự tính tài nguyên làm kết quả cuối. Hiển thị đếm ngược/dự đoán là được, nhưng dữ liệu thật lấy từ server.
2. Gọi API bất đồng bộ hoặc qua worker, không chặn Bevy main thread. Luôn xử lý lỗi mạng và hiển thị thông báo.
3. Tách code gọi API, models và UI theo module/trách nhiệm trong `client/`.
4. Không hard-code URL server trong logic; giá trị mặc định và cấu hình URL phải nằm riêng, cho phép đổi endpoint.

## 5. Bảo mật

1. **Không commit** mật khẩu, khóa JWT, token. Dùng biến môi trường hoặc `server/.env` (đã nằm trong `.gitignore`).
2. Mật khẩu người chơi băm bằng **argon2**, không lưu dạng thô, không log ra.
3. Mọi API (trừ đăng ký/đăng nhập và `/health`) yêu cầu JWT.
4. Thông tin tài khoản dev trong `docker-compose.yml` chỉ dùng cho máy cá nhân, không dùng khi triển khai thật.

## 6. Git

1. Nhánh: `main` luôn chạy được. Làm tính năng trên nhánh riêng: `feature/<tên-ngắn>`, sửa lỗi: `fix/<tên-ngắn>`.
2. Commit nhỏ, một ý một commit. Thông điệp dạng: `feat: thêm Chợ Linh Thú`, `fix: sửa tính tài nguyên khi offline`, `refactor: ...`, `docs: ...`.
3. Không commit file build và rác: `target/`, `Library/`, `Temp/`, `Logs/`, `.idea/`, `*.log`, `.env`.

## 7. Luật nền kinh tế (không được phá)

1. **Linh thạch là tiền tệ duy nhất** của chợ, không thể bán linh thạch bằng linh thạch.
2. Chỉ `QUANG_THIET` và `TINH_THE` được giao dịch. Muốn thêm loại mới phải sửa ràng buộc trong migration, danh sách trong code và cập nhật `CLAUDE.md`.
3. Phí chợ 5% **bị hủy khỏi hệ thống**, không chuyển cho ai.
4. Không có cách nào tạo ra tài nguyên ngoài: tự sinh theo giờ, thu thập từ mỏ, thưởng săn yêu thú, và giao dịch. Mọi đường khác là lỗi.
5. Tổng tiền/hàng trước và sau mỗi giao dịch phải khớp (trừ phí). Ghi log giao dịch để kiểm tra gian lận.

## 8. Checklist trước khi coi một việc là xong

- [ ] Server: `cargo build`, `cargo test`, `cargo fmt`, `cargo clippy` sạch
- [ ] Bevy client: `cargo check` thành công nếu có đụng client
- [ ] Đã chạy thử luồng chính và ít nhất một trường hợp lỗi (thiếu tài nguyên, sai quyền...)
- [ ] Không có bí mật nào bị commit
- [ ] Đã cập nhật mục "Trạng thái hiện tại" trong `CLAUDE.md`