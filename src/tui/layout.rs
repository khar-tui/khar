use ratatui::layout::{Constraint, Direction, Layout, Rect};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LayoutAreas {
    pub history: Rect,
    pub response: Rect,
    pub command: Rect,
    pub status: Rect,
}

pub fn layout_areas(area: Rect) -> LayoutAreas {
    let vertical = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(3)])
        .split(area);

    let top = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(vertical[0]);

    let bottom = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(2), Constraint::Length(1)])
        .split(vertical[1]);

    LayoutAreas {
        history: top[0],
        response: top[1],
        command: bottom[0],
        status: bottom[1],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rects(areas: LayoutAreas) -> [Rect; 4] {
        [areas.history, areas.response, areas.command, areas.status]
    }

    fn within(rect: Rect, area: Rect) -> bool {
        rect.x >= area.x
            && rect.y >= area.y
            && rect.x.saturating_add(rect.width) <= area.x.saturating_add(area.width)
            && rect.y.saturating_add(rect.height) <= area.y.saturating_add(area.height)
    }

    fn overlaps(a: Rect, b: Rect) -> bool {
        a.x < b.x.saturating_add(b.width)
            && b.x < a.x.saturating_add(a.width)
            && a.y < b.y.saturating_add(b.height)
            && b.y < a.y.saturating_add(a.height)
    }

    fn assert_layout(width: u16, height: u16) {
        let area = Rect::new(0, 0, width, height);
        let areas = layout_areas(area);
        let panes = rects(areas);

        assert!(panes.iter().all(|rect| within(*rect, area)));
        for (index, first) in panes.iter().enumerate() {
            for second in &panes[index + 1..] {
                assert!(!overlaps(*first, *second));
            }
        }

        assert_eq!(areas.history.y, areas.response.y);
        assert_eq!(areas.history.height, areas.response.height);
        assert_eq!(areas.history.x + areas.history.width, areas.response.x);
        assert_eq!(areas.command.y + areas.command.height, areas.status.y);
        assert_eq!(areas.command.x, areas.status.x);
        assert_eq!(areas.command.width, areas.status.width);
    }

    #[test]
    fn layouts_80_by_24_without_overflow_or_overlap() {
        assert_layout(80, 24);
    }

    #[test]
    fn layouts_larger_dimensions_without_overflow_or_overlap() {
        assert_layout(81, 25);
        assert_layout(120, 40);
    }
}
