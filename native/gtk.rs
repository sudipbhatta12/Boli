//! Minimal GTK3, GDK, D-Bus and Cairo ABI for Ubuntu GNOME.
use std::ffi::{c_char, c_void, CString};
pub type W = *mut c_void;
pub type S = *const c_char;
pub const NIL: W = std::ptr::null_mut();
pub fn c(s: &str) -> CString {
    CString::new(s.replace('\0', "")).unwrap()
}
#[link(name = "libgtk-3.so.0", kind = "dylib", modifiers = "+verbatim")]
extern "C" {
    pub fn gtk_entry_new() -> W;
    pub fn gtk_entry_set_text(w: W, s: S);
    pub fn gtk_entry_get_text(w: W) -> S;
    pub fn gtk_entry_set_placeholder_text(w: W, s: S);
    pub fn gtk_entry_set_width_chars(w: W, n: i32);
    pub fn gtk_text_view_new() -> W;
    pub fn gtk_text_view_set_wrap_mode(w: W, i: i32);
    pub fn gtk_text_view_get_buffer(w: W) -> W;
    pub fn gtk_text_buffer_set_text(w: W, s: S, n: i32);
    pub fn gtk_text_buffer_get_bounds(w: W, a: W, b: W);
    pub fn gtk_text_buffer_get_text(w: W, a: W, b: W, hidden: i32) -> S;
    pub fn gtk_image_new_from_icon_name(n: S, k: i32) -> W;
    pub fn gtk_button_new() -> W;
    pub fn gtk_label_set_ellipsize(w: W, t: i32);
    pub fn gtk_widget_set_can_focus(w: W, yes: i32);
    pub fn gtk_text_view_set_editable(w: W, yes: i32);
    pub fn gtk_widget_grab_focus(w: W);
    pub fn gtk_file_chooser_native_new(title: S, parent: W, action: i32, accept: S, cancel: S)
        -> W;
    pub fn gtk_file_chooser_get_filename(w: W) -> S;
    pub fn gtk_native_dialog_destroy(w: W);
    pub fn gtk_native_dialog_set_modal(w: W, m: i32);
    pub fn gtk_native_dialog_show(w: W);
    pub fn gtk_stack_new() -> W;
    pub fn gtk_stack_set_homogeneous(w: W, b: i32);
    pub fn gtk_stack_set_transition_type(w: W, t: i32);
    pub fn gtk_stack_set_transition_duration(w: W, ms: u32);
    pub fn gtk_stack_set_visible_child(w: W, child: W);
    pub fn gtk_combo_box_text_new() -> W;
    pub fn gtk_combo_box_text_append_text(w: W, v: S);
    pub fn gtk_combo_box_set_active(w: W, i: i32);
    pub fn gtk_combo_box_get_active(w: W) -> i32;
    pub fn gtk_switch_new() -> W;
    pub fn gtk_switch_set_active(w: W, t: i32);
    pub fn gtk_init(a: W, b: W);
    pub fn gtk_main();
    pub fn gtk_main_quit();
    pub fn gtk_window_new(k: i32) -> W;
    pub fn gtk_window_set_title(w: W, s: S);
    pub fn gtk_window_set_wmclass(w: W, a: S, b: S);
    pub fn gtk_window_set_icon_from_file(w: W, s: S, e: W) -> i32;
    pub fn gtk_window_set_default_size(w: W, x: i32, y: i32);
    pub fn gtk_window_set_position(w: W, pos: i32);
    pub fn gtk_window_set_accept_focus(w: W, b: i32);
    pub fn gtk_window_set_focus_on_map(w: W, b: i32);
    pub fn gtk_window_set_resizable(w: W, b: i32);
    pub fn gtk_window_set_keep_above(w: W, b: i32);
    pub fn gtk_window_is_active(w: W) -> i32;
    pub fn gtk_window_move(w: W, x: i32, y: i32);
    pub fn gtk_window_resize(w: W, x: i32, y: i32);
    pub fn gtk_window_present(w: W);
    pub fn gtk_widget_set_name(w: W, s: S);
    pub fn gtk_widget_set_sensitive(w: W, b: i32);
    pub fn gtk_widget_get_visible(w: W) -> i32;
    pub fn gtk_widget_set_size_request(w: W, x: i32, y: i32);
    pub fn gtk_widget_set_valign(w: W, v: i32);
    pub fn gtk_widget_set_visual(w: W, v: W);
    pub fn gtk_widget_show_all(w: W);
    pub fn gtk_widget_hide(w: W);
    pub fn gtk_widget_destroy(w: W);
    pub fn gtk_widget_queue_draw(w: W);
    pub fn gtk_widget_set_app_paintable(w: W, v: i32);
    pub fn gtk_widget_get_window(w: W) -> W;
    pub fn gtk_widget_add_events(w: W, m: i32);
    pub fn gtk_widget_set_tooltip_text(w: W, s: S);
    pub fn gtk_box_new(o: i32, s: i32) -> W;
    pub fn gtk_box_pack_start(b: W, w: W, x: i32, f: i32, p: u32);
    pub fn gtk_container_add(w: W, ch: W);
    pub fn gtk_button_new_with_label(s: S) -> W;
    pub fn gtk_button_new_from_icon_name(s: S, size: i32) -> W;
    pub fn gtk_image_new_from_pixbuf(p: W) -> W;
    pub fn gtk_box_reorder_child(w: W, c: W, i: i32);
    pub fn gtk_label_new(s: S) -> W;
    pub fn gtk_label_set_text(w: W, s: S);
    pub fn gtk_label_set_xalign(w: W, x: f32);
    pub fn gtk_label_set_line_wrap(w: W, b: i32);
    pub fn gtk_label_set_line_wrap_mode(w: W, b: i32);
    pub fn gtk_label_set_max_width_chars(w: W, n: i32);
    pub fn gtk_label_set_selectable(w: W, b: i32);
    pub fn gtk_scrolled_window_new(h: W, v: W) -> W;
    pub fn gtk_scrolled_window_set_policy(w: W, h: i32, v: i32);
    pub fn gtk_clipboard_get(atom: W) -> W;
    pub fn gtk_clipboard_set_text(clip: W, s: S, len: i32);
    pub fn gtk_css_provider_new() -> W;
    pub fn gtk_css_provider_load_from_data(w: W, s: S, n: isize, e: W) -> i32;
    pub fn gtk_style_context_add_provider_for_screen(d: W, p: W, i: u32);
    pub fn gtk_menu_new() -> W;
    pub fn gtk_menu_item_new_with_label(s: S) -> W;
    pub fn gtk_menu_shell_append(w: W, i: W);
}
#[link(name = "libgdk-3.so.0", kind = "dylib", modifiers = "+verbatim")]
extern "C" {
    pub fn gdk_screen_get_default() -> W;
    pub fn gdk_screen_get_rgba_visual(d: W) -> W;
    pub fn gdk_display_get_default() -> W;
    pub fn gdk_display_get_default_seat(d: W) -> W;
    pub fn gdk_seat_get_pointer(s: W) -> W;
    pub fn gdk_device_get_position(d: W, s: W, x: *mut i32, y: *mut i32);
    pub fn gdk_display_get_monitor_at_point(d: W, x: i32, y: i32) -> W;
    pub fn gdk_monitor_get_workarea(m: W, r: *mut i32);
    pub fn gdk_atom_intern_static_string(s: S) -> W;
    pub fn gdk_event_get_coords(e: W, x: *mut f64, y: *mut f64) -> i32;
    pub fn gdk_event_get_button(e: W, b: *mut u32) -> i32;
    pub fn gdk_event_get_keyval(e: W, x: *mut u32) -> i32;
    pub fn gdk_window_input_shape_combine_region(w: W, r: W, x: i32, y: i32);
    #[cfg(test)]
    pub fn gdk_pixbuf_get_from_window(w: W, x: i32, y: i32, width: i32, height: i32) -> W;
}
#[link(
    name = "libgdk_pixbuf-2.0.so.0",
    kind = "dylib",
    modifiers = "+verbatim"
)]
extern "C" {
    pub fn gdk_pixbuf_new_from_file_at_scale(s: S, x: i32, y: i32, p: i32, e: W) -> W;
    #[cfg(test)]
    pub fn gdk_pixbuf_save(p: W, s: S, t: S, e: W, ...) -> i32;
}
#[link(name = "libgobject-2.0.so.0", kind = "dylib", modifiers = "+verbatim")]
extern "C" {
    pub fn g_signal_connect_data(w: W, s: S, f: W, data: W, n: W, flags: i32) -> u64;
    pub fn g_object_unref(w: W);
}
#[link(name = "libglib-2.0.so.0", kind = "dylib", modifiers = "+verbatim")]
extern "C" {
    pub fn g_unix_fd_add(
        fd: i32,
        condition: u32,
        f: unsafe extern "C" fn(i32, u32, W) -> i32,
        data: W,
    ) -> u32;
    pub fn g_source_remove(id: u32) -> i32;
    pub fn g_timeout_add(ms: u32, f: unsafe extern "C" fn(W) -> i32, data: W) -> u32;
    pub fn g_unix_signal_add(sig: i32, f: unsafe extern "C" fn(W) -> i32, data: W) -> u32;
    pub fn g_set_prgname(s: S);
    pub fn g_set_application_name(s: S);
    pub fn g_variant_get_child_value(v: W, i: usize) -> W;
    pub fn g_variant_get_boolean(v: W) -> i32;
    pub fn g_variant_unref(v: W);
    pub fn g_date_time_new_from_unix_local(t: i64) -> W;
    pub fn g_date_time_format(t: W, s: S) -> *mut c_char;
    pub fn g_date_time_unref(t: W);
    pub fn g_free(p: W);
}
#[link(name = "libgio-2.0.so.0", kind = "dylib", modifiers = "+verbatim")]
extern "C" {
    pub fn g_bus_get_sync(b: i32, c: W, e: W) -> W;
    pub fn g_dbus_connection_signal_subscribe(
        bus: W,
        sender: S,
        interface: S,
        name: S,
        path: S,
        arg: S,
        flags: u32,
        cb: W,
        data: W,
        drop: W,
    ) -> u32;
}
#[link(
    name = "libayatana-appindicator3.so.1",
    kind = "dylib",
    modifiers = "+verbatim"
)]
extern "C" {
    pub fn app_indicator_new(id: S, icon: S, cat: i32) -> W;
    pub fn app_indicator_set_status(i: W, status: i32);
    pub fn app_indicator_set_menu(i: W, m: W);
}
#[link(name = "libcairo.so.2", kind = "dylib", modifiers = "+verbatim")]
extern "C" {
    pub fn cairo_set_operator(cr: W, o: i32);
    pub fn cairo_set_source_rgba(cr: W, r: f64, g: f64, b: f64, a: f64);
    pub fn cairo_paint(cr: W);
    pub fn cairo_arc(cr: W, x: f64, y: f64, r: f64, a: f64, b: f64);
    pub fn cairo_close_path(cr: W);
    pub fn cairo_fill(cr: W);
    pub fn cairo_fill_preserve(cr: W);
    pub fn cairo_move_to(cr: W, x: f64, y: f64);
    pub fn cairo_line_to(cr: W, x: f64, y: f64);
    pub fn cairo_set_line_cap(cr: W, c: i32);
    pub fn cairo_set_line_width(cr: W, w: f64);
    pub fn cairo_stroke(cr: W);
    pub fn cairo_region_create() -> W;
    pub fn cairo_region_union_rectangle(r: W, a: *const i32) -> i32;
    pub fn cairo_region_destroy(r: W);
}
extern "C" {
    pub fn gtk_drawing_area_new() -> W;
    pub fn gtk_widget_get_allocated_width(w: W) -> i32;
    pub fn gtk_widget_get_allocated_height(w: W) -> i32;
    pub fn gtk_menu_button_new() -> W;
    pub fn gtk_menu_button_set_popup(w: W, m: W);
    pub fn gtk_text_view_set_pixels_below_lines(w: W, k: i32);
    pub fn cairo_curve_to(cr: W, x: f64, y: f64, p: f64, q: f64, u: f64, v: f64);
    pub fn cairo_pattern_create_linear(x: f64, y: f64, r: f64, s: f64) -> W;
    pub fn cairo_pattern_add_color_stop_rgba(p: W, t: f64, r: f64, g: f64, b: f64, a: f64);
    pub fn cairo_set_source(cr: W, p: W);
    pub fn cairo_pattern_destroy(p: W);
    pub fn cairo_select_font_face(cr: W, s: S, a: i32, b: i32);
    pub fn cairo_show_text(cr: W, s: S);
    pub fn cairo_set_font_size(cr: W, n: f64);
    pub fn cairo_text_extents(cr: W, s: S, ext: *mut f64);
}
extern "C" {
    pub fn gtk_box_set_homogeneous(b: W, a: i32);
}
