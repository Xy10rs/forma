//! Behavior assertions exercised by the isolated GUI release fixture.
use super::*;

pub fn capture(studio: &Ui, mode: &str) {
    if mode.starts_with("studio") {
        studio_demo_checks::capture(studio, mode);
        return;
    }
    let project = templates::create_project(
        if matches!(mode, "tasks" | "editor" | "gallery") {
            10
        } else {
            0
        },
        "en",
    );
    studio.reset(project, None);
    studio.select(Some(3));
    studio.fit_graph();
    if mode == "gallery" {
        studio.gallery(false);
    }
    if mode == "tasks" {
        assert!(std::env::var_os("FORMA_APP_DATA_DIR").is_some());
        let preview = runtime::preview(&studio.app, &studio.p.borrow(), false);
        preview.set_default_size(760, 640);
        let widgets = descendants(preview.upcast_ref());
        let input = widgets
            .iter()
            .find(|w| w.widget_name() == "forma-record-input-0-2")
            .unwrap()
            .clone()
            .downcast::<gtk::Entry>()
            .unwrap();
        let add = widgets
            .iter()
            .find(|w| w.widget_name() == "forma-record-add-0-2")
            .unwrap()
            .clone()
            .downcast::<gtk::Button>()
            .unwrap();
        for text in [
            "Sketch the app interface",
            "Connect the behavior blocks",
            "Build and share the application",
        ] {
            input.set_text(text);
            add.emit_clicked();
        }
        let widgets = descendants(preview.upcast_ref());
        if let Some(check) = widgets
            .iter()
            .find_map(|w| w.downcast_ref::<gtk::CheckButton>())
        {
            check.set_active(true);
        }
    }
    if mode == "preview" {
        let preview = runtime::preview(&studio.app, &studio.p.borrow(), false);
        preview.set_default_size(640, 640);
        let widgets = descendants(preview.upcast_ref());
        if let Some(editor) = widgets
            .iter()
            .find_map(|w| w.downcast_ref::<gtk::TextView>())
        {
            editor
                .buffer()
                .set_text("  Build something useful with Forma.  ");
        }
        if let Some(send) = widgets
            .iter()
            .filter_map(|w| w.downcast_ref::<gtk::Button>())
            .find(|b| b.label().as_deref() == Some(tr("Send")))
        {
            send.emit_clicked();
        }
    }
    let app = studio.app.clone();
    glib::timeout_add_local_once(Duration::from_millis(1200), move || app.quit());
}

pub fn export_page() -> Page {
    let mut page = Page {
        name: "Workflow export check".into(),
        layout_mode: 1,
        ..Default::default()
    };
    let start = page.add(0, 24., 24., "21");
    let math = page.add(14, 256., 24., "Double");
    page.nodes[math].config.operation = "multiply".into();
    page.nodes[math].config.number = 2.;
    let format = page.add(13, 488., 24., "Workflow: {value}");
    let output = page.add(2, 720., 24., "Waiting");
    page.connect(start, math).unwrap();
    page.connect(math, format).unwrap();
    page.connect(format, output).unwrap();
    let slider = page.add(18, 24., 160., "Exported slider");
    page.nodes[slider].config.number = 25.;
    let progress = page.add(20, 256., 160., "Exported progress");
    page.connect(slider, progress).unwrap();
    page
}

pub fn run(studio: &Ui) {
    let mut project = Project::new_in(1, false, "en");
    let page = &mut project.pages[0];
    page.layout_mode = 1;
    let increment = page.add(1, 20., 20., "Increment");
    let reset = page.add(1, 20., 130., "reset");
    let counter = page.add(16, 260., 20., "Counter");
    let count_label = page.add(2, 500., 20., "waiting-counter");
    page.connect(increment, counter).unwrap();
    page.connect(reset, counter).unwrap();
    page.connect(counter, count_label).unwrap();
    let slider = page.add(18, 20., 240., "Slider");
    page.nodes[slider].config.number = 25.;
    let progress = page.add(20, 260., 240., "Progress");
    page.connect(slider, progress).unwrap();
    let dropdown = page.add(19, 20., 350., "Choice");
    page.nodes[dropdown].config.options = vec!["Alpha".into(), "Beta".into()];
    let choice_label = page.add(2, 260., 350., "waiting-choice");
    page.connect(dropdown, choice_label).unwrap();
    let multiline = page.add(21, 20., 460., "Input");
    let transform = page.add(12, 260., 460., "Uppercase");
    page.nodes[transform].config.operation = "uppercase".into();
    let text_label = page.add(2, 500., 460., "waiting-text");
    page.connect(multiline, transform).unwrap();
    page.connect(transform, text_label).unwrap();
    let json = page.add(9, 20., 570., "JSON");
    let pointer = page.add(22, 260., 570., "/name");
    let json_label = page.add(2, 500., 570., "waiting-json");
    page.connect(json, pointer).unwrap();
    page.connect(pointer, json_label).unwrap();
    let list_input = page.add(9, 20., 680., "Item");
    let list = page.add(23, 260., 680., "List");
    page.nodes[list].config.max_items = 2;
    page.connect(list_input, list).unwrap();
    let delayed_input = page.add(9, 20., 790., "Deferred");
    let delay = page.add(17, 260., 790., "Wait");
    page.nodes[delay].config.delay_ms = 25;
    let delayed_label = page.add(2, 500., 790., "waiting-delay");
    page.connect(delayed_input, delay).unwrap();
    page.connect(delay, delayed_label).unwrap();
    let events = Rc::new(RefCell::new(Vec::<(usize, String, String)>::new()));
    let observed = events.clone();
    let preview = runtime::preview_with_trace(
        &studio.app,
        &project,
        false,
        Some(Rc::new(move |_, node, stage, value| {
            observed
                .borrow_mut()
                .push((node, stage.into(), value.into()));
        })),
    );
    let widgets = descendants(preview.upcast_ref());
    let widget = |index: usize| {
        widgets
            .iter()
            .find(|w| w.widget_name() == format!("forma-node-{index}"))
            .unwrap()
            .clone()
    };
    let text = |index| {
        widget(index)
            .downcast::<gtk::Label>()
            .unwrap()
            .text()
            .to_string()
    };
    assert_eq!(
        text(choice_label),
        "Alpha",
        "dropdown initializes its connections"
    );
    let bar = widget(progress).downcast::<gtk::ProgressBar>().unwrap();
    assert!(
        (bar.fraction() - 0.25).abs() < 0.0001,
        "slider initializes before any clicks"
    );
    for _ in 0..3 {
        widget(increment)
            .downcast::<gtk::Button>()
            .unwrap()
            .emit_clicked();
    }
    assert_eq!(text(count_label), "3");
    widget(reset)
        .downcast::<gtk::Button>()
        .unwrap()
        .emit_clicked();
    assert_eq!(text(count_label), "0");
    widget(slider)
        .downcast::<gtk::Scale>()
        .unwrap()
        .set_value(72.);
    assert!((bar.fraction() - 0.72).abs() < 0.0001);
    widget(dropdown)
        .downcast::<gtk::DropDown>()
        .unwrap()
        .set_selected(1);
    assert_eq!(text(choice_label), "Beta");
    let controls = descendants(&widget(multiline));
    controls
        .iter()
        .find_map(|w| w.downcast_ref::<gtk::TextView>())
        .unwrap()
        .buffer()
        .set_text("hello\nмир");
    controls
        .iter()
        .find_map(|w| w.downcast_ref::<gtk::Button>())
        .unwrap()
        .emit_clicked();
    assert_eq!(text(text_label), "HELLO\nМИР");
    let entry = widget(json).downcast::<gtk::Entry>().unwrap();
    entry.set_text("{\"name\":\"Ada\"}");
    entry.emit_activate();
    assert_eq!(text(json_label), "Ada");
    let entry = widget(list_input).downcast::<gtk::Entry>().unwrap();
    for value in ["one", "two", "three"] {
        entry.set_text(value);
        entry.emit_activate();
    }
    let list_widgets = descendants(&widget(list));
    let rows = list_widgets
        .iter()
        .find_map(|w| w.downcast_ref::<gtk::ListBox>())
        .unwrap();
    assert_eq!(
        descendants(rows.upcast_ref())
            .iter()
            .filter(|w| w.is::<gtk::ListBoxRow>())
            .count(),
        2
    );
    assert!(
        descendants(rows.upcast_ref())
            .iter()
            .filter_map(|w| w.downcast_ref::<gtk::Label>())
            .all(|l| l.text() != "one")
    );
    entry.set_text(" clear ");
    entry.emit_activate();
    assert!(rows.first_child().is_none());
    entry.set_text("again");
    entry.emit_activate();
    list_widgets
        .iter()
        .find_map(|w| w.downcast_ref::<gtk::Button>())
        .unwrap()
        .emit_clicked();
    assert!(rows.first_child().is_none());
    let entry = widget(delayed_input).downcast::<gtk::Entry>().unwrap();
    entry.set_text("later");
    entry.emit_activate();
    assert_eq!(
        text(delayed_label),
        "waiting-delay",
        "delay must not execute synchronously"
    );
    let started = std::time::Instant::now();
    while text(delayed_label) != "later" {
        while glib::MainContext::default().pending() {
            glib::MainContext::default().iteration(false);
        }
        assert!(
            started.elapsed() < Duration::from_secs(3),
            "delayed event did not arrive"
        );
        std::thread::sleep(Duration::from_millis(3));
    }
    assert!(
        events
            .borrow()
            .iter()
            .any(|(node, stage, value)| *node == transform
                && stage == "result"
                && value == "HELLO\nМИР")
    );
    assert!(
        events
            .borrow()
            .iter()
            .any(|(node, stage, _)| *node == delay && stage == "waiting")
    );
    preview.close();
    // Source widgets retained by this test must not emit after their window closes.
    let before = events.borrow().len();
    widget(increment)
        .downcast::<gtk::Button>()
        .unwrap()
        .emit_clicked();
    assert_eq!(events.borrow().len(), before);

    let original = studio.p.borrow().clone();
    let mut editable = Project::new(1, false);
    editable.pages[0] = templates::create(2, i18n::language());
    studio.reset(editable, None);
    studio.select(Some(2));
    studio.copy_blocks(false);
    let before = studio.p.borrow().pages[0].nodes.len();
    studio.zoom(1.);
    let selected = studio.p.borrow().pages[0].nodes[2].clone();
    studio.start(selected.x + 24., selected.y + 30.);
    studio.motion(16., 24.);
    studio.paste_blocks();
    studio.motion(100., 200.);
    assert_eq!(studio.p.borrow().pages[0].nodes.len(), before + 1);
    assert!(
        studio.drag.borrow().is_none(),
        "paste must end the old drag snapshot"
    );
    studio.history(false);
    assert_eq!(studio.p.borrow().pages[0].nodes.len(), before);
    studio.arrange_graph();
    assert!(studio.valid_snapshot());
    studio.duplicate_page();
    assert_eq!(studio.p.borrow().pages.len(), 2);

    let gallery = studio.gallery(true);
    let controls = descendants(gallery.upcast_ref());
    let search = controls
        .iter()
        .find_map(|w| w.downcast_ref::<gtk::SearchEntry>())
        .unwrap();
    let create = controls
        .iter()
        .find(|w| w.widget_name() == "create-template")
        .unwrap()
        .clone()
        .downcast::<gtk::Button>()
        .unwrap();
    search.set_text("zzzz-no-template-matches");
    search.emit_by_name::<()>("search-changed", &[]);
    assert!(!create.is_sensitive());
    create.emit_clicked();
    assert_eq!(studio.p.borrow().pages.len(), 2);
    search.set_text(templates::catalog(i18n::language())[2].title);
    search.emit_by_name::<()>("search-changed", &[]);
    assert!(create.is_sensitive());
    create.emit_clicked();
    assert_eq!(studio.p.borrow().pages.len(), 3);
    assert_eq!(
        studio.p.borrow().pages[2].name,
        templates::catalog(i18n::language())[2].title
    );
    assert_eq!(
        studio.p.borrow().pages[2].nodes.len(),
        templates::create(2, i18n::language()).nodes.len()
    );
    assert!(studio.valid_snapshot());

    let mut imported = Project::new(1, false);
    let dropdown = imported.pages[0].add(19, 24., 24., "Large imported options");
    imported.pages[0].nodes[dropdown].config.options = (0..150)
        .map(|i| format!("{i}: {}", "x".repeat(600)))
        .collect();
    studio.reset(imported, None);
    studio.select(Some(dropdown));
    let controls = descendants(studio.props.upcast_ref());
    let editor = controls
        .iter()
        .find_map(|w| w.downcast_ref::<gtk::TextView>())
        .unwrap();
    let buffer = editor.buffer();
    buffer.insert(&mut buffer.end_iter(), "\nAdded option");
    assert_eq!(
        studio.p.borrow().pages[0].nodes[dropdown]
            .config
            .options
            .len(),
        151
    );
    assert!(studio.p.borrow().pages[0].nodes[dropdown].config.options[0].len() > 600);
    studio.reset(original, None);
    println!("WORKFLOW FEATURES OK");
}
