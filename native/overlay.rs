use crate::{gtk::*, panel::*, push};
use std::{
    cell::RefCell,
    f64::consts::{PI, TAU},
};
thread_local!(
    static DATA: RefCell<(u8, [f64; 13], f64)> = const { RefCell::new((0, [0.; 13], 0.)) };
);
fn dims(m: u8) -> (i32, i32) {
    match m {
        1 | 2 => (78, 29),
        5 => (178, 32),
        _ => (60, 26),
    }
}
unsafe extern "C" fn click(_: W, event: W, _: W) -> i32 {
    let _ = event;
    if DATA.with(|d| d.borrow().0) == 2 {
        push(STOP);
    }
    1
}
unsafe extern "C" fn draw(_: W, cr: W, _: W) -> i32 {
    let (m, levels, phase) = DATA.with(|d| *d.borrow());
    let (w, h) = dims(m);
    let (w, y) = (w as f64, h as f64 / 2.);
    cairo_set_operator(cr, 1);
    cairo_set_source_rgba(cr, 0., 0., 0., 0.);
    cairo_paint(cr);
    cairo_set_operator(cr, 2);
    cairo_arc(cr, y, y, y - 0.5, PI / 2., PI * 1.5);
    cairo_arc(cr, w - y, y, y - 0.5, -PI / 2., PI / 2.);
    cairo_close_path(cr);
    cairo_set_source_rgba(cr, 0.032, 0.032, 0.04, 0.97);
    cairo_fill_preserve(cr);
    cairo_set_source_rgba(cr, 0.48, 0.48, 0.5, 0.55);
    cairo_set_line_width(cr, 1.);
    cairo_stroke(cr);
    cairo_set_line_cap(cr, 1);
    let white = |v| cairo_set_source_rgba(cr, 1., 1., 1., v);
    let line = |x, a, t, b| {
        cairo_move_to(cr, x, a);
        cairo_line_to(cr, t, b);
        cairo_stroke(cr)
    };
    if m == 5 {
        white(1.);
        cairo_select_font_face(cr, c"Ubuntu Sans".as_ptr(), 0, 1);
        cairo_set_font_size(cr, 13.);
        cairo_move_to(cr, 15., 20.);
        cairo_show_text(cr, c"Esc again to cancel".as_ptr());
        return 1;
    }
    if m == 3 {
        for i in 0..3 {
            let f = i as f64;
            let v = ((phase - 1.1 * f).sin() + 1.) / 2.;
            white(0.38 + v * 0.62);
            cairo_arc(cr, w / 2. + (f - 1.) * 8., y + 1.5 - 3. * v, 1.9, 0., TAU);
            cairo_fill(cr);
        }
        return 1;
    }
    cairo_set_line_width(cr, 2.3);
    for (i, &v) in levels.iter().enumerate() {
        let f = i as f64;
        let half = 0.36 + v * (0.45 + 0.55 * (PI * f / 4.).sin().abs()) * 8.8;
        let x = w / 2. + 4. * (f - 6.);
        white(0.76 + 0.24 * v);
        line(x, y - half, x, y + half);
    }
    1
}
pub unsafe fn new() -> W {
    let w = gtk_window_new(1);
    gtk_widget_set_name(w, c"bubble".as_ptr());
    gtk_widget_set_visual(w, gdk_screen_get_rgba_visual(gdk_screen_get_default()));
    gtk_window_set_accept_focus(w, 0);
    gtk_window_set_focus_on_map(w, 0);
    gtk_window_set_resizable(w, 0);
    gtk_window_set_keep_above(w, 1);
    gtk_widget_set_app_paintable(w, 1);
    gtk_widget_add_events(w, 1 << 8);
    connect(w, "draw", draw as W, 0);
    connect(w, "button-press-event", click as W, 0);
    w
}
pub unsafe fn show(win: W, mode: u8) {
    DATA.with(|d| *d.borrow_mut() = (mode, [0.; 13], 0.));
    if mode == 0 {
        gtk_widget_hide(win);
        return;
    }
    let (w, h) = dims(mode);
    let d = gdk_display_get_default();
    let (mut x, mut y) = (0, 0);
    gdk_device_get_position(
        gdk_seat_get_pointer(gdk_display_get_default_seat(d)),
        NIL,
        &mut x,
        &mut y,
    );
    let mut r = [0; 4];
    gdk_monitor_get_workarea(gdk_display_get_monitor_at_point(d, x, y), r.as_mut_ptr());
    gtk_widget_set_size_request(win, w, h);
    gtk_window_resize(win, w, h);
    gtk_window_move(win, r[0] + (r[2] - w) / 2, r[1] + r[3] - h - 18);
    gtk_widget_show_all(win);
    let region = cairo_region_create();
    if mode == 2 {
        cairo_region_union_rectangle(region, [0, 0, w, h].as_ptr());
    }
    gdk_window_input_shape_combine_region(gtk_widget_get_window(win), region, 0, 0);
    cairo_region_destroy(region);
    gtk_widget_queue_draw(win)
}
pub unsafe fn pulse(win: W, v: f64) {
    DATA.with(|d| {
        let mut a = d.borrow_mut();
        a.1.rotate_left(1);
        a.1[12] = (v * 4.).min(1.).powf(0.65);
        a.2 += 0.38;
    });
    gtk_widget_queue_draw(win)
}
