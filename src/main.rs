// src/main.rs
use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use evdev::{Device, EventType};
use ratatui::{
    backend::CrosstermBackend,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style, Stylize},
    symbols,
    text::{Line, Span},
    widgets::{Axis, Block, Borders, Chart, Dataset, Gauge, GraphType, Paragraph, Sparkline},
    Frame, Terminal,
};
use std::{
    collections::VecDeque,
    io,
    sync::mpsc::{channel, Receiver, Sender},
    thread,
    time::{Duration, Instant},
};

// ── Constants ──────────────────────────────────────────────────────────────────

const WINDOW_SECS: u64 = 60;
const GRAPH_HISTORY: usize = 180;
const TICK_MS: u64 = 100;

// ── APM Tracker (from program 1) ──────────────────────────────────────────────

struct ApmTracker {
    action_times: VecDeque<Instant>,
    total_actions: u64,
    last_key: String,
    peak_apm: u64,
    apm_history: VecDeque<u64>,
}

impl ApmTracker {
    fn new() -> Self {
        Self {
            action_times: VecDeque::new(),
            total_actions: 0,
            last_key: String::new(),
            peak_apm: 0,
            apm_history: VecDeque::with_capacity(GRAPH_HISTORY),
        }
    }

    fn record_action(&mut self, key_name: String) {
        let now = Instant::now();
        self.action_times.push_back(now);
        self.total_actions += 1;
        self.last_key = key_name;

        // Remove actions older than WINDOW_SECS seconds
        let cutoff = now - Duration::from_secs(WINDOW_SECS);
        while self
            .action_times
            .front()
            .map(|t| *t < cutoff)
            .unwrap_or(false)
        {
            self.action_times.pop_front();
        }
    }

    fn current_apm(&self) -> u64 {
        self.action_times.len() as u64
    }

    fn update_peak(&mut self) {
        let current = self.current_apm();
        if current > self.peak_apm {
            self.peak_apm = current;
        }
    }

    fn update_history(&mut self) {
        let current = self.current_apm();
        self.apm_history.push_back(current);
        if self.apm_history.len() > GRAPH_HISTORY {
            self.apm_history.pop_front();
        }
    }

    fn avg_apm(&self) -> f64 {
        let secs = if self.action_times.is_empty() {
            return 0.0;
        };
        let now = Instant::now();
        let oldest = self.action_times.front().unwrap();
        let duration = now.duration_since(*oldest).as_secs_f64().max(1.0);
        (self.total_actions as f64 / duration) * 60.0
    }

    fn reset(&mut self) {
        *self = Self::new();
    }
}

// ── Key Mapping (from program 1) ──────────────────────────────────────────────

fn get_key_name(code: u16) -> String {
    match code {
        1 => "ESC".to_string(),
        2 => "1".to_string(),
        3 => "2".to_string(),
        4 => "3".to_string(),
        5 => "4".to_string(),
        6 => "5".to_string(),
        7 => "6".to_string(),
        8 => "7".to_string(),
        9 => "8".to_string(),
        10 => "9".to_string(),
        11 => "0".to_string(),
        12 => "-".to_string(),
        13 => "=".to_string(),
        14 => "BACKSPACE".to_string(),
        15 => "TAB".to_string(),
        16 => "Q".to_string(),
        17 => "W".to_string(),
        18 => "E".to_string(),
        19 => "R".to_string(),
        20 => "T".to_string(),
        21 => "Y".to_string(),
        22 => "U".to_string(),
        23 => "I".to_string(),
        24 => "O".to_string(),
        25 => "P".to_string(),
        26 => "[".to_string(),
        27 => "]".to_string(),
        28 => "ENTER".to_string(),
        29 => "CTRL".to_string(),
        30 => "A".to_string(),
        31 => "S".to_string(),
        32 => "D".to_string(),
        33 => "F".to_string(),
        34 => "G".to_string(),
        35 => "H".to_string(),
        36 => "J".to_string(),
        37 => "K".to_string(),
        38 => "L".to_string(),
        39 => ";".to_string(),
        40 => "'".to_string(),
        41 => "`".to_string(),
        42 => "SHIFT".to_string(),
        43 => "\\".to_string(),
        44 => "Z".to_string(),
        45 => "X".to_string(),
        46 => "C".to_string(),
        47 => "V".to_string(),
        48 => "B".to_string(),
        49 => "N".to_string(),
        50 => "M".to_string(),
        51 => ",".to_string(),
        52 => ".".to_string(),
        53 => "/".to_string(),
        54 => "RIGHTSHIFT".to_string(),
        55 => "*".to_string(),
        56 => "ALT".to_string(),
        57 => "SPACE".to_string(),
        58 => "CAPSLOCK".to_string(),
        59 => "F1".to_string(),
        60 => "F2".to_string(),
        61 => "F3".to_string(),
        62 => "F4".to_string(),
        63 => "F5".to_string(),
        64 => "F6".to_string(),
        65 => "F7".to_string(),
        66 => "F8".to_string(),
        67 => "F9".to_string(),
        68 => "F10".to_string(),
        69 => "NUMLOCK".to_string(),
        70 => "SCROLLLOCK".to_string(),
        71 => "KP7".to_string(),
        72 => "KP8".to_string(),
        73 => "KP9".to_string(),
        74 => "KPMINUS".to_string(),
        75 => "KP4".to_string(),
        76 => "KP5".to_string(),
        77 => "KP6".to_string(),
        78 => "KPPLUS".to_string(),
        79 => "KP1".to_string(),
        80 => "KP2".to_string(),
        81 => "KP3".to_string(),
        82 => "KP0".to_string(),
        83 => "KPDOT".to_string(),
        87 => "F11".to_string(),
        88 => "F12".to_string(),
        96 => "KPENTER".to_string(),
        97 => "RIGHTCTRL".to_string(),
        98 => "KPSLASH".to_string(),
        99 => "SYSRQ".to_string(),
        100 => "RIGHTALT".to_string(),
        102 => "HOME".to_string(),
        103 => "UP".to_string(),
        104 => "PAGEUP".to_string(),
        105 => "LEFT".to_string(),
        106 => "RIGHT".to_string(),
        107 => "END".to_string(),
        108 => "DOWN".to_string(),
        109 => "PAGEDOWN".to_string(),
        110 => "INSERT".to_string(),
        111 => "DELETE".to_string(),
        113 => "MUTE".to_string(),
        114 => "VOLUMEDOWN".to_string(),
        115 => "VOLUMEUP".to_string(),
        125 => "LEFTMETA".to_string(),
        126 => "RIGHTMETA".to_string(),
        _ => format!("KEY_{}", code),
    }
}

// ── Device Monitoring (from program 1) ────────────────────────────────────────

fn monitor_device(device_path: &str, tx: Sender<String>) -> Result<(), Box<dyn std::error::Error>> {
    let mut device = Device::open(device_path)?;
    eprintln!("✓ Monitoring: {:?}", device.name());

    thread::spawn(move || {
        while let Ok(events) = device.fetch_events() {
            for event in events {
                if event.event_type() == EventType::KEY && event.value() == 1 {
                    let key_name = get_key_name(event.code());
                    let _ = tx.send(key_name);
                }
            }
        }
    });

    Ok(())
}

// ── App State (merged) ────────────────────────────────────────────────────────

struct App {
    tracker: ApmTracker,
    session_start: Instant,
    last_sample: Instant,
    paused: bool,
    last_action_label: String,
    last_action_time: Instant,
    event_receiver: Receiver<String>,
}

impl App {
    fn new(event_receiver: Receiver<String>) -> Self {
        let now = Instant::now();
        Self {
            tracker: ApmTracker::new(),
            session_start: now,
            last_sample: now,
            paused: false,
            last_action_label: String::new(),
            last_action_time: now,
            event_receiver,
        }
    }

    fn update(&mut self) {
        // Process incoming system-wide events
        while let Ok(key) = self.event_receiver.try_recv() {
            if !self.paused {
                self.tracker.record_action(key.clone());
                self.tracker.update_peak();
                self.last_action_label = key;
                self.last_action_time = Instant::now();
            }
        }

        // Update history every second
        let now = Instant::now();
        if now.duration_since(self.last_sample) >= Duration::from_secs(1) {
            self.tracker.update_history();
            self.last_sample = now;
        }
    }

    fn current_apm(&self) -> u64 {
        self.tracker.current_apm()
    }

    fn total_actions(&self) -> u64 {
        self.tracker.total_actions
    }

    fn peak_apm(&self) -> u64 {
        self.tracker.peak_apm
    }

    fn avg_apm(&self) -> f64 {
        self.tracker.avg_apm()
    }

    fn elapsed_secs(&self) -> u64 {
        self.session_start.elapsed().as_secs()
    }

    fn apm_history(&self) -> &VecDeque<u64> {
        &self.tracker.apm_history
    }

    fn apm_tier(&self, apm: u64) -> (&'static str, Color) {
        match apm {
            0..=49 => ("Beginner", Color::DarkGray),
            50..=99 => ("Casual", Color::Blue),
            100..=149 => ("Intermediate", Color::Cyan),
            150..=199 => ("Competent", Color::Green),
            200..=249 => ("Advanced", Color::Yellow),
            250..=299 => ("Expert", Color::Magenta),
            300..=399 => ("Master", Color::Red),
            _ => ("GRANDMASTER", Color::LightRed),
        }
    }

    fn reset(&mut self) {
        let new_receiver = std::mem::replace(&mut self.event_receiver, {
            let (_, rx) = channel();
            rx
        });
        *self = Self::new(new_receiver);
    }

    fn toggle_pause(&mut self) {
        self.paused = !self.paused;
    }
}

// ── Main ───────────────────────────────────────────────────────────────────────

fn main() -> io::Result<()> {
    // Set up system-wide input monitoring (from program 1)
    let keyboard_device = "/dev/input/event7"; // Adjust to your Razer Huntsman
    let mouse_device = "/dev/input/event3"; // Adjust to your DeathAdder

    let (tx, rx) = channel();

    // Monitor keyboard
    if let Err(e) = monitor_device(keyboard_device, tx.clone()) {
        eprintln!("⚠️  Could not open {}: {}", keyboard_device, e);
        eprintln!(
            "   Try running with: sudo {}",
            std::env::args().next().unwrap()
        );
        std::process::exit(1);
    }

    // Monitor mouse
    if let Err(e) = monitor_device(mouse_device, tx.clone()) {
        eprintln!("⚠️  Could not open mouse: {}", e);
    }

    // Set up TUI
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, event::EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let res = run_app(&mut terminal, rx);

    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        event::DisableMouseCapture
    )?;
    terminal.show_cursor()?;

    if let Err(e) = res {
        eprintln!("Error: {e}");
    }
    Ok(())
}

fn run_app<B: ratatui::backend::Backend>(
    terminal: &mut Terminal<B>,
    event_receiver: Receiver<String>,
) -> io::Result<()> {
    let mut app = App::new(event_receiver);
    let tick = Duration::from_millis(TICK_MS);

    loop {
        app.update();
        terminal.draw(|f| draw_ui(f, &mut app))?;

        if event::poll(tick)? {
            match event::read()? {
                Event::Key(k) if k.kind == KeyEventKind::Press && k.code == KeyCode::Char('q') => {
                    break;
                }
                Event::Key(k) if k.kind == KeyEventKind::Press && k.code == KeyCode::Char(' ') => {
                    app.toggle_pause();
                }
                Event::Key(k) if k.kind == KeyEventKind::Press && k.code == KeyCode::Char('r') => {
                    app.reset();
                }
                // We no longer record terminal key presses as actions - only system-wide events
                _ => {}
            }
        }
    }
    Ok(())
}

// ── Drawing (from program 2, unchanged) ────────────────────────────────────────

fn draw_ui(f: &mut Frame, app: &mut App) {
    let area = f.size();

    // Outer border
    let outer = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::DarkGray))
        .title(Span::styled(
            " ⚡ SYSTEM-WIDE APM MONITOR ",
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        ))
        .title_alignment(Alignment::Center);
    f.render_widget(outer, area);

    let inner = inner_rect(area, 1);
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(7),
            Constraint::Min(8),
            Constraint::Length(3),
            Constraint::Length(3),
        ])
        .split(inner);

    draw_stats(f, app, rows[0]);
    draw_chart(f, app, rows[1]);
    draw_sparkline(f, app, rows[2]);
    draw_status(f, app, rows[3]);
}

fn draw_stats(f: &mut Frame, app: &mut App, area: Rect) {
    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(33),
            Constraint::Percentage(34),
            Constraint::Percentage(33),
        ])
        .split(area);

    let apm = app.current_apm();
    let (tier, tier_color) = app.apm_tier(apm);
    let apm_block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Yellow))
        .title(Span::styled(
            " Current APM ",
            Style::default().fg(Color::Yellow),
        ));

    let apm_text = vec![
        Line::from(Span::styled(
            format!("{apm:>5}"),
            Style::default()
                .fg(Color::White)
                .add_modifier(Modifier::BOLD | Modifier::SLOW_BLINK),
        )),
        Line::from(Span::styled(
            format!("  {tier}"),
            Style::default()
                .fg(tier_color)
                .add_modifier(Modifier::ITALIC),
        )),
        Line::from(""),
        Line::from(apm_bar(
            apm,
            400,
            cols[0].width.saturating_sub(4) as usize,
            tier_color,
        )),
    ];
    let apm_para = Paragraph::new(apm_text)
        .block(apm_block)
        .alignment(Alignment::Center);
    f.render_widget(apm_para, cols[0]);

    let elapsed = app.elapsed_secs();
    let h = elapsed / 3600;
    let m = (elapsed % 3600) / 60;
    let s = elapsed % 60;
    let stats_block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Cyan))
        .title(Span::styled(" Session ", Style::default().fg(Color::Cyan)));

    let stats_text = vec![
        Line::from(vec![
            Span::styled("  Actions : ", Style::default().fg(Color::DarkGray)),
            Span::styled(
                format!("{}", app.total_actions()),
                Style::default()
                    .fg(Color::White)
                    .add_modifier(Modifier::BOLD),
            ),
        ]),
        Line::from(vec![
            Span::styled("  Avg APM : ", Style::default().fg(Color::DarkGray)),
            Span::styled(
                format!("{:.1}", app.avg_apm()),
                Style::default().fg(Color::Cyan),
            ),
        ]),
        Line::from(vec![
            Span::styled("  Peak    : ", Style::default().fg(Color::DarkGray)),
            Span::styled(
                format!("{}", app.peak_apm()),
                Style::default()
                    .fg(Color::Magenta)
                    .add_modifier(Modifier::BOLD),
            ),
        ]),
        Line::from(vec![
            Span::styled("  Time    : ", Style::default().fg(Color::DarkGray)),
            Span::styled(
                format!("{h:02}:{m:02}:{s:02}"),
                Style::default().fg(Color::White),
            ),
        ]),
    ];
    let stats_para = Paragraph::new(stats_text).block(stats_block);
    f.render_widget(stats_para, cols[1]);

    let pct = (apm.min(400) * 100 / 400) as u16;
    let gauge_color = app.apm_tier(apm).1;
    let gauge = Gauge::default()
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Magenta))
                .title(Span::styled(
                    " APM Scale (0–400) ",
                    Style::default().fg(Color::Magenta),
                )),
        )
        .gauge_style(Style::default().fg(gauge_color).bg(Color::Black))
        .percent(pct)
        .label(Span::styled(
            format!("{pct}%"),
            Style::default()
                .fg(Color::White)
                .add_modifier(Modifier::BOLD),
        ));
    f.render_widget(gauge, cols[2]);
}

fn draw_chart(f: &mut Frame, app: &App, area: Rect) {
    let history: Vec<(f64, f64)> = app
        .apm_history()
        .iter()
        .enumerate()
        .map(|(i, &v)| (i as f64, v as f64))
        .collect();

    let max_y = app.peak_apm().max(50) as f64 * 1.1;
    let x_len = history.len() as f64;

    let datasets = vec![Dataset::default()
        .name("APM")
        .marker(symbols::Marker::Braille)
        .graph_type(GraphType::Line)
        .style(Style::default().fg(Color::Yellow))
        .data(&history)];

    let chart = Chart::new(datasets)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::DarkGray))
                .title(Span::styled(
                    " APM History (3 min) ",
                    Style::default().fg(Color::White),
                )),
        )
        .x_axis(
            Axis::default()
                .style(Style::default().fg(Color::DarkGray))
                .bounds([0.0, x_len.max(1.0)])
                .labels(vec!["3m ago".into(), "now".into()]),
        )
        .y_axis(
            Axis::default()
                .style(Style::default().fg(Color::DarkGray))
                .bounds([0.0, max_y])
                .labels(vec![
                    "0".into(),
                    format!("{}", max_y as u64 / 2).into(),
                    format!("{}", max_y as u64).into(),
                ]),
        );

    f.render_widget(chart, area);
}

fn draw_sparkline(f: &mut Frame, app: &App, area: Rect) {
    let data: Vec<u64> = app.apm_history().iter().copied().collect();
    let sparkline = Sparkline::default()
        .block(
            Block::default()
                .borders(Borders::LEFT | Borders::RIGHT | Borders::BOTTOM)
                .border_style(Style::default().fg(Color::DarkGray))
                .title(Span::styled(
                    " Live Pulse ",
                    Style::default().fg(Color::Green),
                )),
        )
        .data(&data)
        .style(Style::default().fg(Color::Green));
    f.render_widget(sparkline, area);
}

fn draw_status(f: &mut Frame, app: &App, area: Rect) {
    let paused_indicator = if app.paused {
        Span::styled(
            " ⏸ PAUSED ",
            Style::default()
                .fg(Color::Black)
                .bg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        )
    } else {
        Span::styled(
            " ▶ REC ",
            Style::default()
                .fg(Color::Black)
                .bg(Color::Green)
                .add_modifier(Modifier::BOLD),
        )
    };

    let last_action = if app.last_action_time.elapsed() < Duration::from_secs(1)
        && !app.last_action_label.is_empty()
    {
        Span::styled(
            format!(" last: {} ", app.last_action_label),
            Style::default().fg(Color::Cyan),
        )
    } else {
        Span::raw("              ")
    };

    let help = Span::styled(
        "  [space] pause   [r] reset   [q] quit",
        Style::default().fg(Color::DarkGray),
    );

    let status_line = Paragraph::new(Line::from(vec![paused_indicator, last_action, help])).block(
        Block::default()
            .borders(Borders::LEFT | Borders::RIGHT | Borders::BOTTOM)
            .border_style(Style::default().fg(Color::DarkGray)),
    );
    f.render_widget(status_line, area);
}

// ── Helpers ────────────────────────────────────────────────────────────────────

fn apm_bar(current: u64, max: u64, width: usize, color: Color) -> Span<'static> {
    let filled = ((current.min(max) as usize * width) / (max as usize).max(1)).min(width);
    let bar = format!(
        "[{}{}]",
        "█".repeat(filled),
        "░".repeat(width.saturating_sub(filled))
    );
    Span::styled(bar, Style::default().fg(color))
}

fn inner_rect(r: Rect, margin: u16) -> Rect {
    Rect {
        x: r.x + margin,
        y: r.y + margin,
        width: r.width.saturating_sub(margin * 2),
        height: r.height.saturating_sub(margin * 2),
    }
}
