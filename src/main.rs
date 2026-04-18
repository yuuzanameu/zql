mod state;
mod focus;

use state::*;
use focus::*;

use color_eyre::Result;
use crossterm::event::{self, Event, KeyCode, MouseButton, MouseEvent, MouseEventKind};
use ratatui::layout::{Constraint, Layout, Rect, Alignment};
use ratatui::style::{Color, Style, Stylize};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Row, Table, TableState, BorderType, Block, Borders};
use ratatui::Frame;
use sqlx::sqlite::SqlitePool;

#[tokio::main]
pub async fn main() -> Result<(), Box<dyn std::error::Error>> {
  color_eyre::install()?;
  // crossterm::execute!(std::io::stderr(), crossterm::event::EnableMouseCapture)?;

  let db_url = "sqlite:///home/vladi/Tools/databases/todo.sqlite";
  let pool = SqlitePool::connect(db_url).await?;

  let tasks = sqlx::query_as::<_, Task>("SELECT id, name, created_at FROM tasks")
    .fetch_all(&pool)
    .await?;

  let mut app_state = AppState 
    {tasks, table_state: TableState::default(), focus: FocusRing::new()};

  app_state.table_state.select_first();
  app_state.table_state.select_first_column();

  ratatui::run(|terminal| loop {
    app_state.clear_focus();
    terminal.draw(|frame| render(frame, &mut app_state))?;
    let event = event::read()?;

    match event {
      Event::Key(key) => {
        if key.code == KeyCode::Char('q') {
          return Ok(())
        }
        if app_state.get_current_focus() == Some(Screen::Table) {
          match key.code {
            KeyCode::Char('j') | KeyCode::Down => app_state.table_state.select_next(),
            KeyCode::Char('k') | KeyCode::Up => app_state.table_state.select_previous(),
            KeyCode::Char('l') | KeyCode::Right => app_state.table_state.select_next_column(),
            KeyCode::Char('h') | KeyCode::Left => app_state.table_state.select_previous_column(),
            KeyCode::Char('g') => app_state.table_state.select_first(),
            KeyCode::Char('G') => app_state.table_state.select_last(),
            _ => {}
          }
        }
      }

      Event::Mouse(mouse_event) => {
        if let MouseEventKind::Down(MouseButton::Left) = mouse_event.kind
          && let Some(screen) = app_state.screen_at(mouse_event.column, mouse_event.row) {
            app_state.set_current_focus(screen);
          }
      }

      _ => {}
    }
  })
}

/// Render the UI with a table.
fn render(frame: &mut Frame, app: &mut AppState) {
  let layout = Layout::vertical([Constraint::Length(5), Constraint::Fill(1)]).spacing(1);
  let [top, main] = frame.area().layout(&layout);

  app.register_screen(Screen::Title, top);
  app.register_screen(Screen::Table, main);

  let title = Line::from_iter([
    Span::from("Table Widget").bold(),
    Span::from(format!("(Press 'q' to quit and arrow keys to navigate), focused: {:?}", app.get_current_focus())),
  ]);

  let top_block = Block::bordered()
    .title(title.centered())
    .title_alignment(Alignment::Center) 
    .border_type(BorderType::Rounded)
    .border_style(Style::default().fg(Color::Cyan))
    .borders(Borders::ALL);

  frame.render_widget(top_block, top);

  render_table(frame, main, app);
}

pub fn render_table(frame: &mut Frame, area: Rect, app_state: &mut AppState) {
  let mut items: Vec<Vec<String>> = vec![];
  for task in &app_state.tasks {
    items.push(task.to_rows());
  }

  let mut rows = vec![];
  for row in items {
    rows.push(Row::new(row))
  }

  let header = Row::new(["Ingredient", "Quantity", "Macros"])
    .style(Style::new().bold())
    .bottom_margin(1);

  let footer = Row::new([
    "Ratatouille Recipe",
    "",
    "135 kcal, 31g carbs, 6.4g protein",
  ]);

  let widths = [
    Constraint::Percentage(30),
    Constraint::Percentage(20),
    Constraint::Percentage(50),
  ];

  let table = Table::new(rows, widths)
    .header(header)
    .footer(footer.italic())
    .column_spacing(1)
    .style(Color::White)
    .row_highlight_style(Style::new().on_black().bold())
    .column_highlight_style(Color::Gray)
    .cell_highlight_style(Style::new().reversed().yellow())
    .highlight_symbol("🍴 ");

  frame.render_stateful_widget(table, area, &mut app_state.table_state);
}
