use crate::state::*;

use ratatui::{
  buffer::Buffer,
  style::{Color, Modifier, Style},
  symbols::border,
  widgets::{Block, Borders, List, StatefulWidget},
};
use ratatui_hypertile::PaneSnapshot;

fn render_task(task: &Task) -> String {
  format!("{:?}", task)
}

pub fn render_pane(pane: PaneSnapshot, buf: &mut Buffer, app_state: &mut AppState) {
  let color = Color::Cyan;
  let mut items: Vec<String> = vec![];

  for task in &app_state.items {
    items.push(render_task(task));
  }

  let list = List::new(items)
    .style(Color::White)
    .highlight_style(Modifier::REVERSED)
    .highlight_symbol("> ");

  let mut block = Block::default()
    .borders(Borders::ALL)
    .border_style(Style::default().fg(color));

  if pane.is_focused {
    block = block
      .border_set(border::THICK)
      .border_style(Style::default().fg(color).bold());
  }

  let list_with_border = list.block(block);

  StatefulWidget::render(list_with_border, pane.rect, buf, &mut app_state.list_state);
}
