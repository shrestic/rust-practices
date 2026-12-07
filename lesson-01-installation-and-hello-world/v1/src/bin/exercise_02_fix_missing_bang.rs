//! # 🟡 Bài 02 — Sửa lỗi compile: thiếu dấu `!`
//!
//! Đoạn code bị comment bên dưới KHÔNG compile được. Làm theo thứ tự:
//!
//! 1. Xoá cái `fn main() { todo!() }` ở cuối file.
//! 2. Bỏ comment (xoá `// ` đầu dòng) đoạn code bên dưới.
//! 3. Chạy `cargo build` (hoặc `rustc src/bin/exercise_02_fix_missing_bang.rs`),
//!    đọc kỹ lỗi compiler báo: mã lỗi là gì, nó gợi ý sửa thế nào?
//! 4. Sửa đúng chỗ sai, không đổi nội dung chuỗi.
//!
//! Chạy xong phải in ra:
//!
//! ```text
//! Hello, world!
//! println! is a macro, not a function.
//! ```
//!
//! Kiểm tra: `cargo test -p lesson_01_installation_and_hello_world_v1 --test test_exercise_02`
//!
//! Câu hỏi thêm (trả lời vào comment `// TRẢ LỜI:` bên dưới): vì sao Rust bắt
//! mày phân biệt macro (`println!`) với function (`println`)?

// fn main() {
//     println("Hello, world!");
//     println!("println! is a macro, not a function.");
// }

// TRẢ LỜI:

fn main() {
    println!("Hello, world!");
    println!("println! is a macro, not a function.");

    // Trả lời: Ta không biết, nhưng ở ngữ cảnh này nếu không gọi marco thì mặc định rust sẽ gọi println là 1 funtion thường nhưng println mình chưa định nghĩa ở đâu cả. Nên rust sẽ bắt lỗi
}
