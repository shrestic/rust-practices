# Bài 02 — Hello, Cargo! — Hướng dẫn giải

> Làm xong bài rồi hẵng đọc. Mọi output dưới đây là output thật, chạy trên cargo 1.100.1, edition 2024.
> Đường dẫn tuyệt đối và thời gian (`in 0.04s`) trên máy mày sẽ khác.

## Lệnh dùng chung

Đứng ở bất kỳ đâu trong repo `rust-practices/` (Cargo tự tìm `Cargo.toml` ở các thư mục cha):

```text
cargo run   --bin exercise_01_basic                    # chạy 1 bài
cargo check --bin exercise_02_fix_with_cargo_check     # chỉ kiểm tra compile
cargo test  -p lesson_02_hello_cargo_v1 --no-fail-fast # chạy hết test, không dừng ở test fail đầu tiên
```

Lưu ý: lúc bài 02 đang bỏ comment mà chưa sửa xong thì cả crate không compile, nên `cargo test -p
lesson_02_hello_cargo_v1` fail ở mọi bài. Đúng ý đồ: sửa xong mới chạy được.

---

## 🟢 Bài 01 — Bảng nhớ lệnh Cargo

**Lời giải:**

```rust
fn main() {
    println!("cargo new creates a project.");
    println!("cargo check checks the code without making a binary.");
    println!("cargo build puts the binary in target/debug.");
    println!("cargo run builds if needed, then runs.");
    println!("cargo build --release puts the binary in target/release.");
}
```

**Câu hỏi chạy 2 lần:** lần hai **không** có dòng `Compiling`, chỉ có `Finished` và `Running`. Cargo thấy file
nguồn không đổi nên không build lại, chạy luôn binary cũ (Rust Book 1.3, đoạn ngay sau `cargo run`).

**Hay sai chỗ nào:** gõ sai 1 ký tự → `assert_eq!` fail; so phần `left` (output của mày) với `right` (mong đợi).

---

## 🟡 Bài 02 — Sửa lỗi bằng `cargo check`

**Lần check đầu (thật), báo 3 lỗi cùng lúc:**

```text
error: expected `;`, found `println`
  --> lesson-02-hello-cargo/v1/src/bin/exercise_02_fix_with_cargo_check.rs:28:37
   |
28 |     println!("cargo check is fast.")
   |                                     ^ help: add `;` here
29 |     println!("cargo run builds, then runs.");
   |     ------- unexpected token

error[E0601]: `main` function not found in crate `exercise_02_fix_with_cargo_check`
  --> lesson-02-hello-cargo/v1/src/bin/exercise_02_fix_with_cargo_check.rs:30:2
   |
30 | }
   |  ^ consider adding a `main` function to `lesson-02-hello-cargo/v1/src/bin/exercise_02_fix_with_cargo_check.rs`

error[E0423]: cannot find function `println` in this scope
  --> lesson-02-hello-cargo/v1/src/bin/exercise_02_fix_with_cargo_check.rs:27:5
   |
27 |     println("Cargo builds my code.");
   |     ^^^^^^^ not found in this scope
   |
   = note: a macro named `println` exists in another namespace
help: use `!` to invoke the macro
   |
27 |     println!("Cargo builds my code.");
   |            +

Some errors have detailed explanations: E0423, E0601.
For more information about an error, try `rustc --explain E0423`.
error: could not compile `lesson_02_hello_cargo_v1` (bin "exercise_02_fix_with_cargo_check") due to 3 previous errors
```

Số dòng trên đúng khi mày đã xoá `fn main() { todo!() }` và bỏ comment mà không thêm/bớt dòng nào khác.

| Lỗi | Dòng | Nguyên nhân | Sửa |
|---|---|---|---|
| expected `;` (không có mã) | 28 | thiếu `;` giữa hai lệnh | thêm `;` sau `println!("cargo check is fast.")` |
| `E0601` | 30 (báo ở cuối file) | không có hàm `main`, vì gõ sai `mian` | đổi `fn mian` → `fn main` |
| `E0423` | 27 | thiếu `!`, Rust tìm hàm `println` | `println!(...)` |

**Lời giải:**

```rust
fn main() {
    println!("Cargo builds my code.");
    println!("cargo check is fast.");
    println!("cargo run builds, then runs.");
}
```

**Đọc đường dẫn lỗi:** `--> file.rs:28:37` = file, dòng 28, cột 37. Lỗi `E0601` chỉ vào dấu `}` cuối file vì
compiler đọc hết file mới biết là thiếu `main`.

**Trả lời 2:** `cargo check` bỏ bước tạo file thực thi nên thường nhanh hơn `cargo build`. Đang sửa lỗi thì mày
chỉ cần biết "còn compile được không", chưa cần binary (Rust Book 1.3, phần `cargo check`).
Sau khi sửa xong mới cần `cargo run` để xem output.

**Mẹo:** chạy `cargo fmt -p lesson_02_hello_cargo_v1` sau khi xoá code cũ để dọn dòng trống thừa.

---

## 🟡 Bài 03 — Đoán Cargo sẽ làm gì

Tất cả đáp án dưới đây tao đã chạy thật trong `/tmp/cargo-try`.

- **A.** `Cargo.toml`, `.git`, `.gitignore`, `src` (bên trong `src/main.rs`). `.git` + `.gitignore` có vì
  `/tmp/cargo-try` không phải git repo.
- **B.** Không có `target/debug/demo` (trong `target/debug` chỉ có `build`, `incremental`). **Có** `Cargo.lock`:
  `cargo check` cũng tạo nó. Sách chỉ nói `cargo build` lần đầu tạo `Cargo.lock`; đây là chi tiết tao thử thêm.
- **C.** In `Hello, world!` (bản cũ). File thực thi chỉ đổi khi build lại; sửa `main.rs` không đụng tới binary.
- **D.** Có dòng `Compiling demo v0.1.0 (...)`, vì file nguồn đã đổi. Dòng cuối: `Hello, Cargo!`.
  ```text
     Compiling demo v0.1.0 (/tmp/cargo-try/demo)
      Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.03s
       Running `target/debug/demo`
  Hello, Cargo!
  ```
- **E.** Trong `demo/src`: chạy được (Cargo tìm `Cargo.toml` ở thư mục cha). Ở `/tmp/cargo-try`:
  ```text
  error: could not find `Cargo.toml` in `/tmp/cargo-try` or any parent directory
  ```
- **F.** Không có `.git` (chỉ `Cargo.toml`, `src`), vì `demo/` đã là git repo. Muốn có: `cargo new inner --vcs=git`.
- **G.** `cargo build --release`, đo file `target/release/demo`. Bản debug không tối ưu, đo sẽ sai.
- **H.** Tự sửa: `Cargo.toml`, code trong `src/` (và `.gitignore` khi cần). Không bao giờ sửa tay: `Cargo.lock`
  (Cargo quản lý). Không commit: `target/` (output build, đã có trong `.gitignore`).

---

## 🔴 Bài 04 — Biến project `rustc` thành project Cargo

**Lệnh (đứng ở `lesson-02-hello-cargo/v1/`):**

```text
cd legacy_greeter
mkdir src
mv main.rs src/
cargo init
```

Không dùng `cargo new`: nó tạo thư mục mới, còn ở đây thư mục đã có sẵn → `cargo init`.
`cargo init` lấy tên thư mục làm tên package, nên ra `name = "legacy_greeter"`. Không có `.git` mới vì repo đã là git repo.

**Warning thật:**

```text
    Creating binary (application) package
warning: compiling this new package may not work due to invalid workspace configuration

current package believes it's in a workspace when it's not:
current:   .../lesson-02-hello-cargo/v1/legacy_greeter/Cargo.toml
workspace: .../rust-practices/Cargo.toml

this may be fixable by adding `lesson-02-hello-cargo/v1/legacy_greeter` to the `workspace.members` array of the manifest located at: .../rust-practices/Cargo.toml
Alternatively, to keep it out of the workspace, add the package to the `workspace.exclude` array, or add an empty `[workspace]` table to the package's manifest.
```

Nghĩa: package mới nằm trong thư mục của workspace nhưng chưa được khai báo là thành viên. Chưa sửa mà chạy
`cargo run -p legacy_greeter` thì báo:

```text
error: package(s) `legacy_greeter` not found in workspace `.../rust-practices`
```

Làm theo gợi ý đầu tiên, `Cargo.toml` gốc thành:

```toml
[workspace]
resolver = "3"
members = ["lesson-01-installation-and-hello-world/v1", "lesson-02-hello-cargo/v1", "lesson-02-hello-cargo/v1/legacy_greeter"]
```

📌 Bổ sung: thử thật cho thấy nếu thư mục cha **không** phải một package thì `cargo init` tự thêm vào `members`
(in ra `Adding ... as member of workspace`). Ở đây `legacy_greeter/` nằm trong package `lesson_02_hello_cargo_v1`
nên Cargo chỉ cảnh báo. Workspace học ở chương 14.

**Chạy (thật):**

```text
$ cargo run -p legacy_greeter
   Compiling legacy_greeter v0.1.0 (.../lesson-02-hello-cargo/v1/legacy_greeter)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.06s
     Running `target/debug/legacy_greeter`
Hello from a legacy project!
$ cargo build --release -p legacy_greeter
   Compiling legacy_greeter v0.1.0 (.../lesson-02-hello-cargo/v1/legacy_greeter)
    Finished `release` profile [optimized] target(s) in 0.04s
```

- **RUNNING:** `target/debug/legacy_greeter` tính từ **gốc repo**, không nằm trong `legacy_greeter/target/`.
  Các package trong một workspace dùng chung thư mục `target/` ở gốc.
- **FINISHED:** `dev` + `[unoptimized + debuginfo]` so với `release` + `[optimized]`. Hai profile: dev để build
  nhanh khi sửa code, release để tối ưu khi giao cho người dùng.
- **VÌ SAO `src/`:** quy ước của Cargo: code trong `src/`, thư mục gốc để README, license, file cấu hình. Ai mở
  project Cargo nào cũng biết code ở đâu (Rust Book 1.3).

**Hay sai:** copy thay vì dời `main.rs` (test `main_rs_moved_into_src` fail); tự viết `Cargo.toml` tay; bỏ qua warning
rồi thắc mắc vì sao `-p legacy_greeter` không tìm thấy.
