//! # 🟡 Bài 03 — Compile được, chạy sai
//!
//! Game đoán số hai người: dòng đầu stdin là số bí mật (1..=100, luôn hợp lệ),
//! mỗi dòng sau là một lần đoán. Hành vi đúng:
//!
//! - Dòng không phải số: bỏ qua, không tính lượt.
//! - Số ngoài 1..=100: in `out of range`, không tính lượt.
//! - Số hợp lệ: tính một lượt, in `Too small!`, `Too big!` hoặc `You win in <số lượt>!` rồi thoát.
//! - Hết stdin mà chưa thắng: in `bye` rồi thoát.
//!
//! Code bên dưới compile được nhưng sai. Tìm và sửa hết lỗi. Với mỗi lỗi, ghi vào `// LỖI:`
//! input nào làm nó lộ ra và nguyên nhân.
//!
//! ```text
//! cargo test -p lesson_03_programming_a_guessing_game_v1 --test test_exercise_03
//! ```

// LỖI:

use std::cmp::Ordering;
use std::io;

fn main() {
    let mut first = String::new();
    io::stdin()
        .read_line(&mut first)
        .expect("Failed to read line");
    let secret: u32 = first.trim().parse().expect("secret must be a number");

    let mut guess = String::new();

    loop {
        let mut tries = 0;

        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");

        tries += 1;

        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };

        if !(1..100).contains(&guess) {
            println!("out of range");
            continue;
        }

        match guess.cmp(&secret) {
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too big!"),
            Ordering::Equal => {
                println!("You win in {tries}!");
                break;
            }
        }
    }
}
