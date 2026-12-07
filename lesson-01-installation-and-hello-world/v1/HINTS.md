# Bài 01 — Installation and Hello, World! — Hướng dẫn giải

> Làm xong bài rồi hẵng đọc. Mọi lỗi compiler dưới đây là output thật, chạy trên rustc/cargo 1.100.1,
> edition 2024. Số dòng trong lỗi (`:24:5`...) phụ thuộc file của mày, có thể lệch một chút.

## Lệnh dùng chung

Chạy ở thư mục gốc repo (`rust-practices/`). Cargo là bài 2, giờ cứ copy:

```text
cargo build                                                    # compile tất cả bài
cargo run --bin exercise_01_basic                              # chạy 1 bài
cargo test -p lesson_01_installation_and_hello_world_v1        # chạy hết test
cargo fmt  -p lesson_01_installation_and_hello_world_v1 --check  # kiểm tra style (bài 05)
```

Lưu ý: `cargo build` compile **mọi** file trong `src/bin/`. Bài 02/03 lúc mày bỏ comment mà chưa sửa
thì cả `cargo build` lẫn `cargo test` sẽ fail ở bài đó. Đúng ý đồ: sửa xong mới chạy được.

---

## 🟢 Bài 01 — In đúng từng dòng

**Lời giải:**

```rust
fn main() {
    println!("Hello, world!");
    println!("I am learning Rust.");
    println!("Rust is compiled ahead of time.");
}
```

**Vì sao đúng:** mỗi lần gọi `println!` in ra một dòng (tự thêm xuống dòng ở cuối). Ba lời gọi → ba dòng,
đúng thứ tự trong code.

**Hay sai chỗ nào:**

- Quên xoá `todo!()` hoặc chưa sửa gì → test fail, stderr có dòng:
  ```text
  thread 'main' (...) panicked at lesson-01-installation-and-hello-world/v1/src/bin/exercise_01_basic.rs:27:5:
  not yet implemented
  ```
  `todo!()` là macro (có dấu `!`) đánh dấu "chưa viết", chạy tới là panic (chương trình dừng ngay với lỗi).
- Gõ sai 1 ký tự (thiếu dấu chấm, sai hoa/thường, thừa dấu cách) → `assert_eq!` fail. Test so sánh
  **chính xác từng byte**, đọc phần `left` (output của mày) và `right` (output mong đợi) để thấy chỗ lệch.
- Quên `!` → lỗi `E0423`, xem bài 02. Quên `;` giữa hai lệnh → xem bài 03.

---

## 🟡 Bài 02 — Thiếu dấu `!`

**Lỗi thật khi bỏ comment mà chưa sửa:**

```text
error[E0423]: cannot find function `println` in this scope
  --> lesson-01-installation-and-hello-world/v1/src/bin/exercise_02_fix_missing_bang.rs:24:5
   |
24 |     println("Hello, world!");
   |     ^^^^^^^ not found in this scope
   |
   = note: a macro named `println` exists in another namespace
help: use `!` to invoke the macro
   |
24 |     println!("Hello, world!");
   |            +

For more information about this error, try `rustc --explain E0423`.
error: could not compile `lesson_01_installation_and_hello_world_v1` (bin "exercise_02_fix_missing_bang") due to 1 previous error
```

**Lời giải:** thêm `!` vào dòng đầu, giữ nguyên chuỗi:

```rust
fn main() {
    println!("Hello, world!");
    println!("println! is a macro, not a function.");
}
```

Nhớ xoá luôn cái `fn main() { todo!() }` cũ. Để lại thì có 2 hàm `main` → không compile.

**Đọc lỗi thế nào:**

- `println(...)` không có `!` → compiler đi tìm một **function** tên `println`. Không có function nào tên
  vậy → `cannot find function`.
- Dòng `note` nói rõ: có một **macro** tên `println`, nhưng nó nằm ở chỗ khác (namespace — "không gian tên",
  function và macro được tra ở hai nơi khác nhau).
- Dòng `help` chỉ luôn cách sửa: thêm `+` ngay chỗ cần `!`. Tập thói quen đọc `help:` trước — rustc
  thường gợi ý đúng cách sửa.
- Muốn đọc giải thích dài: `rustc --explain E0423`.

**Đáp án câu hỏi thêm (gợi ý):** sách (ch 1.2) nói: có `!` nghĩa là đang gọi macro chứ không phải function
thường, và macro **không phải lúc nào cũng tuân theo cùng luật với function**. Dấu `!` bắt buộc giúp người
đọc code nhìn là biết ngay "cái này có luật riêng". Macro chi tiết hơn ở ch 20.5 (bài 65 trong roadmap) —
giờ chỉ cần nhớ: `println!` là macro, gọi phải có `!`.

---

## 🟡 Bài 03 — Lỗi này che lỗi kia

Code gốc có 2 lỗi: **thiếu `}`** đóng hàm `main`, và **thiếu `;`** sau `println!("Hello, world!")`.

**Lần build 1 — lỗi thật:**

```text
error: this file contains an unclosed delimiter
  --> lesson-01-installation-and-hello-world/v1/src/bin/exercise_03_fix_semicolon_and_brace.rs:28:2
   |
22 | fn main() {
   |           - unclosed delimiter
...
28 |
   | ^

error: could not compile `lesson_01_installation_and_hello_world_v1` (bin "exercise_03_fix_semicolon_and_brace") due to 1 previous error
```

→ `{` ở dòng `fn main() {` không có `}` đóng (unclosed delimiter — dấu ngoặc mở mà chưa đóng).
Compiler đọc tới hết file (dòng 28) vẫn không thấy. Sửa: thêm `}` sau dòng `println!` cuối cùng.

**Lần build 2 — lỗi thật:**

```text
error: expected `;`, found `println`
  --> lesson-01-installation-and-hello-world/v1/src/bin/exercise_03_fix_semicolon_and_brace.rs:23:30
   |
23 |     println!("Hello, world!")
   |                              ^ help: add `;` here
24 |     println!("Statements end with a semicolon.");
   |     ------- unexpected token

error: could not compile `lesson_01_installation_and_hello_world_v1` (bin "exercise_03_fix_semicolon_and_brace") due to 1 previous error
```

→ Hai lệnh dính nhau, không có `;` ngăn cách. Compiler đang chờ `;` thì gặp chữ `println` của dòng sau.
Sửa: thêm `;` cuối dòng 23 (đúng chỗ `help: add ; here` chỉ).

**Lời giải:**

```rust
fn main() {
    println!("Hello, world!");
    println!("Statements end with a semicolon.");
}
```

**Bài học:**

- Lần 1 compiler **chỉ báo lỗi ngoặc**, không nhắc gì tới `;`. Quan sát thực tế ở trên: lỗi ngoặc
  chưa khớp được báo trước rồi dừng luôn, lỗi `;` chỉ hiện khi ngoặc đã đúng. Vậy nên: **sửa lỗi đầu tiên,
  build lại**, đừng hoảng khi sửa xong lại ra lỗi mới — đó là tiến bộ, không phải lùi.
- `;` là để **ngăn cách** các statement (câu lệnh). Sách ch 1.2: hầu hết dòng code Rust kết thúc bằng `;`.
  Thiếu `;` giữa hai lệnh là lỗi; còn thiếu `;` ở lệnh cuối cùng thì lại compile được — xem bài 04 câu A.
- Ghi đúng mỗi lần: `LỖI 1: this file contains an unclosed delimiter → thêm }`,
  `LỖI 2: expected ;, found println → thêm ; cuối dòng Hello, world!`.

---

## 🟡 Bài 04 — Đoán output / đoán có compile không

Tất cả đã chạy thật bằng `rustc --edition 2024 <file>.rs` rồi `./<file>`.

**A — Compile được.** In ra:

```text
Hello, world!
```

Dòng cuối thiếu `;` nhưng vẫn chạy. Lý do: `{}` trong Rust coi dòng cuối không có `;` là "giá trị trả về"
của khối. Cái này học kỹ ở ch 3.3 (bài 6 — statement vs expression). Giờ chỉ cần biết: **thiếu `;` ở cuối
cùng không lỗi, thiếu `;` giữa hai lệnh thì lỗi** (bài 03). Vẫn nên viết `;` cho đúng như ví dụ trong sách.

**B — Compile được.** In ra:

```text
Hello,
world!
```

Compiler không quan tâm xuống dòng hay khoảng trắng; nó chỉ cần `{}`, `;`, `!` đúng chỗ. Hai lời gọi
`println!` → hai dòng output. Viết dồn một dòng thế này chạy đúng nhưng **sai style** — đó là việc của
rustfmt (bài 05).

**C — KHÔNG compile.** Lỗi thật:

```text
error[E0601]: `main` function not found in crate `c`
 --> c.rs:3:2
  |
3 | }
  |  ^ consider adding a `main` function to `c.rs`

error: aborting due to 1 previous error

For more information about this error, try `rustc --explain E0601`.
```

Rust phân biệt hoa/thường: `Main` khác `main`. Sách ch 1.2: `main` là hàm đặc biệt, luôn là code chạy đầu
tiên trong mọi chương trình Rust chạy được. Không có `main` → compiler không biết bắt đầu từ đâu.
(`c` trong lỗi là tên crate, lấy từ tên file `c.rs` tao dùng để thử; file của mày tên khác thì khác.)

**D — Compile được.** In ra:

```text
Rust
is
fast
```

Mỗi **lời gọi** `println!` in một dòng, chứ không phải mỗi **dòng code**. Hai lời gọi chung một dòng code
vẫn ra hai dòng output.

**E — In ra `Hello, world!` (bản CŨ).** Chạy thật:

```text
$ ./main
Hello, world!
$ # sửa main.rs thành "Hello, Rust!", không compile lại
$ ./main
Hello, world!
$ rustc main.rs && ./main
Hello, Rust!
```

Rust là ngôn ngữ ahead-of-time compiled (compile trước, chạy sau): `rustc` dịch `main.rs` ra file thực thi
`main` riêng biệt. `./main` chạy file đó, không đọc lại `main.rs`. Sửa source mà không compile lại thì vẫn
chạy bản cũ. Cũng vì thế sách nói: mày có thể đưa file `main` cho người khác chạy mà máy họ không cần cài Rust.

**F — `main` và `main.rs`.** Chạy thật trên Linux:

```text
$ rustc main.rs
$ ls
main
main.rs
```

`main` là file thực thi (executable — file chạy được). Theo sách ch 1.2, trên Windows sẽ thấy
`main.exe`, `main.pdb` (file chứa thông tin debug) và `main.rs`.

**Chấm:** mỗi câu đúng cả phần "compile không" lẫn output/giải thích mới tính điểm trọn.

---

## 🔴 Bài 05 — Refactor về style rustfmt

**Lời giải:**

```rust
fn main() {
    println!("Hello, world!");
    println!("Rust is fast.");
    println!("Rust is safe.");
}
```

**Diff thật của `cargo fmt -p lesson_01_installation_and_hello_world_v1 --check` trên code gốc**
(`-` là code hiện tại, `+` là bản chuẩn):

```text
-fn  main( )
-{
-println!("Hello, world!") ;println!( "Rust is fast." );
-        println!("Rust is safe.")
-            ;
-    }
+fn main() {
+    println!("Hello, world!");
+    println!("Rust is fast.");
+    println!("Rust is safe.");
+}
```

Lúc chưa sửa, lệnh này in diff và FAIL (exit code khác 0). **Đúng ý đồ.** Sửa đúng thì nó không in gì
và pass.

**Các luật style đã sửa:**

| Code xấu | Chuẩn | Vì sao |
|---|---|---|
| `fn  main( )` | `fn main()` | 1 dấu cách sau `fn`, không có cách trong `()` |
| `{` xuống dòng riêng | `fn main() {` | Sách ch 1.2: `{` nằm cùng dòng khai báo hàm, cách 1 dấu cách |
| 2 lệnh chung một dòng | mỗi lệnh 1 dòng | dễ đọc, dễ diff |
| thụt 0 hoặc 8 dấu cách | thụt 4 dấu cách | Sách ch 1.2: Rust style thụt lề 4 dấu cách, không dùng tab |
| `println!( "..." )` | `println!("...")` | không có cách trong ngoặc |
| `) ;` hoặc `;` ở dòng riêng | `);` | `;` dính liền cuối lệnh |
| `}` thụt vào | `}` sát lề trái | `}` thẳng cột với `fn` |

**Vì sao Rust có rustfmt:** để mọi project Rust trông giống nhau, khỏi cãi nhau về style. Compiler không
quan tâm format (output vẫn đúng ngay từ đầu — test stdout pass từ trước khi sửa), nhưng người đọc code thì có.
Trong thực tế mày cứ để rustfmt tự sửa; bài này bắt làm tay để mày thuộc style chuẩn.

**Bẫy:** `cargo fmt --check` kiểm tra **mọi file** trong crate, không chỉ bài 05. Nếu lúc xoá
`fn main() { todo!() }` ở bài 02/03 mày để thừa dòng trống ở cuối file, nó cũng báo diff kiểu này:

```text
Diff in .../src/bin/exercise_02_fix_missing_bang.rs:26:
 }
 
 // TRẢ LỜI:
-
 
```

→ xoá dòng trống thừa cuối file là hết.
