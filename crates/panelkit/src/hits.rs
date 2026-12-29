use ratatui_core::layout::{Position, Rect};

/// Areas that react to the mouse, filled while drawing.
pub struct HitMap<A> {
    areas: Vec<(Rect, A)>,
}

impl<A> Default for HitMap<A> {
    fn default() -> Self {
        HitMap { areas: vec![] }
    }
}

impl<A: Copy> HitMap<A> {
    pub fn add(&mut self, area: Rect, action: A) {
        self.areas.push((area, action));
    }

    /// The area drawn last wins.
    pub fn at(&self, x: u16, y: u16) -> Option<(Rect, A)> {
        self.areas.iter().rev().find(|(r, _)| r.contains(Position::new(x, y))).copied()
    }

    /// Takes the areas below a popup out of play. Clicks next to it do `outside`.
    pub fn cover(&mut self, screen: Rect, outside: A) {
        self.areas.clear();
        self.add(screen, outside);
    }

    pub fn iter(&self) -> impl Iterator<Item = &(Rect, A)> {
        self.areas.iter()
    }
}
