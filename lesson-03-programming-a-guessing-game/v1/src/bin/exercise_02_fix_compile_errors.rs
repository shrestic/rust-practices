//! # 🟡 Bài 02 — Chương trình cộng chi tiêu không compile
//!
//! Chương trình đọc mỗi dòng một khoản tiền (số nguyên không âm) tới khi hết stdin,
//! so tổng với hạn mức 100 rồi in:
//!
//! ```text
//! under | over | exact     (một trong ba)
//! total: <tổng>
//! ```
//!
//! Dòng không phải số thì bỏ qua.
//!
//! Bỏ comment code bên dưới (xoá `main` có `todo!()`), sửa tới khi đúng mô tả.
//! Với MỖI mã lỗi compiler báo, ghi một dòng: Rust chặn cái gì, và nếu viết y vậy bằng Python
//! thì chuyện gì xảy ra, vào lúc nào.
//!
//! ```text
//! cargo test -p lesson_03_programming_a_guessing_game_v1 --test test_exercise_02
//! ```

// GHI CHÚ:

// use std::io;
//
// fn main() {
//     let total = 0;
//
//     loop {
//         let line = String::new();
//         let bytes = io::stdin().read_line(&line).expect("Failed to read line");
//         if bytes == 0 {
//             break;
//         }
//         let amount: u32 = match line.trim().parse() {
//             Ok(value) => value,
//         };
//         total = total + amount;
//     }
//
//     let limit = "100";
//     match total.cmp(&limit) {
//         Ordering::Less => println!("under"),
//         Ordering::Greater => println!("over"),
//     }
//     println!("total: {total}");
// }

fn main() {
    todo!()
}
