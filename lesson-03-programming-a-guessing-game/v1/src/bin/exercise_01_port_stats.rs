//! # 🟢 Bài 01 — Port script Python sang Rust
//!
//! Viết lại script này bằng Rust, cùng input phải ra cùng output:
//!
//! ```python
//! import sys
//!
//! nums, bad = [], 0
//! for line in sys.stdin:
//!     text = line.strip()
//!     if text == "done":
//!         break
//!     if not text:
//!         continue
//!     try:
//!         n = int(text)
//!         if n < 0:
//!             raise ValueError
//!         nums.append(n)
//!     except ValueError:
//!         bad += 1
//!
//! print(f"count: {len(nums)}")
//! print(f"bad: {bad}")
//! if nums:
//!     print(f"sum: {sum(nums)}")
//!     print(f"min: {min(nums)}")
//!     print(f"max: {max(nums)}")
//! else:
//!     print("no data")
//! ```
//!
//! - Số và tổng luôn nằm trong `u64`.
//! - Không lưu cả danh sách số: bộ nhớ dùng không tăng theo số dòng input.
//!
//! ```text
//! cargo test -p lesson_03_programming_a_guessing_game_v1 --test test_exercise_01
//! ```

// use core::num;
use std::io;

fn main() {
    let mut nums: Vec<i32> = Vec::new();
    let mut bad: i32 = 0;
    // let mut input: String = String::new();

    for line in io::stdin().lines() {
        let text = line.expect("Error while reading input");

        if text == "done" {
            break;
        }
        if text.is_empty() {
            continue;
        }

        // C1
        // match text.parse::<i32>() {
        //     Ok(num) => {
        //         if num < 0 {

        //         }
        //         &mut nums.push(num);
        //     }
        //     Err(_) => {}
        // }

        let valid_num = text
            .parse::<i32>()
            .map_err(|_| ())
            .and_then(|n| if n >= 0 { Ok(n) } else { Err(()) });

        match valid_num {
            Ok(n) => {
                nums.push(n);
            }
            Err(_) => bad += 1,
        }
        // C2
        // if let Ok(n) = text.parse::<i32>()
        //     && n >= 0
        // {
        //     nums.push(n);
        // } else {
        //     bad += 1;
        // }
    }
    println!("count:{}", nums.len());
    println!("bad: {bad}");
    if nums.is_empty() {
        println!("sum:{}", nums.iter().sum::<i32>());
        println!("min:{}", nums.iter().min().unwrap());
        println!("max:{}", nums.iter().max().unwrap());
    } else {
        println!("no data")
    }
}
