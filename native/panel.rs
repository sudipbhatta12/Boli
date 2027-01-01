use crate::preferences::*;
pub const LOCAL_ESC: usize = 46;
pub const EN_RETRY: usize = 1 << 38;
pub const WARM: usize = 59;
pub const GENERAL: usize = 50;
pub const SHORTCUTS: usize = 51;
pub const STORAGE: usize = 52;
pub const RECOVERY: usize = 53;
pub const CLIP: usize = 54;
pub const NEXT_PAGE: usize = 55;
pub const PREV_PAGE: usize = 56;
pub const RESTORE_LIMIT: usize = 57;
pub const CHOOSE: usize = 60;
pub const LIMIT: usize = 70;
pub const KEY: usize = 1 << 28;
pub const REC_ACTION: usize = 1 << 44;
pub const PAGE_SIZE: usize = 20;
unsafe extern "C" fn switched(_: W, _: W, a: W) {
    push(a as usize)
}
unsafe extern "C" fn chosen(w: W, a: W) {
    let idx = gtk_combo_box_get_active(w);
    if idx >= 0 {
        push(a as usize + idx as usize)
    }
}
unsafe extern "C" fn retire(child: W) -> i32 {
    gtk_widget_destroy(child);
    0
}
unsafe fn combo(b: W, items: &[&str], selected: usize, base: usize) {
    let w = pack(b, gtk_combo_box_text_new(), false);
    for s in items {
        gtk_combo_box_text_append_text(w, c(s).as_ptr());
    }
    gtk_combo_box_set_active(w, selected as i32);
    gtk_widget_set_size_request(w, 204, -1);
    gtk_widget_set_valign(w, 3);
    connect(w, "changed", chosen as W, base);
}
unsafe fn toggle(b: W, on: bool, a: usize) {
    let w = pack(b, gtk_switch_new(), false);
    gtk_switch_set_active(w, on as i32);
    gtk_widget_set_valign(w, 3);
    connect(w, "notify::active", switched as W, a);
}
unsafe fn pref(v: W, key: &str, desc: &str) -> W {
    let r = name(row(v, 18), "setting");
    let left = column(r, 4, true, "");
    label(left, key, "bold", false);
    if !desc.is_empty() {
        wrap(left, desc, "muted", 29);
    }
    r
}
use crate::{gtk::*, history::*, push};
use std::{ffi::CStr, path::Path};
pub const FORMAT: usize = 44;
pub const NOTE_RETRY: usize = 45;
pub const RAW: usize = 800;
pub const IMPORT: usize = 42;
pub const FILE_READY: usize = 43;
pub const OPEN: usize = 1;
pub const QUIT: usize = 2;
pub const CLOSE: usize = 3;
pub const STOP: usize = 4;
pub const CANCEL: usize = 5;
pub const START: usize = 6;
pub const CLEAR: usize = 7;
pub const PANEL: usize = 8;
pub const PASTE: usize = 9;
pub const LOGIN: usize = 10;
pub const LANG: usize = 11;
pub const FOLDER: usize = 12;
pub const COPY: usize = 100;
pub const PLAY: usize = 200;
pub const RETRY: usize = 300;
pub const DELETE: usize = 400;
pub unsafe fn connect(w: W, s: &str, f: W, n: usize) {
    g_signal_connect_data(w, c(s).as_ptr(), f, n as W, NIL, 0);
}
unsafe extern "C" fn clicked(_: W, n: W) {
    push(n as usize)
}
unsafe extern "C" fn close(_: W, _: W, _: W) -> i32 {
    push(CLOSE);
    1
}
unsafe extern "C" fn key(_: W, e: W, _: W) -> i32 {
    let mut k = 0;
    gdk_event_get_keyval(e, &mut k);
    if k == 65307 {
        push(LOCAL_ESC);
        1
    } else {
        0
    }
}
unsafe fn name(w: W, n: &str) -> W {
    gtk_widget_set_name(w, c(n).as_ptr());
    w
}
unsafe fn pack(b: W, w: W, grow: bool) -> W {
    gtk_box_pack_start(b, w, grow as i32, 1, 0);
    w
}
unsafe fn row(b: W, gap: i32) -> W {
    pack(b, gtk_box_new(0, gap), false)
}
unsafe fn label(b: W, s: &str, n: &str, grow: bool) -> W {
    let w = name(gtk_label_new(c(s).as_ptr()), n);
    gtk_label_set_xalign(w, 0.);
    pack(b, w, grow)
}
unsafe fn button(b: W, s: &str, n: &str, action: usize) -> W {
    let w = name(gtk_button_new_with_label(c(s).as_ptr()), n);
    connect(w, "clicked", clicked as W, action);
    gtk_widget_set_valign(w, 3);
    pack(b, w, false)
}
unsafe fn icon(b: W, s: &str, tip: &str, action: usize) -> W {
    let w = name(gtk_button_new_from_icon_name(c(s).as_ptr(), 1), "icon");
    gtk_widget_set_tooltip_text(w, c(tip).as_ptr());
    connect(w, "clicked", clicked as W, action);
    pack(b, w, false)
}
unsafe fn stamp(t: u64, fmt: &str) -> String {
    let d = g_date_time_new_from_unix_local((t / 1000) as i64);
    if d.is_null() {
        return String::new();
    }
    let p = g_date_time_format(d, c(fmt).as_ptr());
    let s = CStr::from_ptr(p).to_string_lossy().into_owned();
    g_free(p as W);
    g_date_time_unref(d);
    s
}
pub unsafe fn clipboard(s: &str) {
    let clip = gtk_clipboard_get(gdk_atom_intern_static_string(c"CLIPBOARD".as_ptr()));
    gtk_clipboard_set_text(clip, c(s).as_ptr(), -1);
}
use crate::library::*;
use std::{fs, path::PathBuf, time::Instant};
pub const NOTES: usize = 30;
pub const INSIGHTS: usize = 31;
pub const MEETINGS: usize = 32;
pub const THEME: usize = 33;
pub const NEW: usize = 34;
pub const NOTE_REC: usize = 35;
pub const NOTE_COPY: usize = 36;
pub const NOTE_DEL: usize = 37;
pub const ATTACH: usize = 38;
pub const CONFIRM_LIMIT: usize = 58;
pub const POINT: usize = 1 << 48;
pub const FILTER: usize = 85;
pub const BACK: usize = 89;
pub const UPDATES: usize = 90;
const SCRIPTS: [&str; 3] = ["Devanagari", "Latin", "Mixed"];
fn script(e: &Entry) -> Option<usize> {
    let ne = e.text.chars().any(|c| ('\u{900}'..='\u{97f}').contains(&c));
    let en = e.text.chars().any(|c| c.is_ascii_alphabetic());
    match (ne, en) {
        (true, true) => Some(2),
        (true, false) => Some(0),
        (false, true) => Some(1),
        _ => None,
    }
}
pub const METRIC: usize = 82;
pub const FULL: usize = 900;
pub const SOUND: usize = 39;
pub const DIRTY: usize = 40;
pub const NOTE_FOLDER: usize = 41;
pub const SAVE_NOTE: usize = 500;
pub const NE_RETRY: usize = 600;
pub const UNDO: usize = 700;
const PICK: usize = 1000;

unsafe fn column(b: W, g: i32, grow: bool, n: &str) -> W {
    name(pack(b, gtk_box_new(1, g), grow), n)
}
unsafe fn scroll(b: W) -> W {
    let w = pack(b, gtk_scrolled_window_new(NIL, NIL), true);
    gtk_scrolled_window_set_policy(w, 2, 1);
    let list = gtk_box_new(1, 0);
    gtk_container_add(w, list);
    list
}
unsafe fn field(b: W, s: &str, hint: &str) -> W {
    let w = pack(b, gtk_entry_new(), true);
    gtk_entry_set_width_chars(w, 10);
    gtk_entry_set_placeholder_text(w, c(hint).as_ptr());
    gtk_entry_set_text(w, c(s).as_ptr());
    w
}
unsafe fn text(w: W) -> String {
    CStr::from_ptr(gtk_entry_get_text(w))
        .to_string_lossy()
        .into_owned()
}
unsafe fn nav(b: W, s: &str, i: &str, a: usize, active: bool) -> W {
    let btn = name(
        pack(b, gtk_button_new(), false),
        if active { "current" } else { "nav" },
    );
    let r = gtk_box_new(0, 12);
    gtk_container_add(btn, r);
    pack(r, gtk_image_new_from_icon_name(c(i).as_ptr(), 1), false);
    label(r, s, "link", true);
    connect(btn, "clicked", clicked as W, a);
    btn
}
unsafe fn wrap(b: W, s: &str, n: &str, chars: i32) -> W {
    let t = label(b, s, n, false);
    gtk_label_set_max_width_chars(t, chars);
    gtk_label_set_line_wrap(t, 1);
    gtk_label_set_line_wrap_mode(t, 2);
    t
}
unsafe fn short(w: W, n: i32) {
    gtk_label_set_max_width_chars(w, n);
    gtk_label_set_ellipsize(w, 3);
}
unsafe fn stat(b: W, value: &str, caption: &str) {
    let r = row(b, 8);
    label(r, value, "count", false);
    label(r, caption, "caption", true);
}
fn stats(h: &History) -> (usize, u64, String) {
    let words: usize = h.rows.iter().map(Entry::words).sum();
    let secs: u64 = h.rows.iter().map(Entry::seconds).sum();
    let spoken: u64 = h
        .rows
        .iter()
        .filter(|x| !x.text.is_empty())
        .map(Entry::seconds)
        .sum();
    (
        words,
        secs,
        if spoken > 0 {
            (words * 60 / spoken as usize).to_string()
        } else {
            "—".into()
        },
    )
}
pub fn period(hour: u8) -> usize {
    match hour {
        5..=8 => 1,
        9..=16 => 2,
        17..=18 => 3,
        _ => 0,
    }
}
unsafe fn current_scene() -> usize {
    period(stamp(now(), "%H").parse().unwrap_or_default())
}
#[test]
fn clock_boundaries() {
    assert_eq!(
        [4, 5, 8, 9, 16, 17, 18, 19, 23].map(period),
        [0, 1, 1, 2, 2, 3, 3, 0, 0]
    );
}
#[derive(Default)]
pub struct Panel {
    pub win: W,
    pub scene: usize,
    clock: u64,
    holder: W,
    body: W,
    stack: W,
    links: Vec<(usize, W)>,
    pub tab: usize,
    pub offset: usize,
    pub clip: bool,
    pub warm: bool,
    pub escape: Option<Instant>,
    pub bindings: Bindings,
    pub pending_limit: Option<usize>,
    editing: u64,
    notice: W,
    css: W,
    root: PathBuf,
    pub page: usize,
    pub confirm: usize,
    light: bool,
    pub structured: bool,
    pub rules: Rules,
    pub import_title: Option<String>,
    pub attach: u64,
    pub metric: usize,
    pub detail: Option<u64>,
    pub filter: Option<usize>,
    last_page: usize,
    pub timer: W,
    pub last_sec: u64,
    pub selected: u64,
    pub recording_note: bool,
    editor: W,
    pub title: W,
    last: String,
    dirty: Option<Instant>,
}
impl Panel {
    pub unsafe fn new(root: &Path) -> Self {
        let css = gtk_css_provider_new();
        gtk_style_context_add_provider_for_screen(gdk_screen_get_default(), css, 600);
        let win = name(gtk_window_new(0), "app");
        gtk_window_set_title(win, c"बोली".as_ptr());
        gtk_window_set_wmclass(win, c"boli".as_ptr(), c"Boli".as_ptr());
        gtk_window_set_default_size(win, 1136, 730);
        gtk_window_set_position(win, 1);
        let logo = c(root.join("boli.png").to_str().unwrap());
        gtk_window_set_icon_from_file(win, logo.as_ptr(), NIL);
        connect(win, "delete-event", close as W, 0);
        connect(win, "key-press-event", key as W, 0);
        let holder = gtk_box_new(1, 0);
        gtk_container_add(win, holder);
        let notice = name(gtk_label_new(c"".as_ptr()), "notice");
        gtk_label_set_xalign(notice, 0.);
        short(notice, 55);
        pack(holder, notice, false);
        let ind = app_indicator_new(c"boli".as_ptr(), logo.as_ptr(), 0);
        let menu = gtk_menu_new();
        for (s, a) in [
            ("Open बोली", OPEN),
            ("Notetaker", NOTES),
            ("Settings", PANEL),
            ("Quit", QUIT),
        ] {
            let item = gtk_menu_item_new_with_label(c(s).as_ptr());
            connect(item, "activate", clicked as W, a);
            gtk_menu_shell_append(menu, item);
        }
        gtk_widget_show_all(menu);
        app_indicator_set_menu(ind, menu);
        app_indicator_set_status(ind, 1);
        gtk_widget_show_all(holder);
        let p = Self {
            scene: current_scene(),
            win,
            holder,
            notice,
            css,
            root: root.into(),
            page: OPEN,
            tab: GENERAL,
            warm: root.join("keep-ready").is_file(),
            clip: !root.join("no-copy").exists(),
            bindings: Bindings::load(root),
            structured: !root.join("verbatim").exists(),
            light: fs::read_to_string(root.join("theme")).is_ok_and(|x| x == "light"),
            rules: rules(root),
            ..Self::default()
        };
        p.style();
        p
    }
    pub unsafe fn check_clock(&mut self) -> bool {
        let minute = now() / 60000;
        if self.clock == minute {
            return false;
        }
        self.clock = minute;
        let n = current_scene();
        if n == self.scene {
            return false;
        }
        self.set_scene(n);
        true
    }
    pub unsafe fn set_scene(&mut self, n: usize) {
        self.scene = n;
        self.style();
    }
    unsafe fn style(&self) {
        let img = ["night.png", "dawn.png", "day.png", "dusk.png"][self.scene];
        let mut css =
            include_str!("style.css").replace("BANNER", &self.root.join(img).to_string_lossy());
        let keys = [
            "#212122", "#19191a", "#343436", "#2c2c2e", "#f5f3ef", "#aba9aa", "#ffc088", "#ffd4b0",
            "#ffa478", "#dd5c65", "#ffa98c", "#301a14",
        ];
        let accent = [
            [
                "#e1ded8", "#faf8f3", "#dedbd5", "#948c7f", "#dedbd2", "#151412",
            ],
            [
                "#f7c1cd", "#ffdfde", "#eca9bd", "#b07489", "#ffc6d3", "#2b1420",
            ],
            [
                "#c0dbdf", "#dcf1ee", "#a0ccce", "#50827e", "#a3cecb", "#101d24",
            ],
            [
                "#ffbc92", "#ffd0b4", "#ff916e", "#ca725d", "#ffa381", "#25110d",
            ],
        ][self.scene];
        let mut colors = [
            "#141414", "#070707", "#2b2b2b", "#1e1e1e", "#f6f5f2", "#aaa9a5", accent[0], accent[1],
            accent[2], accent[3], accent[4], accent[5],
        ];
        if self.light {
            colors[..7].copy_from_slice(
                &[
                    [
                        "#f1f0ed", "#ffffff", "#e5e4df", "#ebeae8", "#242321", "#64625e", "#5f4f3c",
                    ],
                    [
                        "#fbf0f6", "#fffbfd", "#eddee9", "#f4e6ed", "#382436", "#796176", "#913f6c",
                    ],
                    [
                        "#eaf5fc", "#faffff", "#d7eaf6", "#dceff9", "#132f48", "#4a6b82", "#006495",
                    ],
                    [
                        "#fcf1ec", "#fffcfb", "#efdfd9", "#f7e7df", "#362324", "#755b57", "#a54723",
                    ],
                ][self.scene],
            );
            css = css
                .replace("#93d5ae", "#287157")
                .replace("#ed9d99", "#b02f29");
        }
        for (k, c) in keys.into_iter().zip(colors) {
            css = css.replace(k, c);
        }
        gtk_css_provider_load_from_data(self.css, c(&css).as_ptr(), -1, NIL);
    }
    pub unsafe fn message(&self, s: &str) {
        gtk_label_set_text(self.notice, c(s).as_ptr())
    }
    unsafe fn note_text(&self) -> String {
        let mut a = [0u64; 16];
        let mut b = [0u64; 16];
        let (s, e) = (a.as_mut_ptr().cast(), b.as_mut_ptr().cast());
        gtk_text_buffer_get_bounds(self.editor, s, e);
        let p = gtk_text_buffer_get_text(self.editor, s, e, 1);
        let t = format!(
            "{}\n{}",
            text(self.title),
            CStr::from_ptr(p).to_string_lossy()
        );
        g_free(p as W);
        t
    }
    pub unsafe fn save(&mut self) -> bool {
        self.dirty = None;
        if !self.editor.is_null() {
            let t = self.note_text();
            if t != self.last {
                if atomic(&note(&self.root, self.editing), &t).is_err() {
                    self.message("Could not save this note. Copy it before closing.");
                    return false;
                }
                self.last = t;
                self.message("Saved");
            }
        }
        true
    }
    pub fn needs_save(&self) -> bool {
        self.dirty.is_some()
    }
    pub unsafe fn autosave(&mut self) {
        if self.dirty.is_some_and(|x| x.elapsed().as_millis() >= 550) {
            self.save();
        }
    }
    pub unsafe fn new_note(&mut self, t: &str) {
        if !self.save() {
            return;
        }
        let title = t.split_whitespace().take(7).collect::<Vec<_>>().join(" ");
        match create(&self.root, &format!("{title}\n{t}")) {
            Ok(id) => {
                self.editor = NIL;
                self.page = NOTES;
                self.selected = id;
                self.message("Note created")
            }
            Err(_) => self.message("Could not save note. Check disk space."),
        }
    }
    pub unsafe fn handle(&mut self, a: usize) -> bool {
        if a == DIRTY {
            self.dirty = Some(Instant::now());
            return true;
        }
        if !self.save() {
            return true;
        }
        match a {
            GENERAL | SHORTCUTS | STORAGE | RECOVERY => {
                self.pending_limit = None;
                self.tab = a;
                self.detail = None;
                self.offset = 0;
                self.message("");
            }
            OPEN | PANEL | INSIGHTS | MEETINGS | NOTES => {
                self.offset = 0;
                self.pending_limit = None;
                self.page = a;
                self.detail = None;
                self.message("")
            }
            FORMAT => {
                self.structured = !self.structured;
                if self.structured {
                    let _ = fs::remove_file(self.root.join("verbatim"));
                } else {
                    let _ = atomic(&self.root.join("verbatim"), "on");
                }
            }
            THEME => {
                self.light = !self.light;
                self.style();
                let _ = atomic(
                    &self.root.join("theme"),
                    if self.light { "light" } else { "dark" },
                );
            }
            NEW => self.new_note(""),
            NOTE_COPY if !self.editor.is_null() => {
                clipboard(self.last.split_once('\n').map(|x| x.1).unwrap_or(""));
                self.message("Note copied.");
                return true;
            }
            NOTE_DEL if self.selected != 0 => {
                if self.confirm != a {
                    self.confirm = a;
                } else {
                    self.confirm = 0;
                    if fs::remove_file(note(&self.root, self.selected)).is_ok() {
                        let _ = fs::remove_file(
                            note(&self.root, self.selected).with_extension("meeting"),
                        );
                        self.editor = NIL;
                        self.selected = 0;
                        self.message("Note deleted.")
                    } else {
                        self.message("Could not delete note.")
                    }
                }
            }
            i if i >= PICK => {
                if let Some(id) = notes(&self.root).get(i - PICK) {
                    self.editor = NIL;
                    self.selected = *id;
                    self.message("")
                }
            }
            _ => return false,
        }
        false
    }
    pub unsafe fn refresh(
        &mut self,
        h: &History,
        mode: u8,
        lang: u8,
        paste: bool,
        login: bool,
        playing: u64,
    ) {
        if !self.save() {
            return;
        }
        self.editor = NIL;
        self.title = NIL;
        self.timer = NIL;
        self.last_sec = u64::MAX;
        let pages = [
            ("Home", "view-grid-symbolic", OPEN),
            ("Notetaker", "document-edit-symbolic", NOTES),
            ("Meetings", "x-office-calendar-symbolic", MEETINGS),
            ("Insights", "utilities-system-monitor-symbolic", INSIGHTS),
            ("Settings", "emblem-system-symbolic", PANEL),
        ];
        if self.stack.is_null() {
            let b = pack(self.holder, gtk_box_new(0, 0), true);
            let side = column(b, 4, false, "rail");
            gtk_widget_set_size_request(side, 163, -1);
            let logo = name(row(side, 9), "brandbox");
            let pix = gdk_pixbuf_new_from_file_at_scale(
                c(self.root.join("boli.png").to_str().unwrap()).as_ptr(),
                46,
                46,
                1,
                NIL,
            );
            if !pix.is_null() {
                pack(logo, gtk_image_new_from_pixbuf(pix), false);
                g_object_unref(pix);
            }

            for (s, i, a) in pages {
                if a == PANEL {
                    label(side, "", "", true);
                }
                self.links.push((a, nav(side, s, i, a, self.page == a)));
            }
            self.stack = pack(b, gtk_stack_new(), true);
            gtk_stack_set_homogeneous(self.stack, 0);
            gtk_stack_set_transition_type(self.stack, 1);
            gtk_stack_set_transition_duration(self.stack, 145);
            gtk_box_reorder_child(self.holder, b, 0);
            gtk_widget_show_all(b);
        }
        for &(a, w) in &self.links {
            name(w, if self.page == a { "current" } else { "nav" });
        }
        let old = self.body;
        let next = self.page * 100 + if self.page == PANEL { self.tab } else { 0 };
        gtk_stack_set_transition_type(self.stack, if next == self.last_page { 0 } else { 1 });
        self.last_page = next;
        let main = name(gtk_box_new(1, 0), "main");
        self.body = main;
        let recording = self
            .detail
            .and_then(|id| h.rows.iter().find(|e| e.id == id))
            .filter(|_| matches!(self.page, OPEN | INSIGHTS));
        if recording.is_none() {
            self.detail = None;
        }
        let heading = if recording.is_some() {
            "Recording"
        } else if self.page == OPEN {
            "Welcome back"
        } else {
            pages.iter().find(|x| x.2 == self.page).unwrap().0
        };
        let head = name(row(main, 10), "head");
        let title = column(head, 1, true, "");
        label(title, heading, "title", false);
        if self.page == OPEN && recording.is_none() {
            label(
                title,
                ["नमस्ते", "शुभ प्रभात", "नमस्ते", "शुभ साँझ"][self.scene],
                "hand",
                false,
            );
        }
        if self.page == PANEL {
            let tabs = name(row(if mode == 0 { head } else { main }, 3), "segments");
            let failures = h.rows.iter().filter(|e| e.failed()).count();
            let recovery = if failures > 0 {
                format!("Recovery  ·  {failures}")
            } else {
                "Recovery".into()
            };
            for (s, a) in [
                ("General", GENERAL),
                ("Shortcuts", SHORTCUTS),
                ("History", STORAGE),
                (&recovery[..], RECOVERY),
            ] {
                button(tabs, s, if self.tab == a { "tabon" } else { "tab" }, a);
            }
        }
        if recording.is_some() {
            button(
                head,
                if self.page == OPEN {
                    "←  Home"
                } else {
                    "←  Insights"
                },
                "normal",
                BACK,
            );
        }
        if mode == 0 && recording.is_none() {
            if self.page == NOTES {
                button(head, "＋  New note", "normal", NEW);
            }
            if self.page == OPEN {
                button(head, "Import", "normal", IMPORT);
            }
            if self.page == MEETINGS {
                button(head, "Import meeting", "primary", IMPORT);
            }
        } else if mode != 0 {
            if mode <= 2 {
                self.timer = label(head, "00:00", "live", false);
            }
            button(head, "Cancel", "bare", CANCEL);
        }
        if mode != 0 || (recording.is_none() && matches!(self.page, OPEN | NOTES)) {
            let record = button(
                head,
                match mode {
                    0 => "●   Record",
                    3 => "Transcribing…",
                    4 => "Importing…",
                    _ => "■   Stop",
                },
                "primary",
                if self.page == NOTES && mode == 0 {
                    NOTE_REC
                } else {
                    START
                },
            );
            gtk_widget_set_sensitive(record, (mode < 3) as i32);
        }
        let l = description(lang);
        let area = pack(main, gtk_box_new(0, 22), true);
        if let Some(e) = recording {
            let card = column(area, 18, true, "paper");
            let r = row(card, 10);
            let meta = column(r, 5, true, "");
            label(
                meta,
                &stamp(e.id, "%a, %b %-e   ·   %H:%M:%S"),
                "section",
                false,
            );
            label(
                meta,
                &format!(
                    "{}   ·   {} words   ·   {}",
                    e.status,
                    e.words(),
                    fmt_time(e.seconds())
                ),
                "muted",
                false,
            );
            button(
                r,
                if playing == e.id { "Stop" } else { "Play" },
                "normal",
                PLAY,
            );
            if !e.text.is_empty() {
                button(r, "Copy", "normal", COPY);
            }
            button(r, "Retry", "primary", RETRY);
            let sc = pack(card, gtk_scrolled_window_new(NIL, NIL), true);
            gtk_scrolled_window_set_policy(sc, 2, 1);
            let view = gtk_text_view_new();
            gtk_text_view_set_editable(view, 0);
            gtk_text_view_set_wrap_mode(view, 3);
            gtk_text_view_set_pixels_below_lines(view, 6);
            gtk_container_add(sc, view);
            gtk_text_buffer_set_text(
                gtk_text_view_get_buffer(view),
                c(if e.text.is_empty() {
                    "Audio saved. Retry to create a transcript."
                } else {
                    &e.text
                })
                .as_ptr(),
                -1,
            );
        } else {
            match self.page {
                NOTES | MEETINGS => self.notetaker(area, h),
                INSIGHTS => self.insights(area, h),
                PANEL => self.settings(area, h, lang, paste, login, playing),
                _ => self.home(area, h, l, playing),
            }
        }
        gtk_container_add(self.stack, main);
        gtk_widget_show_all(main);
        gtk_stack_set_visible_child(self.stack, main);
        if !old.is_null() {
            g_timeout_add(210, retire, old);
        }
    }
    unsafe fn home(&self, area: W, h: &History, l: &str, playing: u64) {
        let left = column(area, 0, true, "left");
        let banner = column(left, 6, false, "banner");
        let key = self.bindings.hint();
        let hdr = row(banner, 9);
        label(hdr, "Hold", "headline", false);
        label(hdr, key, "keycap", false);
        label(hdr, "to speak", "headline", false);
        label(
            banner,
            &format!("Double-tap {key} for hands-free dictation."),
            "hint",
            false,
        );
        let sub = name(row(left, 10), "sub");
        label(sub, "Recent dictations", "section", true);
        let n = h.rows.len();
        let limit = h.limit();
        if n > PAGE_SIZE {
            self.pager(sub, n)
        } else {
            label(
                sub,
                &if limit == 0 {
                    n.to_string()
                } else {
                    format!("{n} of {limit}")
                },
                "muted",
                false,
            );
        }
        let list = scroll(left);
        if h.rows.is_empty() {
            let b = column(list, 8, false, "card");
            label(b, "Your history is empty", "bold", false);
            wrap(b, "Record or import audio to get started.", "muted", 44);
        }
        let mut prev = String::new();
        for (i, e) in h.rows.iter().skip(self.offset).take(PAGE_SIZE).enumerate() {
            let day = stamp(e.id, "%A, %e %B");
            if day != prev {
                if day != stamp(now(), "%A, %e %B") {
                    label(list, &day, "day", false);
                }
                prev = day;
            }
            let entry = name(row(list, 14), "item");
            let badge = label(entry, &stamp(e.id, "%-I:%M %p"), "time", false);
            gtk_widget_set_valign(badge, 1);
            gtk_widget_set_size_request(badge, 64, -1);
            let item = column(entry, 5, true, "");
            let meta = row(item, 6);
            short(
                label(
                    meta,
                    &format!("{}   ·   {}", e.status, fmt_time(e.seconds())),
                    "muted",
                    true,
                ),
                27,
            );
            let tools = pack(entry, gtk_box_new(0, 3), false);
            gtk_widget_set_valign(tools, 1);
            icon(
                tools,
                if playing == e.id {
                    "media-playback-stop-symbolic"
                } else {
                    "media-playback-start-symbolic"
                },
                "Play or stop",
                PLAY + i,
            );
            if e.failed() {
                button(tools, "Retry", "normal", RETRY + i);
            }
            if !e.text.is_empty() {
                icon(tools, "edit-copy-symbolic", "Copy transcript", COPY + i);
            }
            if self.confirm == DELETE + i {
                button(tools, "Delete?", "warn", DELETE + i);
            } else {
                let more = name(pack(tools, gtk_menu_button_new(), false), "icon");
                gtk_container_add(
                    more,
                    gtk_image_new_from_icon_name(c"view-more-symbolic".as_ptr(), 1),
                );
                gtk_widget_set_tooltip_text(more, c"More actions".as_ptr());
                let menu = gtk_menu_new();
                let add = |name: &str, n: usize| {
                    let item = gtk_menu_item_new_with_label(c(name).as_ptr());
                    connect(item, "activate", clicked as W, n + i);
                    gtk_menu_shell_append(menu, item);
                };
                if !e.text.is_empty() {
                    add("Save as note", SAVE_NOTE);
                }
                add("Retry transcription", RETRY);
                add("Retry in Nepali", NE_RETRY);
                add("Retry in English", EN_RETRY);
                if e.dir.join("raw.txt").exists() {
                    add("Copy original text", RAW);
                }
                if e.dir.join("previous.txt").exists() {
                    add("Restore previous text", UNDO);
                }
                add("Delete recording…", DELETE);
                gtk_widget_show_all(menu);
                gtk_menu_button_set_popup(more, menu);
            }
            let short: String = e.text.chars().take(400).collect();
            let t = wrap(
                item,
                if e.text.is_empty() {
                    "Audio saved"
                } else {
                    &short
                },
                if e.text.is_empty() { "saved" } else { "body" },
                32,
            );
            if short.len() < e.text.len() {
                button(row(item, 0), "Open full transcript  ↗", "bare", FULL + i);
            }
            gtk_label_set_selectable(t, 1);
        }
        let right = column(area, 18, false, "right");
        gtk_widget_set_size_request(right, 200, -1);
        let (words, secs, rate) = stats(h);
        let card = column(right, 10, false, "card");
        label(card, "At a glance", "section", false);
        if !h.rows.is_empty() {
            self.activity(card, h, true);
        }
        stat(card, &words.to_string(), "words");
        stat(card, &fmt_time(secs), "audio");
        stat(card, &rate, "words / min");
        let count = notes(&self.root).len();
        stat(
            card,
            &count.to_string(),
            if count == 1 {
                "saved note"
            } else {
                "saved notes"
            },
        );
        let r = name(row(card, 0), "cut");
        button(r, "View insights  →", "bare", INSIGHTS);
        let lang = column(right, 11, false, "card");
        label(lang, "Language", "section", false);
        combo(
            lang,
            &LANGUAGES.iter().map(|x| x.0).collect::<Vec<_>>(),
            LANGUAGES.iter().position(|x| x.0 == l).unwrap_or(0),
            CHOOSE,
        );
        let r = row(right, 0);
        button(r, "Open recordings  ↗", "bare", FOLDER);
    }
    unsafe fn notetaker(&mut self, area: W, h: &History) {
        let meetings = self.page == MEETINGS;
        let list = column(area, 12, false, "notes");
        gtk_widget_set_size_request(list, 195, -1);
        let head = row(list, 6);
        label(
            head,
            if meetings { "MEETINGS" } else { "SAVED NOTES" },
            "eyebrow",
            true,
        );
        icon(
            head,
            "folder-open-symbolic",
            "Open notes folder",
            NOTE_FOLDER,
        );
        let ids: Vec<_> = notes(&self.root)
            .into_iter()
            .enumerate()
            .filter(|(_, id)| note(&self.root, *id).with_extension("meeting").exists() == meetings)
            .collect();
        let rows = scroll(list);
        if !ids.iter().any(|(_, id)| *id == self.selected) {
            self.selected = ids.first().map(|v| v.1).unwrap_or(0)
        }
        let edit = column(area, 14, true, "paper");
        let mut content = None;
        let mut prev = String::new();
        for &(j, ref id) in &ids {
            let day = if stamp(*id, "%F") == stamp(now(), "%F") {
                "Today".into()
            } else {
                stamp(*id, "%B %Y")
            };
            if day != prev {
                label(rows, &day, "day", false);
                prev = day;
            }
            let text = fs::read_to_string(note(&self.root, *id)).ok();
            let title = text
                .as_deref()
                .and_then(|s| s.lines().next())
                .filter(|s| !s.trim().is_empty())
                .unwrap_or("Untitled note");
            let btn = name(
                pack(rows, gtk_button_new(), false),
                if *id == self.selected {
                    "current"
                } else {
                    "nav"
                },
            );
            connect(btn, "clicked", clicked as W, PICK + j);
            let v = gtk_box_new(1, 4);
            gtk_container_add(btn, v);
            short(label(v, title, "bold", false), 16);
            let count = text.as_ref().map_or(0, |s| {
                s.lines()
                    .skip(1)
                    .map(|l| l.split_whitespace().count())
                    .sum::<usize>()
            });
            label(
                v,
                &format!("{}   ·   {} words", stamp(*id, "%b %-e"), count),
                "muted",
                false,
            );
            if *id == self.selected {
                content = text;
            }
        }
        let Some(s) = content else {
            label(
                edit,
                if ids.is_empty() {
                    if meetings {
                        "Meeting transcripts"
                    } else {
                        "Your first note"
                    }
                } else {
                    "Cannot open note"
                },
                "title",
                false,
            );
            wrap(
                edit,
                &if meetings {
                    "Import a recording or video to transcribe it here. An .ics calendar file creates meeting notes you can attach recordings to.".into()
                } else {
                    format!("Hold {} or choose Record.", self.bindings.hint())
                },
                "muted",
                44,
            );
            return;
        };
        let (title, body) = s.split_once('\n').unwrap_or((&s, ""));
        let top = row(edit, 6);
        self.title = name(field(top, title, "Untitled note"), "noteTitle");
        icon(top, "edit-copy-symbolic", "Copy note", NOTE_COPY);
        if self.confirm == NOTE_DEL {
            button(top, "Delete note?", "warn", NOTE_DEL);
        } else {
            icon(top, "user-trash-symbolic", "Delete note", NOTE_DEL);
        }
        if h.rows
            .iter()
            .any(|e| e.note_id() == Some(self.selected) && e.dir.join("pending-note").exists())
        {
            let r = row(edit, 8);
            label(r, "Audio saved", "muted", true);
            button(r, "Retry transcription", "normal", NOTE_RETRY);
        }
        if meetings {
            let r = row(edit, 5);
            label(r, "Meeting transcript", "muted", true);
            button(r, "Attach recording", "normal", ATTACH);
        }
        let sc = pack(edit, gtk_scrolled_window_new(NIL, NIL), true);
        gtk_scrolled_window_set_policy(sc, 2, 1);
        let view = gtk_text_view_new();
        gtk_container_add(sc, view);
        gtk_text_view_set_wrap_mode(view, 3);
        gtk_text_view_set_pixels_below_lines(view, 6);
        self.editor = gtk_text_view_get_buffer(view);
        gtk_text_buffer_set_text(self.editor, c(body).as_ptr(), -1);
        self.editing = self.selected;
        self.last = self.note_text();
        connect(self.title, "changed", clicked as W, DIRTY);
        connect(self.editor, "changed", clicked as W, DIRTY);
    }
    unsafe fn activity(&self, card: W, h: &History, mini: bool) {
        let mut points: Vec<_> = h
            .rows
            .iter()
            .filter(|e| mini || self.filter.is_none() || script(e) == self.filter)
            .take(10)
            .map(|e| {
                let words = e.words();
                let secs = e.seconds();
                let rate = words as f64 * 60. / secs.max(1) as f64;
                let value = match if mini { 0 } else { self.metric } {
                    1 => secs as f64,
                    2 => rate,
                    _ => words as f64,
                };
                let time = stamp(e.id, "%b %-e  %H:%M");
                let caption = if mini {
                    format!("{time}   ·   {words} words")
                } else {
                    format!(
                        "{time}    ·    {words} words    ·    {}    ·    {rate:.0} wpm",
                        fmt_time(secs)
                    )
                };
                crate::graph::Point(value, caption, POINT + e.id as usize)
            })
            .collect();
        points.reverse();
        let hint = if points.is_empty() {
            "No recordings yet".into()
        } else if mini {
            format!("Words  ·  Last {}", points.len())
        } else {
            format!(
                "Last {}   ·   Select a point to open a recording",
                points.len()
            )
        };
        pack(
            card,
            crate::graph::chart(points, u8::from(!mini), self.light, self.scene, None, hint),
            false,
        );
    }
    unsafe fn insights(&self, area: W, h: &History) {
        let layout = column(area, 0, true, "");
        let v = column(scroll(layout), 18, false, "");
        let (words, secs, rate) = stats(h);
        let r = name(row(v, 20), "card");
        gtk_box_set_homogeneous(r, 1);
        for (k, x) in [
            ("Words", words.to_string()),
            ("Audio time", fmt_time(secs)),
            ("Words / min", rate),
            ("Recordings", h.rows.len().to_string()),
        ] {
            let col = column(r, 5, true, "");
            label(col, k, "muted", false);
            label(col, &x, "count", false);
        }
        let body = row(v, 16);
        let chart = column(body, 16, true, "card");
        let top = row(chart, 6);
        label(top, "Activity", "bold", true);
        for (i, name) in ["Words", "Seconds", "WPM"].iter().enumerate() {
            button(
                top,
                name,
                if i == self.metric { "tabon" } else { "tab" },
                METRIC + i,
            );
        }
        if let Some(i) = self.filter {
            button(top, &format!("{}  ×", SCRIPTS[i]), "normal", FILTER + i);
        }
        self.activity(chart, h, false);
        let side = column(body, 6, false, "card");
        gtk_widget_set_size_request(side, 213, -1);
        label(side, "Transcript scripts", "bold", false);
        let mut counts = [0usize; 3];
        for i in h.rows.iter().filter_map(script) {
            counts[i] += 1;
        }
        let points = SCRIPTS
            .iter()
            .enumerate()
            .map(|(i, n)| crate::graph::Point(counts[i] as f64, n.to_string(), FILTER + i))
            .collect();
        pack(
            side,
            crate::graph::chart(
                points,
                2,
                self.light,
                self.scene,
                self.filter,
                String::new(),
            ),
            false,
        );
        for (i, n) in SCRIPTS.iter().enumerate() {
            let btn = name(
                pack(side, gtk_button_new(), false),
                if self.filter == Some(i) {
                    "legendOn"
                } else {
                    "legend"
                },
            );
            let r = gtk_box_new(0, 8);
            gtk_container_add(btn, r);
            label(r, "●", ["peach", "iris", "pink"][i], false);
            label(r, n, "muted", true);
            label(r, &counts[i].to_string(), "bold", false);
            connect(btn, "clicked", clicked as W, FILTER + i);
            gtk_widget_set_sensitive(btn, (counts[i] > 0 || self.filter == Some(i)) as i32);
        }
        let r = name(row(v, 22), "card");
        let left = column(r, 6, true, "");
        let fail = h.rows.iter().filter(|e| e.failed()).count();
        label(
            left,
            &format!(
                "{} of {} recordings have text",
                h.rows.iter().filter(|e| !e.text.is_empty()).count(),
                h.rows.len()
            ),
            "bold",
            false,
        );
        label(
            left,
            "Select a script to filter activity. Totals include all saved recordings.",
            "muted",
            false,
        );
        if fail > 0 {
            button(r, &format!("Review {fail}  →"), "normal", RECOVERY);
        }
    }
    unsafe fn pager(&self, r: W, n: usize) {
        let a = icon(r, "go-previous-symbolic", "Newer", PREV_PAGE);
        gtk_widget_set_sensitive(a, (self.offset > 0) as i32);
        label(
            r,
            &format!(
                "{}–{} of {}",
                self.offset + 1,
                (self.offset + PAGE_SIZE).min(n),
                n
            ),
            "muted",
            false,
        );
        let a = icon(r, "go-next-symbolic", "Older", NEXT_PAGE);
        gtk_widget_set_sensitive(a, (self.offset + PAGE_SIZE < n) as i32);
    }
    unsafe fn settings(
        &self,
        area: W,
        h: &History,
        lang: u8,
        paste: bool,
        login: bool,
        playing: u64,
    ) {
        let layout = column(area, 0, true, "");
        let list = scroll(layout);
        let failures = h.rows.iter().filter(|e| e.failed()).count();
        let group = |parent: W, heading: &str, symbol: &str| {
            let card = column(parent, 0, false, "prefs");
            let hdr = name(row(card, 9), "group");
            pack(
                hdr,
                gtk_image_new_from_icon_name(c(symbol).as_ptr(), 1),
                false,
            );
            label(hdr, heading, "section", true);
            card
        };
        if self.tab == RECOVERY {
            let list = column(list, 0, false, "prefs");
            let head = name(row(list, 8), "group");
            label(head, "Failed & cancelled", "section", true);
            if failures > PAGE_SIZE {
                self.pager(head, failures)
            }
            if failures == 0 {
                pref(list, "You’re all caught up", "No recordings need recovery.");
            }
            for (i, e) in h
                .rows
                .iter()
                .enumerate()
                .filter(|(_, e)| e.failed())
                .skip(self.offset)
                .take(PAGE_SIZE)
            {
                let r = pref(
                    list,
                    &stamp(e.id, "%b %e   ·   %H:%M"),
                    &format!("{}   ·   {}", e.status, fmt_time(e.seconds())),
                );
                let act = REC_ACTION + i * 4;
                button(
                    r,
                    if playing == e.id { "Stop" } else { "Play" },
                    "normal",
                    act,
                );
                button(r, "नेपाली", "normal", act + 1);
                button(r, "English", "normal", act + 3);
                button(r, "Retry", "primary", act + 2);
            }
            return;
        }
        let cols = row(list, 18);
        let left = column(cols, 18, true, "");
        let right = column(cols, 18, false, "");
        gtk_widget_set_size_request(right, 320, -1);
        let preview = |title: &str, small: &str| {
            let art = column(right, 6, false, "scene");
            label(art, title, "headline", false);
            label(art, small, "hint", false);
        };
        match self.tab {
            SHORTCUTS => {
                let card = group(left, "Shortcuts", "input-keyboard-symbolic");
                let langs = group(
                    left,
                    "Language shortcuts",
                    "preferences-desktop-locale-symbolic",
                );
                let key = self.bindings.hint();
                preview(&format!("Hold {key}"), "Release to transcribe");
                let tips = group(right, "Hands-free", "audio-input-microphone-symbolic");
                pref(
                    tips,
                    &format!("Double-tap {key}"),
                    "Start recording without holding the key.",
                );
                pref(tips, &format!("Tap {key} once"), "Finish and transcribe.");
                pref(tips, "Press Esc twice", "Cancel and keep the audio.");
                let names: Vec<_> = TRIGGERS.iter().map(|x| x.0).collect();
                for (slot, (s, detail)) in [
                    ("Dictation", "Hold to speak or double-tap."),
                    ("Second shortcut", "Uses your speech language."),
                    ("नेपाली", "Always transcribe in Nepali."),
                    ("English", "Always transcribe in English."),
                ]
                .iter()
                .enumerate()
                {
                    let line = pref(if slot < 2 { card } else { langs }, s, detail);
                    let skip = usize::from(slot == 0);
                    combo(
                        line,
                        &names[skip..],
                        self.bindings.0[slot] - skip,
                        KEY + slot * 16 + skip,
                    );
                }
            }
            STORAGE => {
                let card = group(left, "Recording history", "document-open-recent-symbolic");
                let bytes = h.rows.iter().map(|e| e.bytes).sum::<u64>();
                preview(
                    &format!("{:.1} MB", bytes as f64 / 1e6),
                    &format!("{} saved recordings", h.rows.len()),
                );
                let folders = group(right, "Local files", "folder-symbolic");
                let lim = h.limit();
                let line = pref(
                    card,
                    "Keep recordings",
                    &format!("{} saved, including cancelled attempts.", h.rows.len()),
                );
                combo(
                    line,
                    &[
                        "Last 10",
                        "Last 25",
                        "Last 50",
                        "Last 100",
                        "Keep everything",
                    ],
                    LIMITS.iter().position(|x| *x == lim).unwrap_or(0),
                    LIMIT,
                );
                if let Some(n) = self.pending_limit {
                    let r = pref(
                        card,
                        "Delete older recordings?",
                        &format!("Only the newest {n} will be kept."),
                    );
                    button(r, "Cancel", "normal", RESTORE_LIMIT);
                    button(r, "Confirm", "warn", CONFIRM_LIMIT);
                }
                let r = pref(folders, "Recordings", "");
                button(r, "Open folder  ↗", "normal", FOLDER);
                let r = pref(folders, "Notes", "");
                button(r, "Open notes  ↗", "normal", NOTE_FOLDER);
                let r = pref(
                    card,
                    "Clear history",
                    "Deletes audio and transcripts. Saved notes are kept.",
                );
                button(
                    r,
                    if self.confirm == CLEAR {
                        "Confirm clear"
                    } else {
                        "Clear history"
                    },
                    "warn",
                    CLEAR,
                );
            }
            _ => {
                let card = group(left, "Speech", "audio-input-microphone-symbolic");
                let detail = match lang {
                    b'I' => "IndicConformer · Nepali in Devanagari",
                    b'N' => "NepTrans · Mixed Nepali and English",
                    b'S' => "Shruti · Compact Nepali recognition",
                    b'E' => "English speech in Latin script",
                    _ => "Detect English and Nepali.",
                };
                let r = pref(card, "Language", detail);
                combo(
                    r,
                    &LANGUAGES.iter().map(|x| x.0).collect::<Vec<_>>(),
                    LANGUAGES.iter().position(|x| x.1 == lang).unwrap_or(0),
                    CHOOSE,
                );
                button(
                    pref(card, "Microphone", "System default"),
                    "Sound settings  ↗",
                    "normal",
                    SOUND,
                );
                let writing = group(left, "Writing", "document-edit-symbolic");
                toggle(
                    pref(
                        writing,
                        "Auto-format text",
                        "Add punctuation, lists and paragraphs.",
                    ),
                    self.structured,
                    FORMAT,
                );
                toggle(
                    pref(writing, "Copy to clipboard", "Keep a copy after dictation."),
                    self.clip,
                    CLIP,
                );
                toggle(
                    pref(
                        writing,
                        "Paste into active app",
                        if self.clip {
                            "Insert text at the cursor."
                        } else {
                            "Turn on clipboard copying to paste."
                        },
                    ),
                    paste,
                    PASTE,
                );
                preview(
                    ["Moonlight", "Sunrise", "Daylight", "Sunset"][self.scene],
                    "Follows local time",
                );
                let appearance = group(
                    right,
                    "Appearance",
                    "preferences-desktop-wallpaper-symbolic",
                );
                let themes = name(row(appearance, 4), "segments");
                gtk_box_set_homogeneous(themes, 1);
                for (name, chosen) in [("Light", self.light), ("Dark", !self.light)] {
                    button(
                        themes,
                        name,
                        if chosen { "tabon" } else { "tab" },
                        if chosen { 0 } else { THEME },
                    );
                }
                let sys = group(right, "System", "computer-symbolic");
                toggle(pref(sys, "Launch at login", ""), login, LOGIN);
                toggle(
                    pref(
                        sys,
                        "Keep models ready",
                        if self.warm {
                            "Faster start, higher idle memory."
                        } else {
                            "Free memory after 30 seconds."
                        },
                    ),
                    self.warm,
                    WARM,
                );
                button(
                    name(row(sys, 0), "cut"),
                    "Check for updates  ↗",
                    "bare",
                    UPDATES,
                );
            }
        }
    }
}
