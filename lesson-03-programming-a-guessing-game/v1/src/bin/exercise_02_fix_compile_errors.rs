//! # 🟢 Bài 02 — Sửa lỗi compile, từng lượt một
//!
//! Đoạn code comment bên dưới là game "một lần đoán" với số bí mật cố định là 42.
//! Nó KHÔNG compile. Việc của mày:
//!
//! 1. Xoá hàm `main` có `todo!()` ở cuối file, rồi bỏ comment đoạn code (bỏ `// ` ở đầu mỗi dòng).
//! 2. Chạy `cargo check --bin exercise_02_fix_compile_errors`.
//! 3. Ghi lại lượt lỗi ĐẦU TIÊN vào `// LƯỢT 1:` (mã lỗi + số dòng của từng lỗi), rồi sửa.
//! 4. Chạy lại `cargo check`. Còn lỗi mới thì ghi vào `// LƯỢT 2:`, sửa, lặp lại tới khi hết lỗi.
//!    Có lỗi chỉ hiện ra SAU KHI mày sửa xong lỗi khác; ghi đúng lượt nó xuất hiện.
//!
//! Luật:
//! - Không đổi chuỗi in ra, không đổi số 42.
//! - Được thêm dòng `use ...` và thêm đúng MỘT dòng code mới (dòng đổi kiểu), đặt ngay trước
//!   `println!("You guessed: {guess}");`.
//! - Sửa xong, gõ `50` thì output phải đúng như sau (không có dòng trống thừa):
//!
//! ```text
//! Guess the number!
//! Please input your guess.
//! You guessed: 50
//! Too big!
//! ```
//!
//! Kiểm tra:
//!
//! ```text
//! cargo test -p lesson_03_programming_a_guessing_game_v1 --test test_exercise_02
//! ```

// LƯỢT 1:
// LƯỢT 2:
// LƯỢT 3:

// use std::io;
//
// fn main() {
//     println!("Guess the number!");
//
//     let secret_number = 42;
//
//     println!("Please input your guess.");
//
//     let guess = String::new();
//
//     io::stdin()
//         .read_line(&guess)
//         .expect("Failed to read line");
//
//     println!("You guessed: {guess}");
//
//     match guess.cmp(&secret_number) {
//         Ordering::Less => println!("Too small!"),
//         Ordering::Greater => println!("Too big!"),
//         Ordering::Equal => println!("You win!"),
//     }
// }

fn main() {
    todo!("xoá hàm main này, bỏ comment code ở trên rồi sửa")
}
