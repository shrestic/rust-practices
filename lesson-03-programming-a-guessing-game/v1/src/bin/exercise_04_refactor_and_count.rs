//! # 🟡 Bài 04 — Viết lại cho chuẩn, rồi đếm số lần đoán
//!
//! Code dưới đây CHẠY ĐƯỢC, nhưng viết vụng. Sửa 3 chỗ:
//!
//! 1. **Shadowing:** bỏ mấy cái tên `guess_str`, `trimmed_guess_str`, `guess_number`.
//!    Chỉ dùng một tên `guess`, đổi kiểu bằng shadowing như sách.
//! 2. **Không crash:** gõ chữ (vd `abc`) hoặc Enter trống thì hỏi lại, không crash.
//! 3. **Arm gọn:** arm chỉ có một lệnh thì viết `Ordering::Less => println!("Too small!"),`, bỏ `{ }`.
//!
//! Rồi thêm tính năng: đếm số lần đoán HỢP LỆ (dòng parse ra số được; gõ chữ thì không tính).
//! Khi thắng, in thêm một dòng ngay sau `You win!`:
//!
//! ```text
//! You win!
//! Guesses: 7
//! ```
//!
//! Gợi ý: một biến `let mut ...` tạo TRƯỚC `loop`, cộng 1 bằng `x = x + 1` (sách có dùng `+` trong
//! ví dụ `y + 2`). Chỉ dùng những gì có trong chương 2.
//!
//! Kiểm tra:
//!
//! ```text
//! cargo run  --bin exercise_04_refactor_and_count
//! cargo test -p lesson_03_programming_a_guessing_game_v1 --test test_exercise_04
//! ```

use std::cmp::Ordering;
use std::io;

use rand::prelude::*;

fn main() {
    println!("Guess the number!");

    let secret_number = rand::rng().random_range(1..=100);

    loop {
        println!("Please input your guess.");

        let mut guess_str = String::new();

        io::stdin()
            .read_line(&mut guess_str)
            .expect("Failed to read line");

        let trimmed_guess_str = guess_str.trim();
        let guess_number: u32 = trimmed_guess_str.parse().expect("Please type a number!");

        println!("You guessed: {guess_number}");

        match guess_number.cmp(&secret_number) {
            Ordering::Less => {
                println!("Too small!");
            }
            Ordering::Greater => {
                println!("Too big!");
            }
            Ordering::Equal => {
                println!("You win!");
                break;
            }
        }
    }
}
