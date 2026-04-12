use chrono::{DateTime, Utc};
use ratatui::widgets::TableState;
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
}
