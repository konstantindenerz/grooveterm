//! Splits areas into tracks with a base size that share the space left over.

use ratatui_core::layout::Rect;

/// Size at the smallest layout, and the share of any extra space.
pub type Track = (u16, u16);

fn split<const N: usize>(total: u16, tracks: [Track; N]) -> [(u16, u16); N] {
    let base: u16 = tracks.iter().map(|t| t.0).sum();
    let weight: u32 = tracks.iter().map(|t| t.1 as u32).sum::<u32>().max(1);
    let extra = total.saturating_sub(base) as u32;
    let mut shares = 0;
    let mut start = 0;
    tracks.map(|(size, share)| {
        // Rounding the running total keeps the leftovers spread out
        let before = extra * shares / weight;
        shares += share as u32;
        let len = size + (extra * shares / weight - before) as u16;
        let at = start;
        start += len;
        (at, len)
    })
}

pub fn rows<const N: usize>(area: Rect, tracks: [Track; N]) -> [Rect; N] {
    split(area.height, tracks).map(|(y, height)| Rect { y: area.y + y, height, ..area }.intersection(area))
}

pub fn columns<const N: usize>(area: Rect, tracks: [Track; N]) -> [Rect; N] {
    split(area.width, tracks).map(|(x, width)| Rect { x: area.x + x, width, ..area }.intersection(area))
}

/// Parts of the same height. What does not divide evenly stays free at the bottom.
pub fn even_rows<const N: usize>(area: Rect) -> [Rect; N] {
    let height = area.height / N as u16;
    std::array::from_fn(|i| Rect { y: area.y + i as u16 * height, height, ..area })
}

/// Parts of the same width in the middle of the area.
pub fn even_columns<const N: usize>(area: Rect) -> [Rect; N] {
    let width = area.width / N as u16;
    let left = area.x + area.width % N as u16 / 2;
    std::array::from_fn(|i| Rect { x: left + i as u16 * width, width, ..area })
}

/// Cuts columns off the left and the right.
pub fn inset(area: Rect, left: u16, right: u16) -> Rect {
    let left = left.min(area.width);
    Rect { x: area.x + left, width: (area.width - left).saturating_sub(right), ..area }
}

/// Cuts rows off the top.
pub fn below(area: Rect, rows: u16) -> Rect {
    let rows = rows.min(area.height);
    Rect { y: area.y + rows, height: area.height - rows, ..area }
}

pub fn row(area: Rect, y: u16) -> Rect {
    Rect { y: area.y + y, height: 1, ..area }.intersection(area)
}

/// A box of this size in the middle of the area.
pub fn center(area: Rect, width: u16, height: u16) -> Rect {
    let (width, height) = (width.min(area.width), height.min(area.height));
    Rect { x: area.x + (area.width - width) / 2, y: area.y + (area.height - height) / 2, width, height }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base_sizes_hold_at_the_smallest_size() {
        let [a, b, c] = columns(Rect::new(3, 0, 10, 1), [(2, 1), (5, 0), (3, 1)]);
        assert_eq!([(a.x, a.width), (b.x, b.width), (c.x, c.width)], [(3, 2), (5, 5), (10, 3)]);
    }

    #[test]
    fn extra_space_is_used_up() {
        for width in 10..60 {
            let parts = columns(Rect::new(0, 0, width, 1), [(2, 1), (5, 0), (3, 2)]);
            assert_eq!(parts.iter().map(|r| r.width).sum::<u16>(), width);
            assert_eq!(parts[1].width, 5);
            assert_eq!(parts[1].right(), parts[2].x);
        }
    }

    #[test]
    fn too_little_space_never_leaves_the_area() {
        let area = Rect::new(0, 0, 4, 4);
        for r in rows(area, [(3, 1), (3, 1), (3, 1)]) {
            assert_eq!(r.intersection(area).area(), r.area());
        }
    }
}
