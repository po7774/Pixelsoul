//! Drawing code: the face panel, the chat log, the input box and the help line.

use crate::app::{App, Sender, VERSION};
use crate::face;
use ratatui::{
    layout::{Constraint, Layout, Rect},
    style::{Color, Style},
    text::{Line, Span, Text},
    widgets::{Block, Paragraph},
    Frame,
};

pub fn draw(f: &mut Frame, app: &mut App) {
    let area = f.area();
    // Wide terminals: face on the left, chat on the right.
    // Narrow terminals: face on top, chat below.
    let [face_area, chat_area] = if area.width >= 80 {
        Layout::horizontal([
            Constraint::Length(face::W as u16 + 2),
            Constraint::Min(20),
        ])
            .areas(area)
    } else {
        Layout::vertical([
            Constraint::Length(face::H as u16 + 2),
            Constraint::Min(8),
        ])
            .areas(area)
    };
    draw_face(f, app, face_area);
    draw_chat(f, app, chat_area);
}

fn draw_face(f: &mut Frame, app: &mut App, area: Rect) {
    let rows = face::render(app.mood, app.frame, &mut app.rng);
    let (r, g, b) = app.mood.color();
    let color = Color::Rgb(r, g, b);
    let lines: Vec<Line> = rows.into_iter().map(Line::from).collect();
    let title = format!(" Pixelsoul v{} - {} ", VERSION, app.mood.label());
    let widget = Paragraph::new(Text::from(lines))
        .style(Style::default().fg(color))
        .block(
            Block::bordered()
                .title(title)
                .border_style(Style::default().fg(color)),
        );
    f.render_widget(widget, area);
}

fn draw_chat(f: &mut Frame, app: &App, area: Rect) {
    let [log_area, input_area, help_area] = Layout::vertical([
        Constraint::Min(3),
        Constraint::Length(3),
        Constraint::Length(1),
    ])
        .areas(area);

    // Chat log: wrap every message and show only the last lines that fit.
    let block = Block::bordered().title(" Chat ");
    let inner = block.inner(log_area);
    let width = inner.width.max(1) as usize;
    let height = inner.height as usize;
    let mut lines: Vec<Line> = Vec::new();
    for m in &app.messages {
        let (name, color) = match m.sender {
            Sender::You => ("you", Color::Cyan),
            Sender::Bot => ("pixelsoul", Color::Magenta),
            Sender::System => ("system", Color::DarkGray),
        };
        let full = format!("{}: {}", name, m.text);
        for l in wrap(&full, width) {
            lines.push(Line::from(Span::styled(l, Style::default().fg(color))));
        }
    }
    let start = lines.len().saturating_sub(height);
    let visible: Vec<Line> = lines.into_iter().skip(start).collect();
    f.render_widget(Paragraph::new(Text::from(visible)).block(block), log_area);

    // Input box: show the tail of the text if it is longer than the box.
    let busy = app.busy();
    let title = if busy {
        " ... "
    } else {
        " Message (Enter to send, /help) "
    };
    let inner_w = input_area.width.saturating_sub(2) as usize;
    let len = app.input.chars().count();
    let skip = len.saturating_sub(inner_w.saturating_sub(1));
    let shown: String = app.input.chars().skip(skip).collect();
    let shown_len = shown.chars().count() as u16;
    f.render_widget(
        Paragraph::new(shown).block(Block::bordered().title(title)),
        input_area,
    );
    if !busy {
        f.set_cursor_position((input_area.x + 1 + shown_len, input_area.y + 1));
    }

    let help = Paragraph::new("Enter: send | F1-F4: mood | /help | Esc: quit")
        .style(Style::default().fg(Color::DarkGray));
    f.render_widget(help, help_area);
}

/// Greedy word wrap by character count (good enough for a chat log).
fn wrap(text: &str, width: usize) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut line = String::new();
    let mut len = 0usize;
    for word in text.split_whitespace() {
        let wl = word.chars().count();
        if len > 0 && len + 1 + wl > width {
            out.push(std::mem::take(&mut line));
            len = 0;
        }
        if wl > width {
            // A single very long word: split it by characters.
            for ch in word.chars() {
                if len == width {
                    out.push(std::mem::take(&mut line));
                    len = 0;
                }
                line.push(ch);
                len += 1;
            }
            continue;
        }
        if len > 0 {
            line.push(' ');
            len += 1;
        }
        line.push_str(word);
        len += wl;
    }
    if !line.is_empty() {
        out.push(line);
    }
    if out.is_empty() {
        out.push(String::new());
    }
    out
}
 