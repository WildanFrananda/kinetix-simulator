use std::io;
use std::time::Duration;

use crossterm::event::{self, Event, KeyCode};
use crossterm::execute;
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
};
use ratatui::backend::CrosstermBackend;
use ratatui::layout::{Constraint, Direction, Layout};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, List, ListItem, Paragraph};
use ratatui::Terminal;
use tokio::sync::watch;

use crate::error::SimResult;
use crate::live::metrics::LiveMetrics;

pub fn run_live_tui(metrics: LiveMetrics, mut shutdown_rx: watch::Receiver<bool>) -> SimResult<()> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    loop {
        let snap = metrics.snapshot();
        terminal.draw(|frame| {
            let chunks = Layout::default()
                .direction(Direction::Vertical)
                .constraints([
                    Constraint::Length(3),
                    Constraint::Length(7),
                    Constraint::Min(6),
                ])
                .split(frame.area());

            let header = Paragraph::new(Line::from(vec![
                Span::styled(
                    " KINETIX SIMULATOR — LIVE LAB MONITOR (D5) ",
                    Style::default()
                        .fg(Color::Cyan)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::raw(format!(
                    " | Regime: {} | Elapsed: {:.1}s | Press 'q' to exit ",
                    snap.calendar_regime, snap.elapsed_seconds
                )),
            ]))
            .block(Block::default().borders(Borders::ALL).title("Status"));
            frame.render_widget(header, chunks[0]);

            let stats_lines = vec![
                Line::from(format!(
                    "HTTP Requests: {}   Errors: {}   WS Frames: {}   RPS: {:.2}",
                    snap.total_requests,
                    snap.total_errors,
                    snap.total_ws_frames,
                    snap.requests_per_second
                )),
                Line::from(format!(
                    "Latency (ms): p50={:.1}   p95={:.1}   p99={:.1}",
                    snap.p50_ms, snap.p95_ms, snap.p99_ms
                )),
                Line::from(format!(
                    "Active Virtual Actors: buyers={}   sellers={}   couriers={}",
                    snap.active_buyers, snap.active_sellers, snap.active_couriers
                )),
                Line::from(format!(
                    "HTTP Status Distribution: {:?}",
                    snap.status_counts
                )),
            ];
            let stats_widget = Paragraph::new(stats_lines)
                .block(Block::default().borders(Borders::ALL).title("Telemetry"));
            frame.render_widget(stats_widget, chunks[1]);

            let log_items: Vec<ListItem> = snap
                .recent_logs
                .iter()
                .rev()
                .take(15)
                .map(|line| return ListItem::new(line.as_str()))
                .collect();
            let logs_widget = List::new(log_items).block(
                Block::default()
                    .borders(Borders::ALL)
                    .title("Recent Events"),
            );
            frame.render_widget(logs_widget, chunks[2]);
        })?;

        if *shutdown_rx.borrow() {
            break;
        }
        if event::poll(Duration::from_millis(200))? {
            if let Event::Key(key) = event::read()? {
                if matches!(key.code, KeyCode::Char('q') | KeyCode::Esc) {
                    break;
                }
            }
        }
        if shutdown_rx.has_changed().unwrap_or(false) && *shutdown_rx.borrow_and_update() {
            break;
        }
    }

    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;
    return Ok(());
}
