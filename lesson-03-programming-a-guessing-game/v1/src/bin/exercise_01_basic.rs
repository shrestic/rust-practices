//! # 🟢 Bài 01 — Gõ lại game đoán số theo từng bước của sách
//!
//! Gõ tay (đừng copy) game đoán số theo đúng 6 bước của Rust Book chương 2.
//! Sau MỖI bước, chạy thử rồi mới sang bước sau:
//!
//! ```text
//! cargo run --bin exercise_01_basic
//! ```
//!
//! Crate này đã có sẵn `rand = "0.10.1"` trong `Cargo.toml` (mở ra xem), mày không cần thêm.
//!
//! 1. Listing 2-1: `use std::io;`, in `Guess the number!` và `Please input your guess.`,
//!    tạo `let mut guess = String::new();`, đọc bằng `io::stdin().read_line(&mut guess)` + `expect`,
//!    in `You guessed: {guess}`.
//! 2. Listing 2-3: `use rand::prelude::*;`, sinh `secret_number` bằng
//!    `rand::rng().random_range(1..=100)`, in tạm `The secret number is: {secret_number}`.
//! 3. Listing 2-4: `use std::cmp::Ordering;`, `match guess.cmp(&secret_number)` với 3 arm.
//!    Chạy `cargo check --bin exercise_01_basic`, đọc lỗi E0308, rồi sửa bằng dòng
//!    `let guess: u32 = guess.trim().parse().expect("Please type a number!");`.
//! 4. Bọc từ lời nhắc trở xuống trong `loop`; thêm `break` sau `You win!`.
//! 5. Listing 2-5: đổi `expect` của `parse` thành `match` với `Ok(num) => num` và `Err(_) => continue`.
//! 6. Listing 2-6: XOÁ dòng in số bí mật.
//!
//! Output phải dùng đúng các chuỗi của sách: `Guess the number!`, `Please input your guess.`,
//! `You guessed: {guess}`, `Too small!`, `Too big!`, `You win!`.
//!
//! Kiểm tra:
//!
//! ```text
//! cargo test -p lesson_03_programming_a_guessing_game_v1 --test test_exercise_01
//! ```
//!
//! Test tự chơi game của mày bằng cách đoán chia đôi khoảng (50, rồi 25 hoặc 75, ...),
//! nên mày không cần biết số bí mật.

fn main() {
    todo!("gõ game theo 6 bước ở trên")
}
