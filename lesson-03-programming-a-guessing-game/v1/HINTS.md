# Bài 03 — Programming a Guessing Game — Hướng dẫn giải

> Làm xong bài rồi hẵng đọc. Mọi output dưới đây chạy thật bằng rustc/cargo 1.100.1, edition 2024,
> crate `rand` 0.10.4 (bản `Cargo.lock` của repo đang khoá). Số bí mật mỗi lần chạy khác nhau.

## Lệnh dùng chung

Đứng ở bất kỳ đâu trong repo `rust-practices/`:

```text
cargo run   --bin exercise_01_basic                                  # chạy 1 bài
cargo check --bin exercise_02_fix_compile_errors                     # chỉ kiểm tra compile
cargo test  -p lesson_03_programming_a_guessing_game_v1 --no-fail-fast  # chạy hết test
```

Test chơi game của mày như một người thật: đoán 50, rồi chia đôi khoảng theo `Too small!` / `Too big!`.
Vì vậy chuỗi in ra phải đúng từng ký tự như sách.

Lúc bài 02 đang bỏ comment mà chưa sửa xong thì cả crate không compile, nên `cargo test -p ...`
fail ở mọi bài. Đúng ý đồ: sửa xong mới chạy được.

---

## 🟢 Bài 01 — Gõ lại game theo từng bước

**Lời giải:** đúng Listing 2-6 của sách.

```rust
use std::cmp::Ordering;
use std::io;

use rand::prelude::*;

fn main() {
    println!("Guess the number!");

    let secret_number = rand::rng().random_range(1..=100);

    loop {
        println!("Please input your guess.");

        let mut guess = String::new();

        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");

        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };

        println!("You guessed: {guess}");

        match guess.cmp(&secret_number) {
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too big!"),
            Ordering::Equal => {
                println!("You win!");
                break;
            }
        }
    }
}
```

**Test nào bắt lỗi gì:**

| Test fail | Nguyên nhân hay gặp |
|---|---|
| `starts_with_title_and_never_prints_the_secret` | Quên xoá dòng `The secret number is` (bước 6), hoặc gõ sai chuỗi |
| `wins_by_guessing_and_stops_after_win` | Thiếu `break` sau `You win!`: thắng rồi vẫn hỏi tiếp |
| `hints_are_too_small_or_too_big` | Đảo `Too small!` / `Too big!`, hoặc `cmp` ngược chiều (`secret_number.cmp(&guess)`) |
| `non_number_asks_again_instead_of_crashing` | Vẫn dùng `expect` cho `parse`, hoặc in thêm gì đó khi parse lỗi |

**Quên `trim()`** thì mọi số đều parse lỗi (`"50\n"` → `Err(InvalidDigit)`), game hỏi lại mãi, test nào cũng fail.

---

## 🟢 Bài 02 — Sửa lỗi compile từng lượt

Đây là lỗi thật khi bỏ comment tại chỗ (giữ nguyên các dòng comment phía trên, xoá `main` có `todo!()`).
Số dòng của mày có thể lệch nếu mày thêm/xoá dòng theo thứ tự khác.

**Lượt 1:** 5 lỗi.

| Mã | Dòng | Lỗi | Sửa |
|---|---|---|---|
| E0433 | 53, 54, 55 | `cannot find type Ordering in this scope` | Thêm `use std::cmp::Ordering;` |
| E0308 | 47 | `types differ in mutability`: đòi `&mut String`, nhận `&String` | `.read_line(&mut guess)` |
| E0308 | 52 | `expected &String, found &{integer}` | Thêm dòng `let guess: u32 = guess.trim().parse().expect("Please type a number!");` ngay trước `println!("You guessed: {guess}");` |

Dòng E0308 ở dòng 52 có kèm `help` gợi ý gọi `Iterator::cmp`. **Đừng làm theo**: compiler đoán nhầm ý mày.

**Lượt 2:** 1 lỗi MỚI, trước đó không thấy:

```text
error[E0596]: cannot borrow `guess` as mutable, as it is not declared as mutable
  --> .../exercise_02_fix_compile_errors.rs:48:20
help: consider changing this to be mutable
```

Sửa: `let mut guess = String::new();`. Vì sao lượt 1 không báo: compiler kiểm tra kiểu trước, kiểm tra
mượn (`&mut`) sau. Còn lỗi kiểu thì nó dừng trước bước kiểm tra mượn. Bài học: **sửa xong một lượt thì
chạy `cargo check` lại**, đừng nghĩ lượt đầu đã liệt kê hết lỗi.

**Vì sao dòng đổi kiểu phải đặt TRƯỚC `println!`:** đặt sau thì `guess` lúc in vẫn là String còn `\n`,
output có dòng trống thừa và test fail.

**Lời giải:**

```rust
use std::cmp::Ordering;
use std::io;

fn main() {
    println!("Guess the number!");

    let secret_number = 42;

    println!("Please input your guess.");

    let mut guess = String::new();

    io::stdin()
        .read_line(&mut guess)
        .expect("Failed to read line");

    let guess: u32 = guess.trim().parse().expect("Please type a number!");

    println!("You guessed: {guess}");

    match guess.cmp(&secret_number) {
        Ordering::Less => println!("Too small!"),
        Ordering::Greater => println!("Too big!"),
        Ordering::Equal => println!("You win!"),
    }
}
```

`secret_number` ở đây là `u32` (suy từ phép so với `guess: u32`), không phải `i32`.

---

## 🟡 Bài 03 — Đoán trước, chạy sau

**A.** Output thật:

```text
You guessed: 42

thread 'main' (16253) panicked at src/main.rs:11:47:
Please type a number!: ParseIntError { kind: InvalidDigit }
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

Exit code 101. `String` tạo NGOÀI loop, `read_line` nối thêm: lần 2 `guess` là `"42\n7\n"`, trim còn
`"42\n7"`, có `\n` ở giữa nên parse lỗi, `expect` crash. (Số trong ngoặc sau `thread 'main'` khác mỗi lần chạy.)

**B.** `"007"` → `Ok(7)`. `" 4 2 "` → `Err(InvalidDigit)` (trim chỉ bỏ hai đầu, dấu cách ở giữa vẫn còn).
`"12\n"` → `Ok(12)`. `"-5"` → `Err(InvalidDigit)` (`u32` không có số âm).

**C.**
1. `0.10.4`: có `Cargo.lock` thì Cargo dùng đúng bản ghi trong đó.
2. `0.10.6`: `cargo update` lấy bản mới nhất trong `^0.10.1` (từ 0.10.1 tới dưới 0.11.0). Bỏ qua 0.11.0.
3. Sửa `Cargo.toml` thành `rand = "0.11.0"` rồi build. API có thể đổi, code có thể hỏng.

**D.** Listing 2-3: `i32` (mặc định của số nguyên khi không có gì khác chỉ định). Listing 2-6: `u32`,
vì `secret_number` được so với `guess: u32`, Rust suy ra cùng kiểu.

**E.** Không compile. Lỗi thật:

```text
error[E0599]: no method named `random_range` found for struct `ThreadRng` in the current scope
...
    = help: items from traits can only be used if the trait is in scope
...
help: trait `RngExt` which provides `random_range` is implemented but not in scope; perhaps you want to import it
    |
  1 + use rand::RngExt;
```

`random_range` là method của trait `RngExt`. Trait chưa vào scope thì không gọi được method của nó.
Compiler gợi ý `use rand::RngExt;`; sách dùng `use rand::prelude::*;` (prelude có `RngExt`).

**F.** Không khác. Ba pattern `Less`, `Greater`, `Equal` không chồng lên nhau, mỗi giá trị chỉ khớp đúng
một arm, nên thứ tự không đổi kết quả. (Thứ tự chỉ quan trọng khi một giá trị khớp nhiều arm, vd có `_`.)

---

## 🟡 Bài 04 — Viết lại cho chuẩn, rồi đếm

**Lời giải:**

```rust
use std::cmp::Ordering;
use std::io;

use rand::prelude::*;

fn main() {
    println!("Guess the number!");

    let secret_number = rand::rng().random_range(1..=100);
    let mut guesses = 0;

    loop {
        println!("Please input your guess.");

        let mut guess = String::new();

        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");

        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };

        guesses = guesses + 1;

        println!("You guessed: {guess}");

        match guess.cmp(&secret_number) {
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too big!"),
            Ordering::Equal => {
                println!("You win!");
                println!("Guesses: {guesses}");
                break;
            }
        }
    }
}
```

**Chỗ hay sai:**
- Đặt `let mut guesses = 0;` BÊN TRONG `loop`: mỗi vòng reset về 0, lúc thắng luôn in `Guesses: 1`.
- Cộng trước `match ... parse`: gõ chữ cũng bị tính. Phải cộng SAU khi parse thành công.
- Quên `mut` ở `guesses` → lỗi `E0384` (gán lại biến immutable).

**Clippy:** sẽ báo `manual implementation of an assign operation` ở `guesses = guesses + 1` và gợi ý
`guesses += 1`. `+=` học ở chương 3; dùng cách nào tao cũng chấm đúng.

---

## 🔴 Bài 05 — EOF và khoảng 1..=100

**Lời giải** (chỉ dùng đồ chương 2):

```rust
        let bytes = io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");

        match bytes {
            0 => {
                println!("Bye!");
                break;
            }
            _ => {}
        }

        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };

        match guess.cmp(&1) {
            Ordering::Less => {
                println!("Please type a number between 1 and 100.");
                continue;
            }
            _ => {}
        }

        match guess.cmp(&100) {
            Ordering::Greater => {
                println!("Please type a number between 1 and 100.");
                continue;
            }
            _ => {}
        }
```

Phần còn lại giữ nguyên Listing 2-6.

**Vì sao chạy đúng:**
- `expect` trả về giá trị trong `Ok`, tức số byte đã đọc. Tài liệu std: `Ok(0)` nghĩa là stream đã tới EOF.
  Gõ Enter trống vẫn là 1 byte (`\n`), nên chỉ EOF mới ra 0.
- Kiểm tra EOF phải đặt TRƯỚC `parse`: để sau thì chuỗi rỗng parse lỗi, `continue` chạy trước, không bao giờ
  tới chỗ kiểm tra.
- `_ => {}` là arm "không làm gì" cho mọi trường hợp còn lại. Thiếu nó thì `match` không phủ hết giá trị
  và không compile.
- `u32` không âm, nên "nhỏ hơn 1" chỉ có số 0.

**Chỗ hay sai:**
- Kiểm tra khoảng SAU `println!("You guessed: ...")`: test `out_of_range_is_rejected` fail vì in thừa dòng.
- Dùng `Ordering::Greater` cho cả hai đầu: 0 lọt qua.
- `break` thay vì `continue` khi ngoài khoảng: gõ 0 là thoát game.

**Clippy:** báo `you seem to be trying to use match for an equality check. Consider using if` ở 3 chỗ
`match ... _ => {}`. `if` là chương 3.5; bài này được phép giữ `match`, tao không trừ điểm cảnh báo này.
