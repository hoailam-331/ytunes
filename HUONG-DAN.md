# Hướng dẫn đưa Ytunes lên GitHub và build file cài

Ytunes là bản fork của [ytm-rs](https://github.com/grapedjuice/ytm-rs) (GPL-3.0). Repo phải để **Public** và giữ nguyên file `LICENSE`.

## 1. Đưa mã lên GitHub (GitHub Desktop)

1. Cài GitHub Desktop: https://desktop.github.com, đăng nhập tài khoản `hoailam-331`.
2. Giải nén file zip, được thư mục `ytunes`.
3. GitHub Desktop → **File → Add local repository…** → chọn thư mục `ytunes`.
4. Nếu báo "This directory does not appear to be a Git repository", bấm **create a repository** → **Create repository**.
5. Bấm **Publish repository**: tên `ytunes`, **bỏ tick** "Keep this code private" → **Publish**.

## 2. Build ra file cài cho Windows, macOS, Linux

1. Mở https://github.com/hoailam-331/ytunes → tab **Releases** → **Draft a new release**.
2. **Choose a tag** → gõ `v1.0.0` → **Create new tag**. Tiêu đề: `Ytunes 1.0.0`.
3. Bấm **Publish release**.
4. Vào tab **Actions** xem tiến trình (khoảng 30–60 phút). Xong thì các file cài (`.exe`, `.zip`, `.dmg`, `.deb`, `.AppImage`…) tự gắn vào release.

Bản sau: tăng `version` trong **`Cargo.toml` và `Cargo.lock`** (dòng ngay dưới `name = "ytunes"`), hai số phải giống nhau, commit + push, rồi tạo release với tag khớp số đó (ví dụ `v1.0.2`). Đừng dùng số 2.0.x (app hiểu nhầm là bản cũ); muốn lên 2 thì dùng 2.1.0. App đã cài sẽ tự cập nhật từ repo của bạn.

## 3. Tính năng đang tắt (cần khoá riêng của bạn)

| Tính năng | Sửa ở đâu | Lấy khoá ở đâu |
|---|---|---|
| Discord Rich Presence | `src/discord.rs` → `CLIENT_ID` | https://discord.com/developers/applications |
| Last.fm scrobble | `src/lastfm.rs` → `API_KEY`, `SECRET` | https://www.last.fm/api/account/create |
| Listen together | `src/jam.rs` → `SERVER` | deploy thư mục `server/` lên Cloudflare Workers |

## 4. Website (tuỳ chọn)

Repo → **Settings → Pages** → Source: **GitHub Actions**. Trang sẽ ở `https://hoailam-331.github.io/ytunes/`.

## Lưu ý

- Bản macOS chưa ký Apple: lần đầu mở, chuột phải vào app → **Open**.
- Ytunes là client không chính thức của YouTube Music; YouTube thay đổi thì app có thể lỗi tạm thời.
