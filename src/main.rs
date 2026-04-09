mod tiling;

use crossterm::event::{self, Event, KeyCode, KeyModifiers};
use ratatui::{
  buffer::Buffer,
  layout::Direction,
  widgets::{Block, Borders, ListState, Widget},
};
use ratatui_hypertile::{
  Hypertile, HypertileAction, HypertileWidget, MoveScope, PaneId, PaneSnapshot, Towards,
};
use std::{io, time::Duration};

pub fn main() -> io::Result<()> {
  let mut terminal = ratatui::init();
  let mut layout = Hypertile::new();
  let mut list_state = ListState::default().with_selected(Some(0));

  loop {
    terminal.draw(|frame| {
      frame.render_stateful_widget(
        HypertileWidget::new(|pane, buf| tiling::render_pane(pane, buf, &mut list_state)),
        frame.area(),
        &mut layout,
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
        KeyCode::Up => list_state.select_previous(),
        KeyCode::Down => list_state.select_next(),
        _ => todo!(),
      }
    }
  }

  ratatui::restore();
  Ok(())
}
