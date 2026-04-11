use chrono::{DateTime, Utc};
use ratatui::widgets::ListState;
use sqlx::{FromRow, Row};

#[derive(Debug, FromRow)]
pub struct Task {
  pub id: i64,
  pub name: Option<String>,
  pub created_at: DateTime<Utc>,
}

pub struct AppState {
  pub items: Vec<Task>,
  pub list_state: ListState,
}
