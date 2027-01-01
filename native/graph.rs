//! Small native charts, rendered in logical pixels at the monitor's scale.
use crate::gtk::*;
use std::f64::consts::{PI, TAU};
struct Chart {
    values: Vec<f64>,
    kind: u8,
    light: bool,
    scene: usize,
}
const PEACH: [f64; 3] = [1., 0.57, 0.43];
const PINK: [f64; 3] = [0.93, 0.34, 0.50];
const IRIS: [f64; 3] = [0.59, 0.52, 0.99];
unsafe fn ink(cr: W, v: [f64; 3], a: f64) {
    cairo_set_source_rgba(cr, v[0], v[1], v[2], a)
}
unsafe fn line(cr: W, x: f64, y: f64, r: f64, s: f64) {
    cairo_move_to(cr, x, y);
    cairo_line_to(cr, r, s);
    cairo_stroke(cr);
}
unsafe fn dot(cr: W, x: f64, y: f64, r: f64) {
    cairo_arc(cr, x, y, r, 0., TAU);
    cairo_fill(cr);
}
unsafe extern "C" fn free(p: W, _: W) {
    drop(Box::from_raw(p as *mut Chart))
}
unsafe extern "C" fn draw(widget: W, cr: W, p: W) -> i32 {
    let d = &*(p as *const Chart);
    let (w, h) = (
        gtk_widget_get_allocated_width(widget) as f64,
        gtk_widget_get_allocated_height(widget) as f64,
    );
    let neutral = if d.light {
        [0.16, 0.15, 0.19]
    } else {
        [1., 0.97, 0.95]
    };
    let accent = if d.light {
        [
            [0.48, 0.40, 0.32],
            [0.72, 0.3, 0.58],
            [0.06, 0.48, 0.76],
            [0.85, 0.24, 0.25],
        ][d.scene]
    } else {
        [
            [0.91, 0.86, 0.76],
            [1.0, 0.63, 0.79],
            [0.38, 0.83, 1.0],
            PEACH,
        ][d.scene]
    };
    cairo_set_line_cap(cr, 1);
    if d.kind == 2 {
        let sum = d.values.iter().sum::<f64>();
        let radius = w.min(h) / 2. - 12.;
        cairo_set_line_width(cr, 16.);
        ink(cr, neutral, 0.08);
        cairo_arc(cr, w / 2., h / 2., radius, 0., TAU);
        cairo_stroke(cr);
        if sum > 0. {
            let mut a = -PI / 2.;
            for (n, col) in d.values.iter().zip([accent, IRIS, PINK]) {
                let b = a + n / sum * TAU;
                if b > a {
                    ink(cr, col, 1.);
                    cairo_set_line_cap(cr, 0);
                    let gap = if n < &sum {
                        0.018f64.min((b - a) * 0.2)
                    } else {
                        0.
                    };
                    cairo_arc(cr, w / 2., h / 2., radius, a + gap, b - gap);
                    cairo_stroke(cr);
                }
                a = b;
            }
        }
        return 0;
    }
    if d.values.is_empty() {
        return 0;
    }
    let mini = d.kind == 0;
    let max = d.values.iter().copied().fold(1.0, f64::max);
    let n = d.values.len();
    let dx = w / n as f64;
    let base = h - 7.;
    let point = |i: usize| {
        (
            (i as f64 + 0.5) * dx,
            base - (h - if mini { 14. } else { 34. }) * d.values[i] / max,
        )
    };
    if !mini {
        cairo_set_line_width(cr, 1.);
        for i in 0..4 {
            ink(cr, neutral, 0.085);
            let y = (base - i as f64 * (base - 27.) / 3.).floor() + 0.5;
            line(cr, 0., y, w, y);
        }
    }
    let path = || {
        let (x, y) = point(0);
        cairo_move_to(cr, x, y);
        for i in 1..n {
            let (x0, y0) = point(i - 1);
            let (x, y) = point(i);
            let m = (x + x0) * 0.5;
            cairo_curve_to(cr, m, y0, m, y, x, y);
        }
    };
    path();
    cairo_line_to(cr, point(n - 1).0, base);
    cairo_line_to(cr, point(0).0, base);
    cairo_close_path(cr);
    let fill = cairo_pattern_create_linear(0., 0., 0., base);
    cairo_pattern_add_color_stop_rgba(fill, 0., accent[0], accent[1], accent[2], 0.45);
    cairo_pattern_add_color_stop_rgba(fill, 1., accent[0], accent[1], accent[2], 0.01);
    cairo_set_source(cr, fill);
    cairo_fill(cr);
    cairo_pattern_destroy(fill);
    path();
    cairo_set_line_width(cr, 2.5);
    ink(cr, accent, 1.);
    cairo_stroke(cr);
    for i in 0..n {
        let (x, y) = point(i);
        ink(cr, accent, 0.13);
        dot(cr, x, y, if mini { 4. } else { 7. });
        ink(cr, accent, 1.);
        dot(cr, x, y, if mini { 2. } else { 3.4 });
        if !mini && dx > 32. {
            let s = c(&format!("{:.0}", d.values[i]));
            cairo_select_font_face(cr, c"Ubuntu Sans".as_ptr(), 0, 1);
            cairo_set_font_size(cr, 12.);
            let mut ext = [0f64; 6];
            cairo_text_extents(cr, s.as_ptr(), ext.as_mut_ptr());
            ink(cr, neutral, 0.88);
            cairo_move_to(cr, x - ext[2] * 0.5 - ext[0], y - 11.);
            cairo_show_text(cr, s.as_ptr());
        }
    }
    0
}
pub unsafe fn chart(values: Vec<f64>, kind: u8, light: bool, scene: usize, height: i32) -> W {
    let w = gtk_drawing_area_new();
    gtk_widget_set_size_request(w, -1, height);
    let d = Box::into_raw(Box::new(Chart {
        values,
        kind,
        light,
        scene,
    })) as W;
    g_signal_connect_data(w, c"draw".as_ptr(), draw as W, d, free as W, 0);
    w
}
