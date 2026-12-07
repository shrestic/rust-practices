//! # 🔴 Bài 05 — Vá hai lỗ hổng của bản cuối
//!
//! Code dưới đây là đúng Listing 2-6. Nó có hai vấn đề (xem mục 13 của bài lý thuyết):
//!
//! 1. **EOF → lặp vô hạn.** Khi stdin hết dữ liệu (ctrl-D, hoặc chạy `... < /dev/null`),
//!    `read_line` trả `Ok(0)`, `guess` rỗng, parse lỗi, `continue`, lại `Ok(0)`... mãi mãi.
//!    Sửa: lấy giá trị `expect` trả ra (số byte đã đọc). Nếu là `0` thì in `Bye!` rồi thoát loop.
//! 2. **Số ngoài khoảng vẫn được nhận.** Gõ `0` hay `500` game vẫn in `You guessed` + gợi ý.
//!    Sửa: số nhỏ hơn 1 hoặc lớn hơn 100 thì in đúng dòng sau rồi hỏi lại
//!    (KHÔNG in `You guessed`):
//!
//! ```text
//! Please type a number between 1 and 100.
//! ```
//!
//! Luật: chỉ dùng những gì có trong chương 2: `let`, `match`, pattern `_`, `cmp`/`Ordering`,
//! `continue`, `break`. Pattern trong `match` có thể là một số cụ thể, vd `0 => ...`.
//! (Chương 3 mới có `if`; clippy sẽ gợi ý dùng `if`, bài này cứ dùng `match`.)
//!
//! Thử tay:
//!
//! ```text
//! cargo run --bin exercise_05_eof_and_range < /dev/null
//! ```
//!
//! Đúng thì in 3 dòng `Guess the number!`, `Please input your guess.`, `Bye!` rồi thoát ngay.
//! (Bản chưa sửa sẽ in không ngừng: bấm ctrl-C để dừng.)
//!
//! Kiểm tra:
//!
//! ```text
//! cargo test -p lesson_03_programming_a_guessing_game_v1 --test test_exercise_05
//! ```

use std::cmp::Ordering;
use std::io;

use rand::prelude::*;

fn main() {
    println!("Guess the number!");

    let secret_number = rand::rng().random_range(1..=100);

    loop {
        println!("Please input your guess.");

        let mut guess = String::new();

        // TODO 1: giữ lại số byte mà expect trả ra; 0 byte thì in "Bye!" và thoát loop.
        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");

        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };

        // TODO 2: ngoài 1..=100 thì in "Please type a number between 1 and 100." và hỏi lại.

        println!("You guessed: {guess}");

        match guess.cmp(&secret_number) {
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too big!"),
            Ordering::Equal => {
                println!("You win!");
                break;
            }
        }
    }
}
