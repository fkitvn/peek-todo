# PeekTodo

Bảng todo kiểu Widgets của Windows 11, trượt ra từ cạnh trái màn hình bằng
phím tắt. Viết bằng Rust + Win32 thuần, file exe chỉ khoảng 300KB, không
cần cài thêm gì.

## Tính năng

- Mở/đóng bằng phím tắt tùy chỉnh (mặc định **Win+W**, thay bảng Widgets gốc).
  Đổi phím tắt: bấm ⚙ trên thẻ đếm ngược → bấm vào ô phím tắt → bấm tổ hợp
  phím mới (ví dụ `Ctrl+Alt+T`, `Alt+Space`, `Win+T`...).
- Chỉ có **thêm mới** (gõ rồi Enter) và **xoá** (nút ✕). Không trạng thái done.
- Thẻ đếm ngược nổi bật ở đầu bảng, mặc định đếm đến Tết Nguyên đán và tự
  nhảy sang Tết năm sau. Sửa được chữ hiển thị và ngày đích trong ⚙.
- Light/dark tự theo theme Windows.
- Click ra ngoài bảng là đóng, thanh cuộn mỏng chỉ hiện khi danh sách tràn.
- Chạy một bản duy nhất: chạy exe lần nữa là mở/đóng bảng.
- Dữ liệu lưu ở `%APPDATA%\PeekTodo\` (`todos.txt`, `settings.txt`).
  Lần đầu chạy sẽ tự chuyển dữ liệu từ bản Python TodoWin cũ nếu có.

## Build

Cần Rust (https://rustup.rs), rồi:

```powershell
cargo build --release
```

File exe ở `target\release\PeekTodo.exe`.

Chạy ẩn lúc đăng nhập Windows: tạo shortcut tới `PeekTodo.exe --hidden`
trong thư mục mở bằng `Win+R` → `shell:startup`.

## Phát hành version mới

Đẩy code lên branch `prod` là GitHub Actions tự build, tăng patch version
(`v1.0.0` → `v1.0.1` → ...) và tạo GitHub Release kèm `PeekTodo.exe` +
file SHA256. Muốn nhảy minor/major thì sửa `version` trong `Cargo.toml`
trước khi đẩy lên `prod`. Branch `main` và pull request chỉ build kiểm tra,
không tạo release.

## Giấy phép

MIT
