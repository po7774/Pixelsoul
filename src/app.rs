//! Application state: chat messages, the face mood and a tiny state machine
//! (Idle -> Thinking -> Talking -> Idle) that will be driven by a real AI in v0.3.

use crate::face::{Mood, Rng};
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use std::time::{SystemTime, UNIX_EPOCH};

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
const MAX_MESSAGES: usize = 200;
const MAX_INPUT_CHARS: usize = 500;

// Placeholder replies until a real AI is connected (v0.3).
const REPLIES: [&str; 4] = [
    "I'm just a face for now. A real brain arrives in v0.3.",
    "No AI connected yet, but at least I look good, right?",
    "Hold on, I'm still learning how to think. Check back in the next version!",
    "Beep boop. This is a demo answer, the real ones are coming soon.",
];

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Sender {
    You,
    Bot,
    System,
}

pub struct Message {
    pub sender: Sender,
    pub text: String,
}

pub enum Phase {
    Idle,
    Thinking { ticks_left: u32 },
    Talking { reply: Vec<char>, shown: usize },
}

pub struct App {
    pub mood: Mood,
    pub phase: Phase,
    pub frame: u32,
    pub rng: Rng,
    pub input: String,
    pub messages: Vec<Message>,
    pub should_quit: bool,
}

impl App {
    pub fn new() -> Self {
        let seed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(1);
        let mut app = App {
            mood: Mood::Calm,
            phase: Phase::Idle,
            frame: 0,
            rng: Rng::new(seed),
            input: String::new(),
            messages: Vec::new(),
            should_quit: false,
        };
        app.system(&format!(
            "Pixelsoul v{}. No AI is connected yet (coming in v0.3). Type a message or /help.",
            VERSION
        ));
        app
    }

    pub fn busy(&self) -> bool {
        !matches!(self.phase, Phase::Idle)
    }

    fn push(&mut self, sender: Sender, text: String) {
        self.messages.push(Message { sender, text });
        if self.messages.len() > MAX_MESSAGES {
            self.messages.remove(0);
        }
    }

    fn system(&mut self, text: &str) {
        self.push(Sender::System, text.to_string());
    }

    fn set_mood(&mut self, mood: Mood) {
        self.mood = mood;
        self.phase = Phase::Idle;
        self.frame = 0;
    }

    /// Called every animation tick (about 4 times per second).
    pub fn tick(&mut self) {
        self.frame = self.frame.wrapping_add(1);
        let phase = std::mem::replace(&mut self.phase, Phase::Idle);
        self.phase = match phase {
            Phase::Idle => Phase::Idle,
            Phase::Thinking { ticks_left } => {
                if ticks_left > 1 {
                    Phase::Thinking {
                        ticks_left: ticks_left - 1,
                    }
                } else {
                    let i = (self.rng.next_u32() as usize) % REPLIES.len();
                    let reply: Vec<char> = REPLIES[i].chars().collect();
                    self.push(Sender::Bot, String::new());
                    self.mood = Mood::Talk;
                    Phase::Talking { reply, shown: 0 }
                }
            }
            Phase::Talking { reply, shown } => {
                let shown = (shown + 2).min(reply.len());
                if let Some(last) = self.messages.last_mut() {
                    last.text = reply[..shown].iter().collect();
                }
                if shown >= reply.len() {
                    self.mood = Mood::Calm;
                    Phase::Idle
                } else {
                    Phase::Talking { reply, shown }
                }
            }
        };
    }

    pub fn on_key(&mut self, key: KeyEvent) {
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL)
            && !key.modifiers.contains(KeyModifiers::ALT);
        match key.code {
            KeyCode::Esc => self.should_quit = true,
            KeyCode::Char('c') if ctrl => self.should_quit = true,
            KeyCode::F(1) => self.set_mood(Mood::Calm),
            KeyCode::F(2) => self.set_mood(Mood::Talk),
            KeyCode::F(3) => self.set_mood(Mood::Alarm),
            KeyCode::F(4) => self.set_mood(Mood::Think),
            KeyCode::Enter => self.submit(),
            KeyCode::Backspace => {
                self.input.pop();
            }
            KeyCode::Char(c) if !ctrl => {
                if self.input.chars().count() < MAX_INPUT_CHARS {
                    self.input.push(c);
                }
            }
            _ => {}
        }
    }

    fn submit(&mut self) {
        if self.busy() {
            return;
        }
        let text = self.input.trim().to_string();
        if text.is_empty() {
            return;
        }
        self.input.clear();
        if let Some(cmd) = text.strip_prefix('/') {
            let cmd = cmd.trim().to_lowercase();
            self.run_command(&cmd);
            return;
        }
        self.push(Sender::You, text);
        self.mood = Mood::Think;
        self.phase = Phase::Thinking { ticks_left: 8 };
    }

    fn run_command(&mut self, cmd: &str) {
        match cmd {
            "quit" | "q" | "exit" => self.should_quit = true,
            "clear" => self.messages.clear(),
            "help" => self.system(
                "Commands: /calm /talk /alarm /think /clear /quit. Keys: F1-F4 change the mood, Esc quits.",
            ),
            "calm" | "talk" | "alarm" | "think" => {
                if let Some(m) = Mood::parse(cmd) {
                    self.set_mood(m);
                }
            }
            other => {
                let msg = format!("Unknown command: /{}", other);
                self.system(&msg);
            }
        }
    }
}
