//! # 🟡 Bài 03 — Sửa lỗi compile: lỗi này che lỗi kia
//!
//! Đoạn code bị comment bên dưới có **2 lỗi** nhưng compiler sẽ không báo cả 2 cùng lúc.
//! Làm theo thứ tự:
//!
//! 1. Xoá cái `fn main() { todo!() }` ở cuối file.
//! 2. Bỏ comment (xoá `// ` đầu dòng) đoạn code bên dưới.
//! 3. Chạy `cargo build`, đọc lỗi, sửa **đúng 1 lỗi** compiler báo.
//! 4. Chạy `cargo build` lại → lỗi thứ 2 hiện ra. Sửa nốt.
//! 5. Ghi lại vào comment `// LỖI 1:` và `// LỖI 2:` bên dưới: mỗi lần compiler báo gì
//!    (chỉ cần dòng `error: ...`), và mày đã sửa gì.
//!
//! Chạy xong phải in ra:
//!
//! ```text
//! Hello, world!
//! Statements end with a semicolon.
//! ```
//!
//! Kiểm tra: `cargo test -p lesson_01_installation_and_hello_world_v1 --test test_exercise_03`

// fn main() {
//     println!("Hello, world!")
//     println!("Statements end with a semicolon.");

// LỖI 1:
// LỖI 2:

fn main() {
    println!("Hello, world!");
    println!("Statements end with a semicolon.");
}

//LỖI 1: Lỗi unclosed delimiter nghĩa là hàm main của ta thiếu dấu ngoặc nhọn. Sửa là thêm } vào
//LỖI 2: Thiếu ; ở dòng 30 có nghĩa là end một cái statement ở ngữ cảnh này thì phải thêm vào
