use crate::state::*;

use ratatui::{
  buffer::Buffer,
  layout::Direction,
  style::{Color, Modifier, Style},
  symbols::border,
  widgets::{Block, Borders, List, StatefulWidget},
};
use ratatui_hypertile::{Hypertile, HypertileAction, MoveScope, PaneId, PaneSnapshot, Towards};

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
