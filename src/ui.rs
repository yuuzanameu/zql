use crate::state::*;
use ratatui::layout::{Constraint, Layout};

use ratatui::{
  buffer::Buffer,
  style::{Color, Style},
  symbols::border,
  widgets::{Block, Borders, Row, StatefulWidget, Table},
};
use ratatui_hypertile::PaneSnapshot;

pub fn render_pane(pane: PaneSnapshot, buf: &mut Buffer, app_state: &mut AppState) {
  let color = Color::Cyan;
  let mut items: Vec<Vec<String>> = vec![];
  let layout = Layout::vertical([Constraint::Length(1), Constraint::Fill(1)]).spacing(1);
  let [_top, main] = pane.rect.layout(&layout);

  for task in &app_state.tasks {
    items.push(task.to_rows());
  }

  let header = Row::new(["S.No", "Task", "Created at"])
    .style(Style::new().bold())
    .bottom_margin(1);

  let mut rows = vec![];

  for row in items {
    rows.push(Row::new(row))
  }

  let widths = [
    Constraint::Percentage(30),
    Constraint::Percentage(20),
    Constraint::Percentage(50),
  ];

  let table = Table::new(rows, widths)
    .header(header)
    .column_spacing(1)
    .style(Color::White)
    .row_highlight_style(Style::new().on_black().bold())
    .column_highlight_style(Color::Black)
    .cell_highlight_style(Style::new().reversed().white())
    .highlight_symbol("🤹‍♂️ ");

  let mut block = Block::default()
    .borders(Borders::ALL)
    .border_style(Style::default().fg(color));

  if pane.is_focused {
    block = block
      .border_set(border::THICK)
      .border_style(Style::default().fg(color).bold());
  }

  let table = table.block(block);

  table.render(main, buf, &mut app_state.table_state);
}
