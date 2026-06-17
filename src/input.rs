use crossterm::event::{Event, KeyCode, MouseButton, MouseEventKind};
use ratatui::layout::Rect;

use crate::app::{App, Mode};
use crate::ui::click_to_cell;

pub enum Action {
    Quit,
    Continue,
}

pub fn handle_event(event: Event, app: &mut App, grid_area: Rect) -> Action {
    match event {
        Event::Key(key) => handle_key(key.code, app),
        Event::Mouse(mouse) => {
            handle_mouse(mouse.kind, mouse.column, mouse.row, app, grid_area);
            Action::Continue
        }
        _ => Action::Continue,
    }
}

fn handle_key(code: KeyCode, app: &mut App) -> Action {
    match code {
        KeyCode::Char('q') | KeyCode::Char('Q') => Action::Quit,
        KeyCode::Char(' ') => {
            app.mode = if app.mode == Mode::Edit { Mode::Run } else { Mode::Edit };
            Action::Continue
        }
        KeyCode::Char('c') | KeyCode::Char('C') => {
            app.clear();
            app.mode = Mode::Edit;
            Action::Continue
        }
        KeyCode::Right => {
            app.speed_up();
            Action::Continue
        }
        KeyCode::Left => {
            app.slow_down();
            Action::Continue
        }
        _ => Action::Continue,
    }
}

fn handle_mouse(kind: MouseEventKind, col: u16, row: u16, app: &mut App, grid_area: Rect) {
    if app.mode != Mode::Edit {
        return;
    }
    match kind {
        MouseEventKind::Down(MouseButton::Left) | MouseEventKind::Drag(MouseButton::Left) => {
            if let Some((gc, gr)) = click_to_cell(col, row, grid_area, app.width, app.height) {
                app.toggle(gc, gr);
            }
        }
        _ => {}
    }
}
