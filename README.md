# Pixelsoul

**An interactive terminal companion built with Rust.**

![Rust](https://img.shields.io/badge/Rust-2024-orange?logo=rust)
![Version](https://img.shields.io/badge/Version-0.2.0-blue)
![Status](https://img.shields.io/badge/Status-In%20Development-yellow)

---

## Overview

Pixelsoul is an experimental terminal companion featuring an animated ASCII character, interactive chat interface, dynamic mood states and real-time user interaction.

The project explores the idea of bringing a small interactive character directly into the terminal.

The long-term goal is to evolve Pixelsoul into an AI-powered companion.

## Features

- Animated ASCII character
- Multiple mood states
- Ratatui terminal interface
- Interactive chat system
- Dynamic terminal rendering
- Animated message responses
- Application state machine
- Responsive terminal layout
- Keyboard shortcuts
- Command system

## Interface

Pixelsoul features a split terminal interface:

- **Face Panel** — displays the animated character and its current mood.
- **Chat Panel** — displays messages, system notifications and user input.

The layout automatically adapts to terminal width.

## Commands

| Command | Description |
|---|---|
| `/calm` | Switch to calm mood |
| `/talk` | Switch to talking mood |
| `/alarm` | Switch to alarm mood |
| `/think` | Switch to thinking mood |
| `/clear` | Clear chat history |
| `/help` | Display available commands |
| `/quit` | Exit Pixelsoul |

## Keyboard Shortcuts

| Key | Action |
|---|---|
| `Enter` | Send message |
| `F1` | Calm mood |
| `F2` | Talking mood |
| `F3` | Alarm mood |
| `F4` | Thinking mood |
| `Esc` | Exit Pixelsoul |
| `Ctrl+C` | Exit Pixelsoul |

## Getting Started

### Requirements

- Rust (Edition 2024)
- Cargo

### Installation

```bash
git clone https://github.com/po7774/Pixelsoul.git
cd Pixelsoul
```

### Run

```bash
cargo run
```

## Roadmap

### v0.1.0 — Foundation

- [x] Animated terminal character
- [x] Mood system
- [x] Command interface

### v0.2.0 — Interactive Terminal

- [x] Ratatui integration
- [x] Interactive chat interface
- [x] Application state machine
- [x] Animated responses
- [x] Keyboard controls
- [x] Responsive terminal layout
- [x] Command system

### v0.3.0 — AI Integration

- [ ] LLM API integration
- [ ] API key configuration
- [ ] Ollama integration
- [ ] Natural language interaction
- [ ] Basic conversation context

## Development

Pixelsoul is an independent project currently in early development.

The current version uses placeholder responses. Real AI integration is planned for v0.3.0.

More features and improvements are planned.

---

*Building an interface between humans and machines.*
