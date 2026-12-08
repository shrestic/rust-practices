# Bài 03 — Programming a Guessing Game — Hướng dẫn giải

> Làm xong hẵng đọc. Test và lời giải chạy bằng rustc/cargo 1.100.1, edition 2024.

```text
cargo test -p lesson_03_programming_a_guessing_game_v1 --no-fail-fast
```

Bài 02 đang bỏ comment mà chưa compile thì cả crate fail.

## 🟢 Bài 01 — Port script Python

- Không có list: giữ `count`, `sum`, `min`, `max` và cập nhật từng dòng. `min` bắt đầu bằng `u64::MAX`.
- `read_line` trả `Ok(0)` khi hết stdin. `for line in sys.stdin` tự dừng, Rust thì mày phải tự kiểm tra.
- `parse::<u64>` tự từ chối `-5`, nên không cần `if n < 0`.
- `min.min(n)`, `max.max(n)` là method của trait `Ord`.

```rust
use std::io;

fn main() {
    let (mut count, mut bad, mut sum, mut min, mut max) = (0, 0, 0u64, u64::MAX, 0u64);
    loop {
        let mut line = String::new();
        if io::stdin()
            .read_line(&mut line)
            .expect("Failed to read line")
            == 0
        {
            break;
        }
        let text = line.trim();
        if text == "done" {
            break;
        }
        if text.is_empty() {
            continue;
        }
        let n: u64 = match text.parse() {
            Ok(n) => n,
            Err(_) => {
                bad += 1;
                continue;
            }
        };
        count += 1;
        sum += n;
        min = min.min(n);
        max = max.max(n);
    }
    println!("count: {count}");
    println!("bad: {bad}");
    if count > 0 {
        println!("sum: {sum}");
        println!("min: {min}");
        println!("max: {max}");
    } else {
        println!("no data");
    }
}
```

## 🟡 Bài 02 — Lỗi compile

Compiler (1.100.1) báo theo 3 lượt:

| Lượt | Mã lỗi | Rust chặn gì | Python viết y vậy |
|---|---|---|---|
| 1 | E0433 | dùng `Ordering` mà chưa `use std::cmp::Ordering;` | `NameError`, lúc chạy tới dòng đó |
| 1 | E0308 | `read_line(&line)` cần `&mut String` | không có khái niệm mượn đọc / mượn sửa |
| 1 | E0308 | so `u32` với `&str` | `<` giữa int và str ném `TypeError` lúc chạy |
| 2 | E0004 | `match` thiếu `Err(_)` | thiếu `except` thì `ValueError` lúc gặp input xấu |
| 2 | E0004 | `match` thiếu `Ordering::Equal` | `match` không khớp case nào thì im lặng bỏ qua |
| 3 | E0596 | `line` không `mut` mà cho mượn sửa | chạy bình thường |
| 3 | E0384 | gán lại `total` không `mut` | chạy bình thường |

Sửa: thêm `use`, `let mut total`, `let mut line`, `&mut line`, arm `Err(_) => continue`,
`let limit = 100;`, arm `Ordering::Equal => println!("exact")`.

## 🟡 Bài 03 — Compile được, chạy sai

1. `guess` tạo ngoài `loop`: `read_line` nối thêm vào cuối, từ lượt hai `parse` luôn lỗi.
   Sửa: tạo `String::new()` trong loop.
2. Không kiểm tra EOF: `read_line` trả `Ok(0)`, parse lỗi, `continue` mãi mà không in gì.
   Sửa: 0 byte thì in `bye` và `break`.
3. `let mut tries = 0;` nằm trong `loop`: bị reset mỗi vòng. Sửa: đưa ra ngoài.
4. `tries += 1` đặt trước `parse` và kiểm tra khoảng: tính cả dòng rác. Sửa: tăng sau hai bước đó.
5. `(1..100)` không chứa 100. Sửa: `(1..=100)`.

## 🔴 Bài 04 — Máy đoán số

- Giữ khoảng `low..=high`; hết khả năng khi `low > high`.
- `lower` khi đoán 1 cho `high = 0`: vẫn hợp lệ với `u32`.
- `match answer.trim()` so thẳng `&str` với chuỗi literal. Arm `_` là bắt buộc.
- Trả lời sai thì `continue` trước khi tăng `tries`.

```rust
use std::io;

fn main() {
    let (mut low, mut high, mut tries) = (1u32, 100u32, 1);
    while low <= high {
        let guess = (low + high) / 2;
        println!("guess: {guess}");
        let mut answer = String::new();
        if io::stdin()
            .read_line(&mut answer)
            .expect("Failed to read line")
            == 0
        {
            println!("bye");
            return;
        }
        match answer.trim() {
            "higher" => low = guess + 1,
            "lower" => high = guess - 1,
            "correct" => {
                println!("found {guess} in {tries} tries");
                return;
            }
            _ => {
                println!("say higher, lower or correct");
                continue;
            }
        }
        tries += 1;
    }
    println!("you are cheating");
}
```
