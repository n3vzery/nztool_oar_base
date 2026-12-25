//! Vector icons for the sidebar dock, drawn with the egui painter.
//!
//! Lucide-style: a 24x24 grid, round joins, one stroke weight, colored by
//! the theme. Add an icon by adding a variant and its line segments in the
//! same -12..12 coordinate space.

use eframe::egui::{self, Color32, Painter, Pos2, Rect, Stroke};
use eframe::epaint::PathShape;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    Home,
    Settings,
}

pub fn paint_icon(painter: &Painter, icon: Icon, rect: Rect, color: Color32, stroke_width: f32) {
    let center = rect.center();
    let size = rect.width().min(rect.height());
    let s = size / 24.0;
    let stroke = Stroke::new(stroke_width, color);
    let p = |x: f32, y: f32| -> Pos2 { egui::pos2(center.x + x * s, center.y + y * s) };

    match icon {
        Icon::Home => {
            // Roof peak to the eaves.
            let roof = vec![p(-9.0, -1.0), p(0.0, -9.0), p(9.0, -1.0)];
            painter.add(PathShape::line(roof, stroke));
            // Walls and base.
            let walls = vec![p(-7.0, -1.0), p(-7.0, 8.5), p(7.0, 8.5), p(7.0, -1.0)];
            painter.add(PathShape::line(walls, stroke));
            // Door.
            let door = vec![p(-2.5, 8.5), p(-2.5, 2.5), p(2.5, 2.5), p(2.5, 8.5)];
            painter.add(PathShape::line(door, stroke));
        }
        Icon::Settings => {
            // Sliders: three tracks with a thumb on each.
            painter.line_segment([p(-9.0, -5.5), p(9.0, -5.5)], stroke);
            painter.circle_filled(p(-3.0, -5.5), 2.4 * s, color);

            painter.line_segment([p(-9.0, 0.5), p(9.0, 0.5)], stroke);
            painter.circle_filled(p(3.5, 0.5), 2.4 * s, color);

            painter.line_segment([p(-9.0, 6.5), p(9.0, 6.5)], stroke);
            painter.circle_filled(p(-1.5, 6.5), 2.4 * s, color);
        }
    }
}
