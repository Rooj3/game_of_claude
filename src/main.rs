mod app;
mod input;
mod ui;

use std::time::{Duration, Instant};

use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::{Terminal, backend::CrosstermBackend, layout::Rect};

use app::{App, Mode};
use input::{Action, handle_event};
use ui::draw;

fn main() -> std::io::Result<()> {
    enable_raw_mode()?;
    let mut stdout = std::io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;

    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let result = run(&mut terminal);

    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;

    result
}

fn run(terminal: &mut Terminal<CrosstermBackend<std::io::Stdout>>) -> std::io::Result<()> {
    let size = terminal.size()?;
    let grid_rows = size.height.saturating_sub(5).max(1) as usize;
    let grid_cols = (size.width.saturating_sub(2) / 2).max(1) as usize;

    let mut app = App::new(grid_cols, grid_rows);
    let mut last_tick = Instant::now();
    let mut grid_area = Rect::default();

    loop {
        terminal.draw(|f| {
            grid_area = draw(f, &app);
        })?;

        let timeout = if app.mode == Mode::Run {
            Duration::from_millis(app.tick_ms()).saturating_sub(last_tick.elapsed())
        } else {
            Duration::from_millis(500)
        };

        if event::poll(timeout)? {
            match handle_event(event::read()?, &mut app, grid_area) {
                Action::Quit => break,
                Action::Continue => {}
            }
        }

        if app.mode == Mode::Run && last_tick.elapsed() >= Duration::from_millis(app.tick_ms()) {
            app.step();
            last_tick = Instant::now();
        }
    }

    Ok(())
}
