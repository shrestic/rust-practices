//! # 🔴 Bài 05 — Refactor về đúng style rustfmt
//!
//! Chương trình bên dưới chạy đúng, nhưng format (cách trình bày code) rất xấu.
//! Viết lại cho đúng style chuẩn của rustfmt (công cụ format tự động của Rust), **bằng tay**:
//! - KHÔNG chạy `rustfmt`/`cargo fmt` để nó sửa hộ. Mục tiêu là thuộc style chuẩn.
//! - KHÔNG đổi output: vẫn phải in đúng 3 dòng như bây giờ.
//!
//! ```text
//! Hello, world!
//! Rust is fast.
//! Rust is safe.
//! ```
//!
//! Kiểm tra (cả 2 phải pass):
//!
//! ```text
//! cargo fmt -p lesson_01_installation_and_hello_world_v1 --check
//! cargo test -p lesson_01_installation_and_hello_world_v1 --test test_exercise_05
//! ```
//!
//! `--check` chỉ kiểm tra, không sửa file: nếu còn sai style nó in ra diff (chỗ khác biệt)
//! giữa code của mày và bản chuẩn. Đọc diff đó để biết còn sai chỗ nào.
//! Lưu ý: lúc chưa sửa, lệnh `cargo fmt --check` FAIL là đúng ý đồ.

fn  main( )
{
println!("Hello, world!") ;println!( "Rust is fast." );
        println!("Rust is safe.")
            ;
    }
