//! # 🟡 Bài 04 — Đoán output / đoán có compile không
//!
//! KHÔNG chạy thử trước. Đọc từng đoạn, ghi đáp án vào comment `// ĐÁP ÁN X:` bên dưới:
//! - Compile được không? (có / không)
//! - Nếu có: in ra gì (ghi đúng từng dòng)? Nếu không: vì sao?
//!
//! Ghi xong mới được thử (copy đoạn đó vào `/tmp/main.rs`, `rustc main.rs`, `./main`).
//! Bài này tao chấm tay, không có test.
//!
//! ## A
//! ```text
//! fn main() {
//!     println!("Hello, world!")
//! }
//! ```
//!
//! ## B
//! ```text
//! fn main(){println!("Hello,");println!("world!");}
//! ```
//!
//! ## C
//! ```text
//! fn Main() {
//!     println!("Hello, world!");
//! }
//! ```
//!
//! ## D
//! ```text
//! fn main() {
//!     println!("Rust");    println!("is");
//!     println!("fast");
//! }
//! ```
//!
//! ## E
//! Mày có `main.rs` của đoạn A, đã chạy `rustc main.rs` và `./main` in ra `Hello, world!`.
//! Giờ mày sửa `main.rs` thành `println!("Hello, Rust!")`, lưu file, rồi chạy `./main`
//! luôn (KHÔNG chạy `rustc` lại). Terminal in ra gì? Vì sao?
//!
//! ## F
//! Trên Linux, thư mục chỉ có `main.rs` (đoạn A). Chạy `rustc main.rs` xong, `ls` thấy những file nào?

// ĐÁP ÁN A:
// ĐÁP ÁN B:
// ĐÁP ÁN C:
// ĐÁP ÁN D:
// ĐÁP ÁN E:
// ĐÁP ÁN F:

fn main() {}
