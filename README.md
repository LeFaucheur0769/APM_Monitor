# ⚡ APM Monitor

# ⚡ System-Wide APM Monitor

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)
[![Rust](https://img.shields.io/badge/rust-1.70%2B-orange.svg)](https://www.rust-lang.org)
[![Platform](https://img.shields.io/badge/platform-Linux-blue.svg)](https://www.linux.org)

A beautiful, real-time Actions Per Minute (APM) monitor that captures keyboard and mouse input system-wide on Linux. Features a modern terminal UI with live charts, gauges, and statistics tracking

## Disclaimer

AI-Generated Code Notice

    This software was generated entirely through interactions with AI language models (DeepSeek and Claude). While the code has been tested and functions as intended, users should be aware that:

    No human wrote the initial code - The entire codebase was produced by AI assistants based on user prompts and requirements.

    Use at your own risk - As with any software, especially that which requires system-level access (sudo), users should review the code and understand its functionality before running it.

    Not production-tested - This project was created for educational and personal use. It has not undergone extensive security auditing or production testing.

    System access - The application requires root/sudo access to read input device files. Be cautious when granting elevated permissions to any software.

    Hardware compatibility - Device paths and input event handling may vary across different Linux distributions and hardware configurations.

    No warranty - This software is provided "as is", without warranty of any kind, express or implied, including but not limited to the warranties of merchantability, fitness for a particular purpose, and noninfringement.

By using this software, you acknowledge that:

    You have reviewed the source code

    You understand the permissions required

    You accept all risks associated with running AI-generated code with system-level access

For maximum safety, consider running this in an isolated environment or virtual machine until you're comfortable with its behavior.

## ✨ Features

- **🎮 System-Wide Input Capture** - Monitors all keyboard and mouse events across your entire system, not just the terminal
- **📊 Real-Time APM Tracking** - Calculates APM based on a rolling 60-second window
- **📈 Live Visualization** - Interactive charts and sparklines showing APM history over time
- **🎯 APM Tiers** - Visual feedback with tier rankings from Beginner to GRANDMASTER
- **🖱️ Multi-Device Support** - Monitor multiple input devices simultaneously (keyboard + mouse)
- **⏯️ Pause/Resume** - Temporarily stop counting actions without losing session data
- **🔄 Session Reset** - Start fresh while keeping the program running
- **💾 Lightweight** - Minimal resource usage, written in safe Rust

## What it tracks

- Every **keypress** (any key counts as an action)
- **Mouse clicks** (left, right, middle button)
- Rolling **60-second window** APM (same formula used in StarCraft, Dota, etc.)
- Session stats: total actions, average APM, peak APM, elapsed time
- 3-minute APM history chart + live pulse sparkline
- Skill tier labels (Beginner → GRANDMASTER)

## Requirements

- Rust 1.75+ (`rustup` recommended)
- Linux terminal (works in any terminal emulator: Alacritty, Kitty, GNOME Terminal, etc.)

## Build & Run

```bash
# Install Rust if you don't have it:
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Clone / place this folder, then:
cd apm_monitor
cargo build --release

# Run:
./target/release/apm
# or:
cargo run --release
```

## APM Tiers

| APM     | Tier         |
| ------- | ------------ |
| 0–49    | Beginner     |
| 50–99   | Casual       |
| 100–149 | Intermediate |
| 150–199 | Competent    |
| 200–249 | Advanced     |
| 250–299 | Expert       |
| 300–399 | Master       |
| 400+    | GRANDMASTER  |

## How APM is calculated

`APM = number of actions in the last 60 seconds`

This is the standard rolling-window method used in most RTS games. It updates
every 100 ms so the display feels live.

## Use alongside a game

Run `apm` in a terminal window next to your game (or on a second monitor).
Because it captures input from the terminal, **focus the terminal window** when
you want to count actions. For in-game APM you can also bind keys in your game
to simple no-op keys and press them in the background — or use this as a
practice/warmup tool before queuing.

## Device Configuration

The monitor uses specific input device paths. You may need to adjust these based on your hardware:
rust

```
let keyboard_device = "/dev/input/event7";  // Your keyboard device
let mouse_device = "/dev/input/event3";     // Your mouse device
```

To find your input devices:

```bash
sudo evtest
```

Look for your keyboard and mouse in the list and update the paths in main.rs accordingly
