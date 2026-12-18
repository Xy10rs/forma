//! Exercise the shipped multi-screen app, including its saved data and real controls.
use super::*;
use crate::app_data::{AppData, decode_records};

fn named(root: &gtk::Widget, name: &str) -> gtk::Widget {
    descendants(root)
        .into_iter()
        .find(|widget| widget.widget_name() == name)
        .unwrap_or_else(|| panic!("Missing demo widget: {name}"))
}

fn object(window: &gtk::Window, project: &Project, page: usize, name: &str) -> gtk::Widget {
    let index = project.pages[page]
        .nodes
        .iter()
        .position(|node| node.name == name)
        .unwrap();
    let root = named(window.upcast_ref(), &format!("forma-page-{page}"));
    named(&root, &format!("forma-node-{index}"))
}

fn press(window: &gtk::Window, project: &Project, page: usize, name: &str) {
    object(window, project, page, name)
        .downcast::<gtk::Button>()
        .unwrap()
        .emit_clicked();
    settle();
}

fn settle() {
    let context = glib::MainContext::default();
    for _ in 0..100 {
        if !context.pending() {
            break;
        }
        context.iteration(false);
    }
}

fn saved(project: &Project, name: &str) -> serde_json::Value {
    AppData::open(&project.data_id, &project.variables, true)
        .unwrap()
        .get(name)
        .unwrap()
}

fn notes(window: &gtk::Window, project: &Project) -> gtk::TextBuffer {
    descendants(&object(window, project, 0, "Notes editor"))
        .into_iter()
        .find_map(|widget| widget.downcast::<gtk::TextView>().ok())
        .unwrap()
        .buffer()
}

pub fn run(studio: &Ui) {
    assert!(std::env::var_os("FORMA_APP_DATA_DIR").is_some());
    let project = studio_demo::create(i18n::language());
    let window = runtime::preview(&studio.app, &project, false);
    window.set_visible(false);
    settle();
    let initial_profile = project
        .variables
        .iter()
        .find(|variable| variable.name == "profile_name")
        .unwrap()
        .initial
        .clone();
    assert_eq!(decode_records(&saved(&project, "tasks")).unwrap().len(), 2);
    let input = object(&window, &project, 0, "Task input")
        .downcast::<gtk::Entry>()
        .unwrap();
    input.set_text("Ship a useful visual studio");
    press(&window, &project, 0, "Add task");
    assert!(
        input.text().is_empty(),
        "the success action clears the quick capture input"
    );
    let records = decode_records(&saved(&project, "tasks")).unwrap();
    assert_eq!(records.len(), 3);
    assert_eq!(records[2].text, "Ship a useful visual studio");
    input.set_text("Verify keyboard submit");
    input.emit_activate();
    settle();
    assert!(input.text().is_empty());
    assert_eq!(decode_records(&saved(&project, "tasks")).unwrap().len(), 4);
    // Failed record validation stops the following Clear action and leaves data intact.
    input.set_text("   ");
    press(&window, &project, 0, "Add task");
    assert_eq!(input.text(), "   ");
    assert_eq!(decode_records(&saved(&project, "tasks")).unwrap().len(), 4);

    let tabs = named(window.upcast_ref(), "forma-runtime-screens")
        .downcast::<gtk::Stack>()
        .unwrap();
    press(&window, &project, 0, "Open settings");
    assert_eq!(tabs.visible_child_name().as_deref(), Some("1"));
    let profile = object(&window, &project, 1, "Profile editor")
        .downcast::<gtk::Entry>()
        .unwrap();
    profile.set_text("Ada");
    settle();
    assert_eq!(saved(&project, "profile_name"), serde_json::json!("Ada"));
    assert_eq!(
        object(&window, &project, 0, "Profile name")
            .downcast::<gtk::Label>()
            .unwrap()
            .text(),
        "Ada"
    );
    let target = object(&window, &project, 1, "Target editor")
        .downcast::<gtk::SpinButton>()
        .unwrap();
    target.set_value(7.);
    settle();
    assert_eq!(saved(&project, "daily_target").as_f64(), Some(7.));
    assert_eq!(
        object(&window, &project, 0, "Daily target")
            .downcast::<gtk::SpinButton>()
            .unwrap()
            .value(),
        7.
    );
    assert_eq!(
        object(&window, &project, 0, "Target summary")
            .downcast::<gtk::Label>()
            .unwrap()
            .text(),
        if project.language == "ru" {
            "Полезных дел на сегодня: 7."
        } else {
            "Useful steps for today: 7."
        }
    );
    let show = object(&window, &project, 1, "Show notes")
        .downcast::<gtk::CheckButton>()
        .unwrap();
    show.set_active(false);
    settle();
    assert!(!object(&window, &project, 0, "Notes panel").get_visible());
    assert_eq!(saved(&project, "show_notes"), serde_json::json!(false));
    show.set_active(true);
    settle();
    assert!(object(&window, &project, 0, "Notes panel").get_visible());
    press(&window, &project, 1, "Back to dashboard");
    assert_eq!(tabs.visible_child_name().as_deref(), Some("0"));

    let buffer = notes(&window, &project);
    buffer.set_text("Keep the application useful without writing code.");
    settle();
    assert_eq!(
        saved(&project, "notes"),
        serde_json::json!("Keep the application useful without writing code.")
    );
    press(&window, &project, 0, "Clear note");
    assert_eq!(
        buffer.text(&buffer.start_iter(), &buffer.end_iter(), false),
        ""
    );
    assert_eq!(saved(&project, "notes"), serde_json::json!(""));
    buffer.set_text("A saved note survives preference resets.");
    settle();
    let guide = object(&window, &project, 0, "Workspace guide");
    assert!(guide.get_visible());
    press(&window, &project, 0, "Toggle guide");
    assert!(!guide.get_visible());
    press(&window, &project, 0, "Toggle guide");
    assert!(guide.get_visible());

    press(&window, &project, 0, "Open settings");
    press(&window, &project, 1, "Reset preferences");
    assert_eq!(saved(&project, "profile_name"), initial_profile);
    assert_eq!(saved(&project, "daily_target"), serde_json::json!(3));
    assert_eq!(saved(&project, "show_notes"), serde_json::json!(true));
    assert_eq!(
        saved(&project, "notes"),
        serde_json::json!("A saved note survives preference resets.")
    );
    assert_eq!(decode_records(&saved(&project, "tasks")).unwrap().len(), 4);
    let live = AppData::open(&project.data_id, &project.variables, false).unwrap();
    assert_eq!(
        decode_records(&live.get("tasks").unwrap()).unwrap().len(),
        2,
        "studio previews have a separate store from released apps"
    );
    drop(live);
    window.close();
    let reopened = runtime::preview(&studio.app, &project, false);
    reopened.set_visible(false);
    settle();
    let buffer = notes(&reopened, &project);
    assert_eq!(
        buffer.text(&buffer.start_iter(), &buffer.end_iter(), false),
        "A saved note survives preference resets."
    );
    let widgets = descendants(&object(&reopened, &project, 0, "Saved tasks"));
    assert!(
        widgets
            .iter()
            .filter_map(|widget| widget.downcast_ref::<gtk::Entry>())
            .any(|entry| entry.text() == "Ship a useful visual studio")
    );
    reopened.close();
    println!("STUDIO DEMO FEATURES OK");
}

/// Deterministic, real GTK scenes for the release screenshots.
pub fn capture(studio: &Ui, mode: &str) {
    let project = studio_demo::create(i18n::language());
    if let Some(path) = std::env::var_os("FORMA_CAPTURE_PROJECT") {
        let path = PathBuf::from(path);
        let serialized = serde_json::to_string_pretty(&project).unwrap();
        assert_eq!(Project::parse(&serialized).unwrap(), project);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(&path, format!("{serialized}\n")).unwrap();
        println!("STUDIO PROJECT {}", path.display());
    }
    studio.reset(project, None);
    studio.w.set_default_size(1600, 950);
    studio.workspace.set_visible_child_name("design");
    let page = usize::from(mode == "studio-settings");
    studio.page.set(page);
    let object = if page == 0 {
        "Add task"
    } else {
        "Profile fields"
    };
    let selected = studio.p.borrow().pages[page]
        .nodes
        .iter()
        .position(|node| node.name == object)
        .unwrap();
    studio.select(Some(selected));
    studio.refresh();
    if mode == "studio-preview" {
        let preview = runtime::preview(&studio.app, &studio.p.borrow(), false);
        preview.set_default_size(900, 930);
    } else if mode == "studio-actions" {
        studio.events_editor(0, selected);
    }
    let app = studio.app.clone();
    glib::timeout_add_local_once(Duration::from_millis(1500), move || app.quit());
}
