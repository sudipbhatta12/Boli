//! Small native charts, rendered in logical pixels at the monitor's scale.
use crate::gtk::*;
use std::cell::Cell;
use std::f64::consts::{PI, TAU};
use std::rc::Rc;
pub struct Point(pub f64, pub String, pub usize);
struct Chart {
    points: Vec<Point>,
    hover: Cell<Option<usize>>,
    selected: Option<usize>,
    hint: String,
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
    drop(Rc::from_raw(p as *const Chart))
}
fn hit(values: &[f64], ring: bool, w: f64, h: f64, x: f64, y: f64) -> Option<usize> {
    if values.is_empty() || x < 0. || y < 0. || x >= w || y >= h {
        return None;
    }
    if !ring {
        return Some(((x / w * values.len() as f64) as usize).min(values.len() - 1));
    }
    let (dx, dy) = (x - w / 2., y - h / 2.);
    if (dx.hypot(dy) - (w.min(h) / 2. - 12.)).abs() > 12. {
        return None;
    }
    let mut offset = (dy.atan2(dx) + PI / 2.).rem_euclid(TAU) / TAU * values.iter().sum::<f64>();
    values.iter().position(|&v| {
        offset -= v;
        offset < 0.
    })
}
impl Chart {
    unsafe fn highlight(&self, w: W, i: Option<usize>) {
        if self.hover.replace(i) != i {
            gtk_widget_queue_draw(w);
        }
    }
    unsafe fn locate(&self, w: W, e: W) -> Option<usize> {
        let (mut x, mut y) = (0., 0.);
        gdk_event_get_coords(e, &mut x, &mut y);
        hit(
            &self.values,
            self.kind == 2,
            gtk_widget_get_allocated_width(w) as f64,
            gtk_widget_get_allocated_height(w) as f64,
            x,
            y,
        )
    }
}
unsafe extern "C" fn motion(w: W, e: W, p: W) -> i32 {
    let d = &*(p as *const Chart);
    d.highlight(w, d.locate(w, e));
    0
}
unsafe extern "C" fn leave(w: W, _: W, p: W) -> i32 {
    (&*(p as *const Chart)).highlight(w, None);
    0
}
unsafe extern "C" fn click(w: W, e: W, p: W) -> i32 {
    let d = &*(p as *const Chart);
    let mut b = 0;
    gdk_event_get_button(e, &mut b);
    if b == 1 {
        if let Some(i) = d.locate(w, e) {
            crate::push(d.points[i].2);
            return 1;
        }
    }
    0
}
unsafe extern "C" fn key(w: W, e: W, p: W) -> i32 {
    let d = &*(p as *const Chart);
    let mut k = 0;
    gdk_event_get_keyval(e, &mut k);
    let n = d.points.len();
    let mut i = d.hover.get().or(d.selected).unwrap_or(n - 1);
    match k {
        65361 | 65363 => {
            for _ in 0..n {
                i = if k == 65361 {
                    (i + n - 1) % n
                } else {
                    (i + 1) % n
                };
                if d.kind != 2 || d.values[i] > 0. {
                    break;
                }
            }
            d.highlight(w, Some(i));
        }
        65293 | 65421 | 32 => {
            if d.kind != 2 || d.values[i] > 0. {
                crate::push(d.points[i].2);
            }
        }
        _ => return 0,
    }
    1
}
unsafe fn center(cr: W, text: &str, x: f64, y: f64, size: f64, bold: bool) {
    let t = c(text);
    cairo_select_font_face(cr, c"Ubuntu Sans".as_ptr(), 0, bold as i32);
    cairo_set_font_size(cr, size);
    let mut ext = [0f64; 6];
    cairo_text_extents(cr, t.as_ptr(), ext.as_mut_ptr());
    cairo_move_to(cr, x - ext[2] / 2. - ext[0], y);
    cairo_show_text(cr, t.as_ptr());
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
    let active = d.hover.get().or(d.selected);
    if d.kind == 2 {
        let sum = d.values.iter().sum::<f64>();
        let radius = w.min(h) / 2. - 12.;
        cairo_set_line_width(cr, 16.);
        ink(cr, neutral, 0.08);
        cairo_arc(cr, w / 2., h / 2., radius, 0., TAU);
        cairo_stroke(cr);
        if sum > 0. {
            let mut a = -PI / 2.;
            for (i, (n, col)) in d.values.iter().zip([accent, IRIS, PINK]).enumerate() {
                let b = a + n / sum * TAU;
                if b > a {
                    cairo_set_line_width(cr, if active == Some(i) { 21. } else { 16. });
                    ink(
                        cr,
                        col,
                        if active.is_none() || active == Some(i) {
                            1.
                        } else {
                            0.38
                        },
                    );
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
        let (value, title) = match active {
            Some(i) if sum > 0. => (
                format!("{:.0}%", 100. * d.values[i] / sum),
                d.points[i].1.as_str(),
            ),
            _ => (format!("{sum:.0}"), "transcripts"),
        };
        ink(cr, neutral, 1.);
        center(cr, &value, w / 2., h / 2. + 2., 22., true);
        ink(cr, neutral, 0.72);
        center(cr, title, w / 2., h / 2. + 19., 12., false);
        return 0;
    }
    ink(
        cr,
        if active.is_some() { accent } else { neutral },
        if active.is_some() { 1. } else { 0.68 },
    );
    center(
        cr,
        active.map(|i| d.points[i].1.as_str()).unwrap_or(&d.hint),
        w / 2.,
        h - 4.,
        if d.kind == 0 { 12. } else { 13. },
        active.is_some(),
    );
    let h = h - 25.;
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
    if let Some(i) = active {
        let (x, y) = point(i);
        ink(cr, accent, 0.38);
        cairo_set_line_width(cr, 1.);
        line(cr, x, y, x, base);
        dot(cr, x, y, if mini { 7. } else { 10. });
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
        dot(
            cr,
            x,
            y,
            if active == Some(i) {
                4.5
            } else if mini {
                2.
            } else {
                3.4
            },
        );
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
pub unsafe fn chart(
    points: Vec<Point>,
    kind: u8,
    light: bool,
    scene: usize,
    selected: Option<usize>,
    hint: String,
) -> W {
    let w = gtk_drawing_area_new();
    gtk_widget_set_size_request(w, -1, [76, 220, 144][kind as usize]);
    let enabled = points.iter().any(|p| kind != 2 || p.0 > 0.);
    let d = Rc::new(Chart {
        values: points.iter().map(|p| p.0).collect(),
        points,
        kind,
        light,
        scene,
        selected,
        hint,
        hover: Cell::new(None),
    });
    let bind = |s: &str, f: W| {
        g_signal_connect_data(
            w,
            c(s).as_ptr(),
            f,
            Rc::into_raw(d.clone()) as W,
            free as W,
            0,
        );
    };
    bind("draw", draw as W);
    if enabled {
        gtk_widget_set_can_focus(w, 1);
        gtk_widget_add_events(w, (1 << 2) | (1 << 8) | (1 << 13) | (1 << 10));
        bind("motion-notify-event", motion as W);
        bind("leave-notify-event", leave as W);
        bind("focus-out-event", leave as W);
        bind("button-press-event", click as W);
        bind("key-press-event", key as W);
        gtk_widget_set_tooltip_text(
            w,
            if kind == 2 {
                c"Filter activity by script".as_ptr()
            } else {
                c"Open recording  ·  ← → to browse, Enter to open".as_ptr()
            },
        );
    }
    w
}
#[test]
fn chart_targets() {
    let a = [0., 3., 1.];
    assert_eq!(hit(&[], false, 210., 144., 0., 0.), None);
    assert_eq!(hit(&a, false, 210., 144., 209., 4.), Some(2));
    assert_eq!(hit(&a, false, 210., 144., 0., 1.), Some(0));
    assert_eq!(hit(&a, true, 210., 144., 105., 72.), None);
    assert_eq!(hit(&a, true, 210., 144., 165., 72.), Some(1));
    assert_eq!(hit(&a, true, 210., 144., 69., 24.), Some(2));
    assert_eq!(hit(&[0.; 3], true, 210., 144., 165., 72.), None);
}
