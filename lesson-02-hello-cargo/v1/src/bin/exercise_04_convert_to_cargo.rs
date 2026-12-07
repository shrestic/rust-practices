//! # 🔴 Bài 04 — Biến project `rustc` thành project Cargo
//!
//! Thư mục `legacy_greeter/` (nằm cạnh `src/` của bài này) là một project kiểu bài #01:
//! chỉ có một file `main.rs`, build bằng `rustc`. Biến nó thành project Cargo đúng quy ước.
//!
//! Bài này được phép sửa ngoài `src/exercise_*.rs`: thư mục `legacy_greeter/` và
//! `Cargo.toml` ở gốc repo.
//!
//! ## Bước làm
//! 1. Dời `legacy_greeter/main.rs` vào đúng chỗ Cargo yêu cầu.
//! 2. Tạo `legacy_greeter/Cargo.toml` bằng một lệnh Cargo (đừng tự viết tay).
//!    Package phải tên `legacy_greeter`.
//!    Đọc KỸ output của lệnh. Nếu Cargo in `warning`, làm theo gợi ý ĐẦU TIÊN của nó
//!    (sửa `Cargo.toml` ở gốc repo) để bước 3 chạy được. Repo này là một "carworkspace"
//!    (gom nhiều package dùng chung một thư mục `target/`); chương 14 mới học kỹ,
//!    giờ chỉ cần làm theo đúng lời Cargo.
//! 3. Chạy `cargo run -p legacy_greeter`, phải in ra `Hello from a legacy project!`.
//! 4. Chạy `cargo build --release -p legacy_greeter`.
//!
//! Kiểm tra cấu trúc: `cargo test -p lesson_02_hello_cargo_v1 --test test_exercise_04`
//!
//! ## Ghi lại (tao chấm tay)
//! - `// LỆNH:` các lệnh mày đã gõ ở bước 1 và 2, theo thứ tự, và mày đã sửa gì ở
//!   `Cargo.toml` gốc.
//! - `// RUNNING:` dòng `Running ...` mà bước 3 in ra. Binary nằm ở đâu?
//!   Có nằm trong `legacy_greeter/target/` không?
//! - `// FINISHED:` dòng `Finished ...` của bước 3 và của bước 4. Khác nhau chữ nào, vì sao?
//! - `// WARNING:` Cargo cảnh báo gì, nói bằng lời của mày.
//! - `// VÌ SAO:` vì sao Cargo bắt code nằm trong `src/`, không để ở thư mục gốc?

// LỆNH:
// WARNING:
// RUNNING:
// FINISHED:
// VÌ SAO:

// Làm xong rồi. Nhát update quá

fn main() {}
