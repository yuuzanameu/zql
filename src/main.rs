mod state;
mod tiling;
mod ui;

use state::*;
use ui::*;

use crossterm::event::{self, Event, KeyCode, KeyModifiers};
use ratatui::{layout::Direction, widgets::ListState};
use ratatui_hypertile::{Hypertile, HypertileWidget};
use std::{io, time::Duration};

use sqlx::sqlite::SqlitePool;


#[tokio::main]
pub async fn main() -> Result<(), Box<dyn std::error::Error>> {
  let db_url = "sqlite:///home/vladi/Tools/databases/todo.sqlite";
  let pool = SqlitePool::connect(db_url).await?;

  let tasks = sqlx::query_as::<_, Task>("SELECT id, name, created_at FROM tasks")
    .fetch_all(&pool)
    .await?;

  let mut terminal = ratatui::init();
  let mut hypertile = Hypertile::new();
  let mut app_state = AppState {items: tasks, list_state: ListState::default().with_selected(Some(0))};

  loop {
    terminal.draw(|frame| {
      frame.render_stateful_widget(
        HypertileWidget::new(|pane, buf| render_pane(pane, buf, &mut app_state)),
        frame.area(),
        &mut hypertile,
      );
    })?;

    if !event::poll(Duration::from_millis(100))? {
      continue;
    }
    let Event::Key(key) = event::read()? else {
      continue;
    };

    let no_modifiers = key.modifiers == KeyModifiers::NONE;
    let _shift = key.modifiers == KeyModifiers::SHIFT;

    if no_modifiers {
      match key.code {
        KeyCode::Char('q') => break,
        KeyCode::Up => app_state.list_state.select_previous(),
        KeyCode::Down => app_state.list_state.select_next(),
        KeyCode::Char('n') => tiling::split(&mut hypertile, Direction::Horizontal),
        _ => {}
      }
    }
  }

  ratatui::restore();
  Ok(())
}
