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

fn main() {
    todo!()
}
