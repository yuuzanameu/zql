use ratatui::layout::{Position, Rect};
use strum_macros::EnumIter;

#[derive(EnumIter, Debug, Clone, Copy, PartialEq)]
pub enum Screen {
  Title,
  Table,
}

#[derive(Clone, Copy)]
pub struct Region {
  rect: Rect,
  id: Screen,
}

#[derive(Default)]
pub struct FocusRing {
  pointer: Option<Screen>,
  regions: Vec<Region>,
}

impl FocusRing {
  pub fn new() -> Self {
    Self {
      pointer: None,
      regions: Vec::new(),
    }
  }

  pub fn from(list: Vec<Region>) -> Self {
    Self {
      pointer: None,
      regions: list,
    }
  }

  pub fn begin_frame(&mut self) {
    self.regions.clear();
  }

  pub fn get_current(&self) -> Option<Screen> {
    self.pointer
  }

  pub fn set_current(&mut self, value: Screen) {
    self.pointer = Some(value)
  }

  pub fn screen_at(&self, x: u16, y: u16) -> Option<Screen> {
    self
      .regions
      .iter()
      .find(|region| region.rect.contains(Position { x, y }))
      .map(|x| x.id)
  }

  pub fn register(&mut self, screen: Screen, rect: Rect) {
    self.regions.push(Region { id: screen, rect });
  }
}
