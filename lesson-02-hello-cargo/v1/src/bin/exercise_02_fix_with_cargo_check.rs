//! # 🟡 Bài 02 — Sửa lỗi bằng `cargo check`
//!
//! Đoạn code bị comment bên dưới có **nhiều** lỗi. Lần này không dùng `rustc`, chỉ dùng Cargo:
//!
//! 1. Xoá cái `fn main() { todo!() }` ở cuối file.
//! 2. Bỏ comment (xoá `// ` đầu dòng) đoạn code bên dưới.
//! 3. Chạy `cargo check --bin exercise_02_fix_with_cargo_check`.
//! 4. TRƯỚC KHI SỬA, ghi vào `// TRẢ LỜI 1:` : lần check đầu báo mấy lỗi, mỗi lỗi
//!    ở dòng nào của file (con số sau dấu `:` đầu tiên trong `--> ...rs:DÒNG:CỘT`), mã lỗi gì
//!    (nếu có, vd `E0423`).
//! 5. Sửa từng lỗi, chạy lại `cargo check` sau mỗi lần sửa, tới khi chỉ còn dòng `Finished`.
//!    Không đổi nội dung chuỗi.
//! 6. Chạy `cargo run --bin exercise_02_fix_with_cargo_check`, phải in ra:
//!
//! ```text
//! Cargo builds my code.
//! cargo check is fast.
//! cargo run builds, then runs.
//! ```
//!
//! Kiểm tra: `cargo test -p lesson_02_hello_cargo_v1 --test test_exercise_02`
//!
//! Câu hỏi thêm (`// TRẢ LỜI 2:`): đang sửa lỗi thế này, vì sao nên dùng `cargo check`
//! thay cho `cargo build`?

fn main() {
    println!("Cargo builds my code.");
    println!("cargo check is fast.");
    println!("cargo run builds, then runs.");
}

// TRẢ LỜI 1: Có 3 lỗi: Tên mian phải là main. println phải là println!. println! thứ 2 phải có ;
// TRẢ LỜI 2:  cargo check nó chắc trước khi complie thôi nó chưa có build code. Còn  cargo build là nó check nó build code luôn

// fn main() {
//     todo!()
// }
