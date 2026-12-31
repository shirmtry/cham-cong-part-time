# ⏱️ Chấm Công & Tính Lương Part-time
**Làm bao nhiêu tiếng, nhận bao nhiêu tiền? Ghi từng ca, tool cộng hết giúp bạn.**

_Sổ chấm công kiêm tính lương theo giờ cho công việc part-time, lưu ngay trên máy._

![Rust](https://img.shields.io/badge/Rust-WebAssembly-1d4e3e?style=for-the-badge&logo=rust)
![Privacy](https://img.shields.io/badge/Privacy-100%25%20Client--Side-1d4e3e?style=for-the-badge)
![License](https://img.shields.io/badge/License-MIT-22c55e?style=for-the-badge)

## 💡 Tại sao lại làm tool này?

Đi làm part-time nhiều ca, cuối tháng **không nhớ đã làm mấy tiếng**. Ghi lại từng ca để đối chiếu lương cho chắc.

Không cần Excel, không cần app, mở trình duyệt là ghi được.

## ✨ Tính năng nổi bật

* 🕐 **Tính giờ tự động**: Nhập giờ vào – giờ ra, tool tính số giờ, kể cả ca qua đêm.
* 💵 **Lương theo giờ riêng từng ca**: Mỗi ca có thể có mức lương khác nhau, ví dụ ca tối cao hơn.
* 📊 **Tổng kết tháng**: Lọc theo tháng để biết tổng giờ và tổng lương.
* 🗑️ **Sửa, xóa dễ**: Ghi nhầm thì xóa dòng đó rồi thêm lại.
* 🔒 **Riêng tư 100%**: Mọi thứ xử lý ngay trên máy bạn. Không có server, không lưu dữ liệu của bạn đi đâu cả.

## 🚀 Chạy nhanh trên máy

Cài Rust stable bằng rustup. Chạy hai lệnh sau một lần để cài đích WebAssembly và Trunk.

```shell
rustup target add wasm32-unknown-unknown
cargo install trunk --locked
```

```shell
git clone https://github.com/shirmtry/cham-cong-part-time.git
cd cham-cong-part-time
cargo test --locked
trunk serve
```

Mở http://localhost:5173. Trunk biên dịch Rust thành WebAssembly và tạo mã nạp mô-đun cho trình duyệt.

```shell
trunk build --release
```

Đưa nguyên thư mục `dist/` lên máy chủ tĩnh. Máy chủ cần trả về `application/wasm` cho tệp `.wasm`. Đường dẫn tài nguyên tương đối cho phép đặt ứng dụng trong thư mục con. Có thể dùng các lệnh npm cũ sau khi cài Trunk.

Dữ liệu cũ trong localStorage được đọc lại khi bạn dùng cùng trình duyệt, giao thức, tên miền và cổng.

## 🎮 Cách dùng

1. Chọn ngày làm, giờ vào, giờ ra.
2. Nhập lương theo giờ (đ) và ghi chú ca làm nếu muốn.
3. Bấm Thêm ca làm — tool tính số giờ và tiền của ca đó.
4. Xem tổng giờ, tổng lương ở trên; lọc theo tháng nếu cần.

## ☕ Donate / Ủng hộ tác giả

Nếu thấy tool giúp bạn tiết kiệm thời gian, mời tác giả ly cà phê nha **hẹ hẹ**!

| Ngân hàng | Số tài khoản |
| --- | --- |
| **MB Bank** | `0374756847` |

Made with ❤️ & Rust · **Chấm Công & Tính Lương Part-time**
