use crate::state::*;

use ratatui::{
  buffer::Buffer,
  layout::Direction,
  style::{Color, Modifier, Style},
  symbols::border,
  widgets::{Block, Borders, List, ListState, StatefulWidget},
};
use ratatui_hypertile::{
  Hypertile, HypertileAction, HypertileWidget, MoveScope, PaneId, PaneSnapshot, Towards,
};

const COLORS: [Color; 6] = [
  Color::Cyan,
  Color::Green,
  Color::Yellow,
  Color::Blue,
  Color::Magenta,
  Color::Red,
];

pub fn split(hypertile: &mut Hypertile, dir: Direction) {
  if let Ok(_pane_id) = hypertile.split_focused(dir) {
    // focus(hypertile, dir, Towards::Start);
  }
}

fn focus(hypertile: &mut Hypertile, direction: Direction, towards: Towards) {
  hypertile.apply_action(HypertileAction::FocusDirection { direction, towards });
}

fn move_pane(hypertile: &mut Hypertile, direction: Direction, towards: Towards) {
  hypertile.apply_action(HypertileAction::MoveFocused {
    direction,
    towards,
    scope: MoveScope::Window,
  });
}

fn render_task(task: &Task) -> String {
  format!("{:?}", *task)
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
