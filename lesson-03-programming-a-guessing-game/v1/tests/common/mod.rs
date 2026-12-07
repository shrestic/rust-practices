// Test helper: chạy game như một người chơi thật (tìm kiếm nhị phân 1..=100).
// Mày KHÔNG cần sửa file này.
#![allow(dead_code)]

use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};

pub struct Game {
    pub transcript: String,
    pub search_guesses: u32,
    pub won: bool,
    pub prompt_after_win: bool,
    pub exited_ok: bool,
}

/// Gửi lần lượt `first_inputs`, sau đó:
/// - `search == true`: tự đoán bằng tìm kiếm nhị phân dựa trên "Too small!" / "Too big!".
/// - `search == false`: đóng stdin (EOF) và đọc tới khi game thoát.
pub fn play(exe: &str, first_inputs: &[&str], search: bool) -> Game {
    let mut child = Command::new(exe)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("không chạy được game");
    let mut stdin = Some(child.stdin.take().unwrap());
    let mut out = BufReader::new(child.stdout.take().unwrap());
    let (mut lo, mut hi) = (1i64, 100i64);
    let mut pending = first_inputs.iter();
    let mut game = Game {
        transcript: String::new(),
        search_guesses: 0,
        won: false,
        prompt_after_win: false,
        exited_ok: false,
    };
    let mut last_guess: Option<i64> = None;
    let mut line = String::new();
    let mut lines_read = 0;
    loop {
        line.clear();
        if out.read_line(&mut line).unwrap_or(0) == 0 {
            break;
        }
        lines_read += 1;
        if lines_read > 2000 {
            break; // game lặp vô hạn
        }
        game.transcript.push_str(&line);
        match line.trim_end() {
            "Please input your guess." => {
                if game.won {
                    game.prompt_after_win = true;
                    break;
                }
                let input = match pending.next() {
                    Some(s) => {
                        last_guess = None;
                        s.to_string()
                    }
                    None if search && lo <= hi => {
                        let g = (lo + hi) / 2;
                        last_guess = Some(g);
                        game.search_guesses += 1;
                        g.to_string()
                    }
                    None => {
                        stdin = None; // đóng stdin -> EOF
                        continue;
                    }
                };
                if let Some(s) = stdin.as_mut()
                    && writeln!(s, "{input}").is_err()
                {
                    break;
                }
            }
            "Too small!" => {
                if let Some(g) = last_guess {
                    lo = g + 1;
                }
            }
            "Too big!" => {
                if let Some(g) = last_guess {
                    hi = g - 1;
                }
            }
            "You win!" => game.won = true,
            _ => {}
        }
    }
    drop(stdin);
    let _ = child.kill();
    let status = child.wait().expect("không đợi được game");
    game.exited_ok = status.success();
    game
}

/// Chạy game với toàn bộ stdin cho trước, trả về (stdout, thoát bình thường?).
pub fn run_with_input(exe: &str, input: &str) -> (String, bool) {
    let mut child = Command::new(exe)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("không chạy được chương trình");
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .expect("không ghi được stdin");
    let output = child
        .wait_with_output()
        .expect("không đợi được chương trình");
    (
        String::from_utf8_lossy(&output.stdout).into_owned(),
        output.status.success(),
    )
}
