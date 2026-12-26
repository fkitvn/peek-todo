# PeekTodo

[![Build and release](https://github.com/fkitvn/peek-todo/actions/workflows/build.yml/badge.svg)](https://github.com/fkitvn/peek-todo/actions/workflows/build.yml)
[![Latest release](https://img.shields.io/github/v/release/fkitvn/peek-todo)](https://github.com/fkitvn/peek-todo/releases/latest)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

[English](README.md) · [Tiếng Việt](README.vi.md)

Bảng todo nhỏ kiểu Widgets của Windows 11, trượt ra từ cạnh trái màn
hình. Viết bằng Rust + Win32 thuần — một file exe khoảng 400KB, không
cần cài đặt, không cần runtime.

## Tính năng

- **Mở/đóng bằng phím tắt** — mặc định `Alt+W`. Đổi trong Cài đặt
  (⚙ trên thẻ đếm ngược): bấm vào ô phím tắt rồi bấm tổ hợp phím mới,
  ví dụ `Ctrl+Alt+T` hoặc `Win+T`.
- **Chỉ thêm mới và xoá** — gõ việc, Enter để thêm, ✕ để xoá. Không
  trạng thái done, không tài khoản, không đồng bộ.
- **Thẻ đếm ngược** — mặc định đếm đến Tết Nguyên đán và tự nhảy sang
  năm sau. Sửa được chữ hiển thị và ngày đích trong Cài đặt.
- **Giao diện Anh / Việt** — mặc định tiếng Anh, đổi bất cứ lúc nào
  trong Cài đặt.
- **Tự động nâng cấp từ GitHub Releases** — kiểm tra khi khởi động và mỗi
  6 giờ, tải và kiểm tra SHA256 ở nền, rồi tự cài lặng lẽ khi bảng đang
  ẩn và khởi động lại ở nền. Không cần bấm gì; tắt được trong Cài đặt.
- **Light/dark theo Windows**, click ra ngoài là ẩn, thanh cuộn mỏng
  chỉ hiện khi danh sách tràn. Chạy exe lần nữa là mở/đóng bảng.

## Cài đặt

Tải `PeekTodo.exe` ở
[release mới nhất](https://github.com/fkitvn/peek-todo/releases/latest)
rồi chạy. Chỉ vậy thôi.

Chạy ẩn lúc đăng nhập Windows: tạo shortcut tới `PeekTodo.exe --hidden`
trong thư mục mở bằng `Win+R` → `shell:startup`.

## Dữ liệu và quyền riêng tư

Mọi thứ nằm trên máy của bạn, ở `%APPDATA%\PeekTodo\` (`todos.txt`,
`settings.txt`). PeekTodo chỉ gọi mạng để kiểm tra cập nhật trên
GitHub; tắt tự động cập nhật trong Cài đặt thì không gọi gì cả.
Không telemetry, không analytics.

## Build từ source

Cần [Rust](https://rustup.rs) trên Windows:

```powershell
git clone https://github.com/fkitvn/peek-todo.git
cd peek-todo
cargo build --release
.\target\release\PeekTodo.exe
```

## Đóng góp

Báo lỗi, dịch thêm ngôn ngữ và pull request đều được hoan nghênh. Xem
[CONTRIBUTING.md](CONTRIBUTING.md) (tiếng Anh).

## Giấy phép

[MIT](LICENSE) © FKit
