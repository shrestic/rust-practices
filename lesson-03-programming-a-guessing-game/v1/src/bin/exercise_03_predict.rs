//! # 🟡 Bài 03 — Đoán trước, chạy sau
//!
//! KHÔNG chạy thử trước. Ghi đáp án vào `// ĐÁP ÁN X:` bên dưới, kèm MỘT câu "vì sao".
//! Ghi xong mới được thử, trong một project nháp NGOÀI repo này (vd `cargo new /tmp/try03`).
//! Bài này tao chấm tay, không có test.
//!
//! ## A
//! Người dùng gõ `42`, Enter, rồi `7`, Enter. Output là gì? Chương trình kết thúc thế nào?
//!
//! ```rust,ignore
//! use std::io;
//!
//! fn main() {
//!     let mut guess = String::new();
//!
//!     loop {
//!         io::stdin()
//!             .read_line(&mut guess)
//!             .expect("Failed to read line");
//!
//!         let guess: u32 = guess.trim().parse().expect("Please type a number!");
//!
//!         println!("You guessed: {guess}");
//!     }
//! }
//! ```
//!
//! ## B
//! Với `let x: Result<u32, _> = <chuỗi>.trim().parse();`, mỗi chuỗi ra `Ok(...)` hay `Err`?
//! `"007"`, `" 4 2 "`, `"12\n"`, `"-5"`.
//!
//! ## C
//! `Cargo.toml` ghi `rand = "0.10.1"`. `Cargo.lock` đang ghi `rand 0.10.4`.
//! Trên crates.io có thêm `0.10.6` và `0.11.0`.
//! 1. Chạy `cargo build`: dùng bản rand nào?
//! 2. Chạy `cargo update`: `Cargo.lock` đổi thành bản nào?
//! 3. Muốn dùng 0.11.0 thì phải làm gì?
//!
//! ## D
//! Trong Listing 2-3 (chưa có dòng `let guess: u32 = ...`), `secret_number` có kiểu gì?
//! Trong Listing 2-6 thì sao? Vì sao khác nhau?
//!
//! ## E
//! Xoá dòng `use rand::prelude::*;` khỏi Listing 2-6. Có compile không?
//! Nếu không: mã lỗi gì, và compiler gợi ý `use` dòng nào?
//!
//! ## F
//! Trong Listing 2-6, đảo thứ tự arm: đưa `Ordering::Equal => { ... }` lên ĐẦU match.
//! Game chạy khác đi không? Vì sao?

// ĐÁP ÁN A:
// ĐÁP ÁN B:
// ĐÁP ÁN C:
// ĐÁP ÁN D:
// ĐÁP ÁN E:
// ĐÁP ÁN F:

fn main() {}
