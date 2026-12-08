// Test helper: đưa stdin cho chương trình rồi lấy stdout. Mày KHÔNG cần sửa file này.
use std::io::{Read, Write};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

const LIMIT: u64 = 64 * 1024;

/// Trả về (stdout, thoát với exit code 0?).
/// Chạy quá 5 giây hoặc in quá 64 KB thì coi là lặp vô hạn và bị kill.
pub fn run(exe: &str, input: &str) -> (String, bool) {
    let mut child = Command::new(exe)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("không chạy được chương trình");
    // Chương trình có thể thoát trước khi đọc hết, nên bỏ qua lỗi ghi.
    let _ = child.stdin.take().unwrap().write_all(input.as_bytes());
    let mut stdout = child.stdout.take().unwrap().take(LIMIT);
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        let mut out = Vec::new();
        let _ = stdout.read_to_end(&mut out);
        let _ = sender.send(out);
    });
    let (out, finished) = match receiver.recv_timeout(Duration::from_secs(5)) {
        Ok(out) => {
            let finished = (out.len() as u64) < LIMIT;
            (out, finished)
        }
        Err(_) => (Vec::new(), false),
    };
    if !finished {
        let _ = child.kill();
    }
    let status = child.wait().expect("không đợi được chương trình");
    (
        String::from_utf8_lossy(&out).into_owned(),
        finished && status.success(),
    )
}
