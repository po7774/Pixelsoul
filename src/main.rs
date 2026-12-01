mod face;

use face::{Mood, Rng, H};
use std::io::{self, BufRead, Write};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

fn prompt(out: &mut impl Write) {
    // The input line sits below the face and the status line.
    write!(out, "\x1b[{};1H\x1b[K\x1b[J> ", H + 3).ok();
    out.flush().ok();
}

fn main() {
    // Commands are read on a separate thread so the animation never stalls.
    let (tx, rx) = mpsc::channel::<String>();
    thread::spawn(move || {
        let stdin = io::stdin();
        for line in stdin.lock().lines() {
            match line {
                Ok(l) => {
                    if tx.send(l).is_err() {
                        break;
                    }
                }
                Err(_) => break,
            }
        }
    });

    let seed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(1);
    let mut rng = Rng::new(seed);
    let mut mood = Mood::Calm;
    let mut n: u32 = 0;
    let mut note = String::from("commands: calm, talk, alarm, think, q (quit)");
    let mut out = io::stdout();

    write!(out, "\x1b[2J").ok();
    prompt(&mut out);

    let tick = Duration::from_millis(250);
    loop {
        // Handle typed commands.
        let mut got_cmd = false;
        while let Ok(cmd) = rx.try_recv() {
            got_cmd = true;
            let c = cmd.trim().to_lowercase();
            if c == "q" || c == "quit" || c == "exit" {
                write!(out, "\x1b[0m\x1b[{};1H\x1b[J\n", H + 3).ok();
                out.flush().ok();
                return;
            }
            match Mood::parse(&c) {
                Some(m) => {
                    mood = m;
                    n = 0;
                    note = format!("mood: {}", m.label());
                }
                None => {
                    if !c.is_empty() {
                        note = format!("unknown command: {}", c);
                    }
                }
            }
        }
        if got_cmd {
            prompt(&mut out);
        }

        // Draw a frame. Save and restore the cursor so typing is not disturbed.
        let rows = face::render(mood, n, &mut rng);
        let (r, g, b) = mood.color();
        let mut buf = String::new();
        buf.push_str("\x1b7");
        buf.push_str(&format!("\x1b[38;2;{};{};{}m", r, g, b));
        for (i, line) in rows.iter().enumerate() {
            buf.push_str(&format!("\x1b[{};1H{}", i + 1, line));
        }
        buf.push_str("\x1b[0m");
        buf.push_str(&format!(
            "\x1b[{};1H\x1b[K[{}] {}",
            H + 1,
            mood.label(),
            note
        ));
        buf.push_str("\x1b8");
        write!(out, "{}", buf).ok();
        out.flush().ok();

        thread::sleep(tick);
        n = n.wrapping_add(1);
    }
}
 