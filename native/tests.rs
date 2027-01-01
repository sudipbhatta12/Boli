//! Uses a separate work directory and a test-only microphone fixture.
use super::*;
fn pump(ms: u64) {
    let t = Instant::now();
    unsafe {
        while t.elapsed().as_millis() < ms as u128 {
            while gtk_events_pending() != 0 {
                gtk_main_iteration_do(0);
            }
            std::thread::sleep(Duration::from_millis(4));
        }
    }
}
extern "C" {
    fn gtk_events_pending() -> i32;
    fn gtk_main_iteration_do(a: i32) -> i32;
    fn gtk_window_get_size(w: W, x: *mut i32, y: *mut i32);
}
unsafe fn shot(w: W, path: &str) {
    pump(430);
    let (mut x, mut y) = (0, 0);
    gtk_window_get_size(w, &mut x, &mut y);
    let p = gdk_pixbuf_get_from_window(gtk_widget_get_window(w), 0, 0, x, y);
    assert!(!p.is_null());
    assert_eq!(
        gdk_pixbuf_save(p, c(path).as_ptr(), c"png".as_ptr(), NIL, NIL),
        1
    );
    g_object_unref(p);
}
#[test]
fn desktop_test() {
    let root = env::current_exe().unwrap().parent().unwrap().to_owned();
    assert!(root.ends_with("sandbox-test"));
    let dir = root.join("history");
    let history = History::load(dir).unwrap();
    let server = UnixListener::bind(format!("sandbox-test/test-{}.sock", now())).unwrap();
    server.set_nonblocking(true).unwrap();
    env::set_var("GDK_BACKEND", "x11");
    env::set_var("PATH", format!("{}:/usr/bin:/bin", root.display()));
    unsafe {
        gtk_init(NIL, NIL);
        let panel = Panel::new(&root);
        let bubble = overlay::new();
        let rt = Runtime::new(root.clone());
        let mut app = App {
            root,
            history,
            rt,
            panel,
            bubble,
            keys: Keys::dummy(),
            server,
            mic: None,
            file: None,
            play: None,
            audio: Audio::new(false),
            mode: 0,
            lang: b'A',
            paste: false,
            manual: true,
            locked: false,
            job: 0,
            idx: 0,
            level: 0.,
            ended: Instant::now(),
            started: Instant::now(),
            paste_at: None,
            last_tick: Instant::now(),
            last_lock: Instant::now(),
            confirm_time: Instant::now(),
        };
        app.panel.warm = false;
        app.start(1, false);
        pump(120);
        app.tick();
        for i in 0..13 {
            overlay::pulse(bubble, 0.45 + 0.35 * (i as f64 * 1.2).sin())
        }
        shot(bubble, "hold.png");
        app.escape();
        assert_eq!(app.mode, 1);
        pump(120);
        app.escape();
        assert_eq!(app.history.rows[0].status, "Cancelled");
        assert!(app.history.rows[0].text.is_empty());
        let data = fs::read("en.pcm").unwrap();
        let mut file = app.history.create(&data).unwrap();
        file.flush().unwrap();
        app.history.rows[0].status("Cancelled");
        app.retry(0);
        let mut i = 0;
        while app.mode == 3 && i < 1200 {
            app.tick();
            pump(50);
            i += 1
        }
        eprintln!(
            "Recovered: {:?} {:?}",
            app.history.rows[0].text, app.history.rows[0].status
        );
        assert!(app.history.rows[0].text.contains("Americans"));
        app.start(2, false);
        let t = Instant::now();
        while t.elapsed().as_secs_f32() < 4.0 {
            app.tick();
            pump(14)
        }
        shot(bubble, "locked.png");
        app.end("");
        i = 0;
        while app.mode == 3 && i < 1200 {
            app.tick();
            pump(50);
            i += 1
        }
        eprintln!(
            "Nepali: {:?} {:?}",
            app.history.rows[0].text, app.history.rows[0].status
        );
        assert!(app.history.rows[0]
            .text
            .chars()
            .any(|x| ('\u{0900}'..='\u{097f}').contains(&x)));
        app.action(OPEN);
        shot(app.panel.win, "panel.png");
        let id = app.history.rows[1].id;
        app.action(POINT + id as usize);
        assert_eq!(app.panel.detail, Some(id));
        app.action(PLAY);
        assert_eq!(app.play.as_ref().unwrap().0, id);
        app.action(PLAY);
        app.action(BACK);
        assert_eq!(app.panel.detail, None);
        app.action(INSIGHTS);
        app.action(FILTER + 1);
        assert_eq!(app.panel.filter, Some(1));
        app.action(FILTER + 1);
        assert_eq!(app.panel.filter, None);
        app.action(PANEL);
        shot(app.panel.win, "integration-settings.png");
        app.action(OPEN);
        app.action(PLAY);
        assert!(app.play.is_some());
        app.action(PLAY);
        assert!(app.play.is_none());
        let before = app.history.rows[0].text.clone();
        app.history.rows[0].save("replacement", "Test").unwrap();
        app.action(UNDO);
        assert_eq!(before, app.history.rows[0].text);
        app.action(DELETE);
        app.action(DELETE);
        assert_eq!(app.history.rows.len(), 2);
        app.action(CLEAR);
        app.action(CLEAR);
        assert_eq!(app.history.rows.len(), 0);
        let original = app.root.join("sample audio.wav");
        let ok = Command::new("ffmpeg")
            .args([
                "-loglevel",
                "error",
                "-y",
                "-f",
                "s16le",
                "-ar",
                "16000",
                "-ac",
                "1",
                "-i",
                "ne.pcm",
            ])
            .arg(&original)
            .status()
            .unwrap();
        assert!(ok.success());
        let size = original.metadata().unwrap().len();
        app.lang = b'I';
        app.import_file(&original).unwrap();
        assert_eq!(app.mode, 4);
        for _ in 0..2400 {
            app.tick();
            pump(25);
            if app.mode == 0 {
                break;
            }
        }
        assert_eq!(app.mode, 0);
        assert_eq!(app.history.rows.len(), 1);
        assert!(app.history.rows[0].status.contains("Indic"));
        assert!(app.history.rows[0].text.contains("सेना"));
        assert_eq!(size, original.metadata().unwrap().len());
        app.import_file(&original).unwrap();
        app.action(CANCEL);
        assert_eq!(app.history.rows.len(), 1);
        assert!(!app.root.join("import.pending").exists());
        app.action(CLEAR);
        app.action(CLEAR);
        app.action(NOTES);
        pump(120);
        app.action(NOTE_REC);
        for _ in 0..45 {
            app.tick();
            pump(12);
        }
        app.end("Cancelled");
        let id = app.history.rows[0].note_id().unwrap();
        assert_eq!(id, app.panel.selected);
        assert!(library::note(&app.root, id).exists());
        app.action(NOTE_RETRY);
        for _ in 0..2000 {
            app.tick();
            pump(15);
            if app.mode == 0 {
                break;
            }
        }
        assert_eq!(app.mode, 0);
        assert_eq!(app.panel.page, NOTES);
        assert!(fs::read_to_string(library::note(&app.root, id))
            .unwrap()
            .contains("सेना"));
        assert!(!app.history.rows[0].dir.join("pending-note").exists());
        app.action(NOTE_DEL);
        app.action(NOTE_DEL);
        app.action(CLEAR);
        app.action(CLEAR);
        app.action(MEETINGS);
        let schedule = app.root.join("demo.ics");
        fs::write(
            &schedule,
            "BEGIN:VEVENT\r\nSUMMARY:Team sync\r\nDTSTART:20270102T110000Z\r\nEND:VEVENT",
        )
        .unwrap();
        app.import_file(&schedule).unwrap();
        let meeting = app.panel.selected;
        assert_ne!(meeting, 0);
        app.panel.attach = meeting;
        let path = app.root.join("sample-video.mkv");
        assert!(Command::new("ffmpeg")
            .args([
                "-y",
                "-loglevel",
                "error",
                "-f",
                "lavfi",
                "-i",
                "color=black:s=64x64:r=1",
                "-i"
            ])
            .arg(&original)
            .args(["-shortest", "-c:v", "ffv1", "-c:a", "pcm_s16le"])
            .arg(&path)
            .status()
            .unwrap()
            .success());
        app.import_file(&path).unwrap();
        for _ in 0..2400 {
            app.tick();
            pump(20);
            if app.mode == 0 {
                break;
            }
        }
        assert_eq!(app.panel.page, MEETINGS);
        assert_eq!(app.panel.selected, meeting);
        let saved = fs::read_to_string(library::note(&app.root, meeting)).unwrap();
        assert!(saved.contains("Team sync") && saved.contains("सेना"));
        shot(app.panel.win, "video.png");
        app.action(NOTE_DEL);
        app.action(NOTE_DEL);
        app.action(CLEAR);
        app.action(CLEAR);
        app.action(CLOSE);
        app.rt.cancel();
        // Exercise keyboard delivery only inside an explicitly isolated X server.
        if env::var_os("BOLI_TEST_PASTE").is_some() {
            assert!(env::var_os("WAYLAND_DISPLAY").is_none());
            assert_ne!(env::var("DISPLAY").unwrap(), ":0");
            assert!(app.root.join("ydotool").is_file());
            let pad = gtk_window_new(0);
            gtk_window_set_title(pad, c"Boli paste test".as_ptr());
            let entry = gtk_entry_new();
            gtk_container_add(pad, entry);
            gtk_widget_show_all(pad);
            gtk_window_present(pad);
            gtk_widget_grab_focus(entry);
            pump(180);
            assert!(Command::new("xdotool")
                .args(["search", "--name", "Boli paste test", "windowfocus"])
                .status()
                .unwrap()
                .success());
            pump(100);
            app.paste = true;
            app.manual = false;
            app.panel.clip = true;
            let _ = app.history.create(&[1; 1280]).unwrap();
            app.mode = 3;
            app.started = Instant::now();
            app.idx = 0;
            app.answer(runtime::Answer {
                id: app.job,
                engine: "English".into(),
                text: "Which one is better?".into(),
                complete: true,
                failed: false,
            });
            for _ in 0..80 {
                app.tick();
                pump(12);
                if !std::ffi::CStr::from_ptr(gtk_entry_get_text(entry))
                    .to_bytes()
                    .is_empty()
                {
                    break;
                }
            }
            assert_eq!(
                std::ffi::CStr::from_ptr(gtk_entry_get_text(entry)).to_bytes(),
                b"Which one is better?"
            );
            eprintln!(
                "Paste delivery {:?} after recognition",
                app.started.elapsed()
            );
            gtk_widget_destroy(pad);
            app.history.remove(0).unwrap();
        }
    }
}
#[test]
fn dashboard_test() {
    let dir = std::env::temp_dir().join(format!("tiny-ui-{}", now()));
    fs::create_dir(&dir).unwrap();
    let root = env::current_exe().unwrap().parent().unwrap().to_owned();
    assert!(root.ends_with("sandbox-test"));
    for f in ["boli.png", "dusk.png", "day.png", "dawn.png", "night.png"] {
        fs::copy(root.join(f), dir.join(f)).unwrap();
    }
    let mut h = History::load(dir.join("history")).unwrap();
    for (s,t,n) in [
        ("English","I’ve put the sketches and the photographs in a shared folder.",6),
        ("नेपाली","आजको मौसम सफा छ।",3),
        ("English","Please send the final agenda to the team before we leave for the village tomorrow morning.",9),
        ("नेपाली","हामी शनिबार बिहानै पोखरा जानेछौँ।",4),
        ("English","Let’s ask the community library about hosting the workshop next month.",7),
        ("नेपाली","भोलि भेटौँला।",2),
        ("Cancelled","",7),("English","Let’s move the recording session to Friday morning. I’ll send the updated schedule after lunch.",12),("नेपाली","आज हामी काठमाडौंमा भएको बैठकका मुख्य बुँदाहरूबारे छलफल गर्छौँ।",8),("नेपाली + English","भोलिको meeting बिहान दस बजे सुरु हुन्छ। Please send me the notes.",9)]{h.create(&vec![0;32000*n]).unwrap();h.rows[0].save(t,s).unwrap();}
    for (i, e) in h.rows.iter_mut().enumerate() {
        e.id -= i as u64 * 540000;
    }
    env::set_var("GDK_BACKEND", "x11");
    unsafe {
        gtk_init(NIL, NIL);
        let mut p = Panel::new(&dir);
        p.refresh(&h, 0, b'A', true, true, 0);
        gtk_window_present(p.win);
        shot(p.win, "preview.png");
        for (i, scene) in ["night", "dawn", "day", "dusk"].iter().enumerate() {
            p.set_scene(i);
            p.refresh(&h, 0, b'A', true, true, 0);
            shot(p.win, &format!("{scene}.png"));
        }
        p.set_scene(0);
        library::create(
            &dir,
            "Workshop outline\nPlan a one-hour introduction to field recording.",
        )
        .unwrap();
        library::create(&dir, "किताबको सूची\nकविता, कथा र संस्मरण।").unwrap();
        let id=library::create(&dir,"Field recording · Pokhara\nFriday, 10 am\n\nWe’ll meet at the library before the walk to the lake. The first group will record the sound of the boats. The second group will interview the boat builders.\n\nकामको बाँडफाँट\n\n१. माया र दीपकले रेकर्डर जाँच गर्नेछन्।\n२. सुमनले अन्तर्वार्ताका प्रश्न तयार गर्नेछन्।\n३. हामी साँझ पाँच बजे फेरि भेट्नेछौँ।").unwrap();
        fs::write(
            library::note(&dir, id).with_extension("meeting"),
            "recording",
        )
        .unwrap();
        p.new_note("आजको बैठकमा हामीले गाउँका पुराना कथाहरू रेकर्ड गर्ने योजना बनायौँ। पहिलो चरणमा तीन पुस्ताका मानिसहरूसँग कुराकानी गर्नेछौँ।\n\nअब के गर्ने?\n\n१. अन्तर्वार्ताका लागि समय मिलाउने।\n२. रेकर्ड गर्नुअघि अनुमति लिने।\n३. प्रत्येक कथाको छोटो परिचय लेख्ने।\n\nअर्को बैठक शुक्रबार बिहान दस बजे हुनेछ।");
        p.refresh(&h, 0, b'A', true, true, 0);
        gtk_entry_set_text(p.title, c"बैठकका मुख्य बुँदा".as_ptr());
        assert!(p.save());
        assert!(fs::read_to_string(library::note(&dir, p.selected))
            .unwrap()
            .starts_with("बैठक"));
        for (a, file) in [
            (NOTES, "notes"),
            (INSIGHTS, "insights"),
            (MEETINGS, "meetings"),
            (PANEL, "settings"),
            (SHORTCUTS, "shortcuts"),
            (STORAGE, "storage"),
            (RECOVERY, "recovery"),
            (OPEN, "home"),
            (THEME, "light"),
            (PANEL, "recovery-light"),
            (GENERAL, "settings-light"),
            (NOTES, "notes-light"),
            (MEETINGS, "meetings-light"),
            (INSIGHTS, "insights-light"),
        ] {
            p.handle(a);
            if a == THEME {
                p.set_scene(2);
            }
            p.refresh(&h, 0, b'A', true, true, 0);
            shot(p.win, &format!("{file}.png"));
        }
        p.filter = Some(0);
        p.refresh(&h, 0, b'A', true, true, 0);
        shot(p.win, "script.png");
        p.detail = Some(h.rows[0].id);
        p.refresh(&h, 0, b'A', true, true, 0);
        shot(p.win, "recording.png");
        p.handle(OPEN);
        for (i, scene) in ["night", "dawn", "day", "dusk"].iter().enumerate() {
            p.set_scene(i);
            p.refresh(&h, 0, b'A', true, true, 0);
            shot(p.win, &format!("{scene}-light.png"));
        }
        p.handle(NOTES);
        p.refresh(&h, 0, b'A', true, true, 0);
        p.handle(NOTE_DEL);
        p.handle(NOTE_DEL);
        assert_eq!(library::notes(&dir).len(), 3);
        gtk_widget_destroy(p.win);
    }
    fs::remove_dir_all(dir).unwrap();
}
