//! # 🟡 Bài 03 — Đoán Cargo sẽ làm gì
//!
//! KHÔNG chạy thử trước. Đọc từng tình huống, ghi đáp án vào `// ĐÁP ÁN X:` bên dưới.
//! Ghi xong mới được thử, trong một thư mục nháp NGOÀI repo này (vd `/tmp/cargo-try`).
//! Bài này tao chấm tay, không có test.
//!
//! ## A
//! Thư mục `/tmp/cargo-try` trống, không phải git repo. Chạy `cargo new demo`.
//! Trong `demo/` có những file/thư mục nào (kể cả file ẩn)?
//!
//! ## B
//! Vẫn project `demo`, mới tạo, chưa build lần nào. Chạy `cargo check`.
//! Sau đó có file `target/debug/demo` không? Có file `Cargo.lock` không?
//!
//! ## C
//! Chạy `cargo build`, rồi sửa `src/main.rs` thành `println!("Hello, Cargo!");`, lưu file,
//! rồi chạy `./target/debug/demo` luôn (không build lại). In ra gì? Vì sao?
//!
//! ## D
//! Ngay sau C, chạy `cargo run`. Output có dòng `Compiling demo ...` không? Dòng cuối in ra gì?
//!
//! ## E
//! Đứng ở `/tmp/cargo-try/demo/src` chạy `cargo run`. Chạy được không?
//! Còn đứng ở `/tmp/cargo-try` (ngoài `demo/`) thì sao?
//!
//! ## F
//! Chạy `cargo new inner` khi đang đứng trong `demo/` (đã là git repo).
//! `inner/` có `.git` không? Muốn có thì thêm cờ gì?
//!
//! ## G
//! Mày viết xong chương trình, muốn đo nó chạy mất bao lâu. Build bằng lệnh nào,
//! và đo file nào (ghi đường dẫn)?
//!
//! ## H
//! Trong `demo/` có `Cargo.toml`, `Cargo.lock`, `src/`, `target/`, `.gitignore`.
//! File/thư mục nào mày sẽ tự tay sửa? Cái nào không bao giờ sửa tay? Cái nào không commit?

// ĐÁP ÁN A: Có Cargo.lock, Cargo.toml, .gitignore, /src và /target
// ĐÁP ÁN B: Ta nghĩ có á. Đoán thôi !!!
// ĐÁP ÁN C: Vãn là "Hello, World !". Tại sửa mà ko chạy cargo build hay cargo run mà
// ĐÁP ÁN D: Có chứ
// ĐÁP ÁN E: Trong /tmp/cargo-try/demo/src nó có file define .toml thì chạy. Còn ở ngoài ko chạy được
// ĐÁP ÁN F: Ta nghĩ có á. Nếu muốn có thì git init
// ĐÁP ÁN G: Đù ko biết á. Chắc là cargo build
// ĐÁP ÁN H:src/ và gitignore` và Cargo.toml. Còn lại ko tự tay sửa. Ko commit lên đó là target/

fn main() {}
