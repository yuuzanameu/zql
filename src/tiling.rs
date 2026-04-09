use crossterm::event::{self, Event, KeyCode, KeyModifiers};
use ratatui::{
  buffer::Buffer,
  layout::Direction,
  style::{Color, Modifier, Style},
  symbols::border,
  widgets::{Block, Borders, List, ListDirection, ListState, StatefulWidget, Widget},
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

pub fn split(layout: &mut Hypertile, dir: Direction) {
  if let Ok(_id) = layout.split_focused(dir) {}
}

fn focus(layout: &mut Hypertile, direction: Direction, towards: Towards) {
  layout.apply_action(HypertileAction::FocusDirection { direction, towards });
}

fn move_pane(layout: &mut Hypertile, direction: Direction, towards: Towards) {
  layout.apply_action(HypertileAction::MoveFocused {
    direction,
    towards,
    scope: MoveScope::Window,
  });
}

pub fn render_pane(pane: PaneSnapshot, buf: &mut Buffer, list_state: &mut ListState) {
  let color = Color::Cyan;
  let items = ["Item 1", "Item 2", "Item 3", "Item 4"];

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

  StatefulWidget::render(list_with_border, pane.rect, buf, list_state);
}
