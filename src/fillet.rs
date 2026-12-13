use gtk4::prelude::*;
use gtk4::{Align, DrawingArea};

#[derive(Clone, Copy)]
pub enum FilletCorner {
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

/// Draws a crisp concave quarter-circle shoulder fillet that melts a surface into a screen edge.
pub fn make_fillet(corner: FilletCorner, size: i32) -> DrawingArea {
    let area = DrawingArea::new();
    area.set_content_width(size);
    area.set_content_height(size);
    match corner {
        FilletCorner::TopLeft | FilletCorner::TopRight => area.set_valign(Align::Start),
        FilletCorner::BottomLeft | FilletCorner::BottomRight => area.set_valign(Align::End),
    }

    area.set_draw_func(move |_, cr, w, h| {
        let s = (w.min(h)) as f64;
        cr.set_source_rgba(0.110, 0.110, 0.125, 1.0); // #1c1c20 Adwaita matte dark
        match corner {
            FilletCorner::TopLeft => {
                cr.move_to(s, 0.0);
                cr.line_to(s, s);
                cr.arc_negative(0.0, s, s, 0.0, -std::f64::consts::FRAC_PI_2);
                cr.close_path();
            }
            FilletCorner::TopRight => {
                cr.move_to(0.0, 0.0);
                cr.line_to(0.0, s);
                cr.arc(s, s, s, std::f64::consts::PI, 1.5 * std::f64::consts::PI);
                cr.close_path();
            }
            FilletCorner::BottomLeft => {
                cr.move_to(s, s);
                cr.line_to(s, 0.0);
                cr.arc(0.0, 0.0, s, 0.0, std::f64::consts::FRAC_PI_2);
                cr.close_path();
            }
            FilletCorner::BottomRight => {
                cr.move_to(0.0, s);
                cr.line_to(0.0, 0.0);
                cr.arc_negative(s, 0.0, s, std::f64::consts::PI, std::f64::consts::FRAC_PI_2);
                cr.close_path();
            }
        }
        let _ = cr.fill();
    });
    area
}
