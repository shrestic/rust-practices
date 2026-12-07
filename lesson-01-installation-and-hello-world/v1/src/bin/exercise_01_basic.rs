//! # 🟢 Bài 01 — In đúng từng dòng
//!
//! Viết lại `main` để chương trình in ra **đúng 3 dòng** này (từng ký tự, từng dấu chấm):
//!
//! ```text
//! Hello, world!
//! I am learning Rust.
//! Rust is compiled ahead of time.
//! ```
//!
//! Yêu cầu:
//! - Xoá `todo!()` (macro báo "chưa làm", chạy tới là panic — chương trình dừng ngay với lỗi).
//! - Mỗi dòng là một lời gọi `println!` riêng, kết thúc bằng `;`.
//! - Chỉ dùng những gì đã học: `fn main`, `println!`, `;`, `{}` bao thân hàm.
//!
//! Chạy thử (Cargo — công cụ build của Rust — bài 2 mới học kỹ, giờ cứ copy lệnh):
//!
//! ```text
//! cargo run --bin exercise_01_basic
//! cargo test -p lesson_01_installation_and_hello_world_v1 --test test_exercise_01
//! ```
//!
//! Hoặc đúng kiểu bài học: `rustc src/bin/exercise_01_basic.rs` rồi `./exercise_01_basic`
//! (nhớ xoá file `exercise_01_basic` sinh ra sau khi thử xong).

fn main() {
    println!("Hello, world !");
    println!("I am learning Rust.");
    println!("Rust is compiled ahead of time.");
}
