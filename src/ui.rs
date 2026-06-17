use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Paragraph},
};

use crate::app::{App, Mode, SPEEDS};

pub fn draw(f: &mut Frame, app: &App) -> Rect {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(1), Constraint::Length(3)])
        .split(f.area());

    render_grid(f, app, chunks[0]);
    render_help(f, app, chunks[1]);

    chunks[0]
}

fn render_grid(f: &mut Frame, app: &App, area: Rect) {
    let lines: Vec<Line> = app
        .cells
        .iter()
        .map(|row| {
            let spans: Vec<Span> = row
                .iter()
                .map(|&alive| {
                    if alive {
                        Span::styled("██", Style::default().fg(Color::Cyan))
                    } else {
                        Span::styled("  ", Style::default().bg(Color::Black))
                    }
                })
                .collect();
            Line::from(spans)
        })
        .collect();

    let (border_color, mode_label) = match app.mode {
        Mode::Edit => (Color::Yellow, "EDIT"),
        Mode::Run => (Color::Green, "RUNNING"),
    };

    let speed_label = speed_label(app.speed_idx);
    let title = format!(
        " Game of Life — {mode_label}  [gen {}]  [speed: {speed_label}] ",
        app.generation
    );

    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(border_color))
        .title(title);

    f.render_widget(Paragraph::new(lines).block(block), area);
}

fn render_help(f: &mut Frame, app: &App, area: Rect) {
    let key = |label: &'static str, color: Color| {
        Span::styled(
            format!(" {label} "),
            Style::default().fg(color).add_modifier(Modifier::BOLD),
        )
    };
    let sep = || Span::raw("  ");

    let (color, spans) = match app.mode {
        Mode::Edit => (
            Color::Yellow,
            vec![
                key("Click", Color::Yellow),
                Span::raw("toggle cells"),
                sep(),
                key("Space", Color::Yellow),
                Span::raw("start"),
                sep(),
                key("← →", Color::Yellow),
                Span::raw("speed"),
                sep(),
                key("C", Color::Yellow),
                Span::raw("clear"),
                sep(),
                key("Q", Color::Yellow),
                Span::raw("quit"),
            ],
        ),
        Mode::Run => (
            Color::Green,
            vec![
                key("Space", Color::Green),
                Span::raw("pause"),
                sep(),
                key("← →", Color::Green),
                Span::raw("speed"),
                sep(),
                key("C", Color::Green),
                Span::raw("clear & edit"),
                sep(),
                key("Q", Color::Green),
                Span::raw("quit"),
            ],
        ),
    };

    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(color));

    f.render_widget(
        Paragraph::new(Line::from(spans))
            .alignment(Alignment::Center)
            .block(block),
        area,
    );
}

fn speed_label(idx: usize) -> String {
    let ms = SPEEDS[idx];
    let max_idx = SPEEDS.len() - 1;
    let bars: String = (0..=max_idx)
        .map(|i| if i <= idx { '█' } else { '░' })
        .collect();
    format!("{bars} {}ms/gen", ms)
}

/// Maps a terminal click position (relative to the grid block's top-left) to a grid cell.
/// Each cell is 2 chars wide and 1 char tall; border is 1 char on each side.
pub fn click_to_cell(
    col: u16,
    row: u16,
    area: Rect,
    grid_w: usize,
    grid_h: usize,
) -> Option<(usize, usize)> {
    let inner_w = area.width.saturating_sub(2);
    let inner_h = area.height.saturating_sub(2);

    let local_col = col.saturating_sub(area.x);
    let local_row = row.saturating_sub(area.y);

    if local_col == 0 || local_row == 0 || local_col > inner_w || local_row > inner_h {
        return None;
    }

    let gc = ((local_col - 1) / 2) as usize;
    let gr = (local_row - 1) as usize;

    if gc < grid_w && gr < grid_h { Some((gc, gr)) } else { None }
}
