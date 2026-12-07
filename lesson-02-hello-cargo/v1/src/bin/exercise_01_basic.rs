//! # 🟢 Bài 01 — Bảng nhớ lệnh Cargo
//!
//! Viết lại `main` để chương trình in ra **đúng 5 dòng** này (từng ký tự, từng dấu chấm):
//!
//! ```text
//! cargo new creates a project.
//! cargo check checks the code without making a binary.
//! cargo build puts the binary in target/debug.
//! cargo run builds if needed, then runs.
//! cargo build --release puts the binary in target/release.
//! ```
//!
//! Yêu cầu:
//! - Xoá `todo!()`; mỗi dòng là một `println!` riêng.
//! - Gõ tay, đừng copy: vừa gõ vừa nhớ lệnh nào làm gì.
//!
//! Chạy và kiểm tra (đứng ở bất kỳ đâu trong repo `rust-practices/` cũng được):
//!
//! ```text
//! cargo run --bin exercise_01_basic
//! cargo test -p lesson_02_hello_cargo_v1 --test test_exercise_01
//! ```
//!
//! Chạy `cargo run --bin exercise_01_basic` hai lần liên tiếp, không sửa gì.
//! Lần hai có dòng `Compiling` không? Ghi vào `// TRẢ LỜI:` bên dưới, kèm lý do.

// TRẢ LỜI: Không, tại vì lệnh run đầu tiên đã build + run. Mà build chinh là complie. Mà tao chả sửa gi cả nên lần run thứ 2 nó ko có complie gì hết

fn main() {
    println!("cargo new creates a project 123.");
    println!("cargo check checks the code without making a binary.");
    println!("cargo build puts the binary in target/debug.");
    println!("cargo run builds if needed, then runs.");
    println!("cargo build --release puts the binary in target/release.");
}
