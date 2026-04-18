use crate::focus::*;
use chrono::{DateTime, Utc};
use ratatui::{layout::Rect, widgets::TableState};
use sqlx::FromRow;

#[derive(Debug, FromRow)]
pub struct Task {
  pub id: i64,
  pub name: Option<String>,
  pub created_at: DateTime<Utc>,
}

impl Task {
  pub fn to_rows(&self) -> Vec<String> {
    let result = vec![
      format!("{:?}", self.id),
      format!("{:?}", self.name.clone().unwrap_or("".to_string())),
      format!("{:?}", self.created_at),
    ];

    result
  }
}

pub struct AppState {
  pub tasks: Vec<Task>,
  pub table_state: TableState,
  pub focus: FocusRing,
}

impl AppState {
  pub fn clear_focus(&mut self) {
    self.focus.begin_frame();
  }

  pub fn get_current_focus(&self) -> Option<Screen> {
    self.focus.get_current()
  }

  pub fn set_current_focus(&mut self, value: Screen) {
    self.focus.set_current(value);
  }

  pub fn screen_at(&self, x: u16, y: u16) -> Option<Screen> {
    self.focus.screen_at(x, y)
  }

  pub fn register_screen(&mut self, screen: Screen, rect: Rect) {
    self.focus.register(screen, rect);
  }
}
