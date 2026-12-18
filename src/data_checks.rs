//! End-to-end data checks run only by the isolated GTK release fixture.
use super::*;
use app_data::{AppData, ValueKind, Variable, decode_records, encode_records, new_record};
use serde_json::{Value, json};
use std::cell::Cell;

fn named(root: &impl IsA<gtk::Widget>, name: &str) -> gtk::Widget {
    descendants(root.as_ref())
        .into_iter()
        .find(|widget| widget.widget_name() == name)
        .unwrap_or_else(|| panic!("missing runtime widget {name}"))
}
fn input(window: &gtk::Window, name: &str) -> gtk::Entry {
    named(window, name).downcast().unwrap()
}
fn button_named(window: &gtk::Window, name: &str) -> gtk::Button {
    named(window, name).downcast().unwrap()
}
fn node_widget(window: &gtk::Window, page: usize, node: usize) -> gtk::Widget {
    let area = named(window, &format!("forma-page-{page}"));
    named(&area, &format!("forma-node-{node}"))
}
fn node_label(window: &gtk::Window, page: usize, node: usize) -> String {
    node_widget(window, page, node)
        .downcast::<gtk::Label>()
        .unwrap()
        .text()
        .to_string()
}
fn variable(name: &str, kind: ValueKind, initial: Value, persistent: bool) -> Variable {
    Variable {
        name: name.into(),
        kind,
        initial,
        persistent,
    }
}
fn records_project() -> Project {
    let mut project = Project::new(1, false);
    project.name = "Persistent records check".into();
    project
        .variables
        .push(variable("tasks", ValueKind::List, json!([]), true));
    project.pages[0].layout_mode = 1;
    let list = project.pages[0].add(28, 24., 24., "Tasks");
    project.pages[0].nodes[list].config.variable = "tasks".into();
    project
}
fn saved_records(project: &Project, preview: bool) -> Vec<app_data::Record> {
    let data = AppData::open(&project.data_id, &project.variables, preview).unwrap();
    decode_records(&data.get("tasks").unwrap()).unwrap()
}
fn add_record(window: &gtk::Window, text: &str) {
    input(window, "forma-record-input-0-0").set_text(text);
    button_named(window, "forma-record-add-0-0").emit_clicked();
}
fn visible_record_rows(window: &gtk::Window) -> usize {
    descendants(&named(window, "forma-record-rows-0-0"))
        .iter()
        .filter(|widget| widget.is::<gtk::Entry>() && widget.widget_name().ends_with("-text"))
        .count()
}

fn verify_records(studio: &Ui) {
    let project = records_project();
    let window = runtime::preview(&studio.app, &project, false);
    add_record(&window, "First task");
    add_record(&window, "Second task");
    let records = saved_records(&project, true);
    assert_eq!(records.len(), 2);
    let first = records[0].id.clone();
    let second = records[1].id.clone();
    input(&window, &format!("forma-record-0-0-{first}-text")).set_text("Renamed task ✓");
    button_named(&window, &format!("forma-record-0-0-{first}-save")).emit_clicked();
    named(&window, &format!("forma-record-0-0-{first}-done"))
        .downcast::<gtk::CheckButton>()
        .unwrap()
        .set_active(true);
    let filter = named(&window, "forma-record-filter-0-0")
        .downcast::<gtk::DropDown>()
        .unwrap();
    filter.set_selected(1);
    assert_eq!(visible_record_rows(&window), 1);
    assert!(input(&window, &format!("forma-record-0-0-{second}-text")).text() == "Second task");
    filter.set_selected(2);
    assert_eq!(visible_record_rows(&window), 1);
    assert_eq!(
        input(&window, &format!("forma-record-0-0-{first}-text")).text(),
        "Renamed task ✓"
    );
    filter.set_selected(0);
    button_named(&window, &format!("forma-record-0-0-{second}-delete")).emit_clicked();
    assert_eq!(visible_record_rows(&window), 1);
    let records = saved_records(&project, true);
    assert_eq!(records.len(), 1);
    assert_eq!(records[0].text, "Renamed task ✓");
    assert!(records[0].done);
    let held_input = input(&window, "forma-record-input-0-0");
    let held_add = button_named(&window, "forma-record-add-0-0");
    window.close();
    held_input.set_text("must not save after close");
    held_add.emit_clicked();
    assert_eq!(saved_records(&project, true), records);

    let reopened = runtime::preview(&studio.app, &project, false);
    assert_eq!(
        input(&reopened, &format!("forma-record-0-0-{first}-text")).text(),
        "Renamed task ✓"
    );
    assert!(
        named(&reopened, &format!("forma-record-0-0-{first}-done"))
            .downcast::<gtk::CheckButton>()
            .unwrap()
            .is_active()
    );
    assert_eq!(
        named(&reopened, "forma-record-filter-0-0")
            .downcast::<gtk::DropDown>()
            .unwrap()
            .selected(),
        0
    );
    reopened.close();

    let live = runtime::preview(&studio.app, &project, true);
    assert_eq!(
        visible_record_rows(&live),
        0,
        "exported data must not reuse preview records"
    );
    add_record(&live, "Live namespace task");
    assert_eq!(
        saved_records(&project, false)[0].text,
        "Live namespace task"
    );
    assert_eq!(saved_records(&project, true), records);
    live.close();
}

fn verify_shared_variables(studio: &Ui) {
    let mut project = Project::new(1, false);
    project.variables.push(variable(
        "message",
        ValueKind::Text,
        json!("initial"),
        false,
    ));
    project
        .variables
        .push(variable("enabled", ValueKind::Boolean, json!(false), false));
    project.pages.push(Page {
        name: "Second page".into(),
        layout_mode: 1,
        ..Default::default()
    });
    project.pages[0].layout_mode = 1;
    let entry = project.pages[0].add(9, 24., 24., "Message");
    let write = project.pages[0].add(25, 260., 24., "Save message");
    project.pages[0].nodes[write].config.variable = "message".into();
    project.pages[0].connect(entry, write).unwrap();
    let mut labels = vec![];
    for page in &mut project.pages {
        let read = page.add(24, 24., 180., "Read message");
        page.nodes[read].config.variable = "message".into();
        let output = page.add(2, 260., 180., "waiting");
        page.connect(read, output).unwrap();
        labels.push(output);
    }
    let switch = project.pages[0].add(7, 24., 360., "Enabled");
    let write_flag = project.pages[0].add(25, 260., 360., "Save enabled");
    project.pages[0].nodes[write_flag].config.variable = "enabled".into();
    project.pages[0].connect(switch, write_flag).unwrap();
    let read_flag = project.pages[1].add(24, 24., 360., "Read enabled");
    project.pages[1].nodes[read_flag].config.variable = "enabled".into();
    let flag = project.pages[1].add(2, 260., 360., "waiting-enabled");
    project.pages[1].connect(read_flag, flag).unwrap();
    let window = runtime::preview(&studio.app, &project, false);
    for (page, &output) in labels.iter().enumerate() {
        assert_eq!(node_label(&window, page, output), "initial");
    }
    let toggle = node_widget(&window, 0, switch)
        .downcast::<gtk::CheckButton>()
        .unwrap();
    toggle.set_active(true);
    assert_eq!(node_label(&window, 1, flag), "true");
    toggle.set_active(false);
    assert_eq!(node_label(&window, 1, flag), "false");
    let editor = node_widget(&window, 0, entry)
        .downcast::<gtk::Entry>()
        .unwrap();
    editor.set_text("Shared across pages ✓");
    editor.emit_activate();
    for (page, &output) in labels.iter().enumerate() {
        assert_eq!(node_label(&window, page, output), "Shared across pages ✓");
    }
    window.close();
    let reopened = runtime::preview(&studio.app, &project, false);
    assert_eq!(
        node_label(&reopened, 1, labels[1]),
        "initial",
        "session-only variables reset"
    );
    reopened.close();
}

fn verify_calculate_branch(studio: &Ui) {
    let mut project = Project::new(1, false);
    let page = &mut project.pages[0];
    page.layout_mode = 1;
    let a = page.add(18, 24., 24., "A");
    page.nodes[a].config.number = 6.;
    let b = page.add(18, 24., 170., "B");
    page.nodes[b].config.number = 7.;
    let run = page.add(1, 24., 320., "Calculate");
    let calc = page.add(27, 260., 24., "Multiply");
    let result = page.add(2, 500., 24., "waiting-calculation");
    page.connect_ports(a, Outlet::Value, calc, Inlet::A)
        .unwrap();
    page.connect_ports(b, Outlet::Value, calc, Inlet::B)
        .unwrap();
    page.connect_ports(run, Outlet::Value, calc, Inlet::Run)
        .unwrap();
    page.connect(calc, result).unwrap();
    let entry = page.add(9, 24., 480., "Branch input");
    let branch = page.add(26, 260., 480., "Threshold");
    page.nodes[branch].config.operation = "greater".into();
    page.nodes[branch].config.number = 10.;
    let yes = page.add(2, 500., 420., "waiting-yes");
    let no = page.add(2, 500., 550., "waiting-no");
    let error = page.add(2, 500., 680., "waiting-error");
    page.connect(entry, branch).unwrap();
    page.connect_ports(branch, Outlet::Yes, yes, Inlet::Value)
        .unwrap();
    page.connect_ports(branch, Outlet::No, no, Inlet::Value)
        .unwrap();
    page.connect_ports(branch, Outlet::Error, error, Inlet::Value)
        .unwrap();
    let window = runtime::preview(&studio.app, &project, false);
    assert_eq!(
        node_label(&window, 0, result),
        "waiting-calculation",
        "A/B latch without Run"
    );
    node_widget(&window, 0, run)
        .downcast::<gtk::Button>()
        .unwrap()
        .emit_clicked();
    assert_eq!(node_label(&window, 0, result), "42");
    let input = node_widget(&window, 0, entry)
        .downcast::<gtk::Entry>()
        .unwrap();
    input.set_text("12");
    input.emit_activate();
    assert_eq!(node_label(&window, 0, yes), "12");
    assert_eq!(node_label(&window, 0, no), "waiting-no");
    input.set_text("3");
    input.emit_activate();
    assert_eq!(node_label(&window, 0, no), "3");
    input.set_text("not-a-number");
    input.emit_activate();
    assert_ne!(node_label(&window, 0, error), "waiting-error");
    assert!(
        !named(&window, "forma-flow-status-0").is_visible(),
        "handled errors do not leave an unhandled-error banner"
    );
    window.close();
}

fn verify_storage_failures(studio: &Ui) {
    let project = records_project();
    let window = runtime::preview(&studio.app, &project, false);
    let mut external = AppData::open(&project.data_id, &project.variables, true).unwrap();
    external
        .set(
            "tasks",
            encode_records(&[new_record("External update").unwrap()]).unwrap(),
        )
        .unwrap();
    add_record(&window, "Conflicting update");
    assert_eq!(
        visible_record_rows(&window),
        0,
        "failed save must not commit accepted UI data"
    );
    assert_eq!(saved_records(&project, true)[0].text, "External update");
    assert!(named(&window, "forma-record-error-0-0").is_visible());
    window.close();

    let project = records_project();
    let path = app_data::storage_path(&project.data_id, true).unwrap();
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    let corrupt = b"{broken application data";
    fs::write(&path, corrupt).unwrap();
    let window = runtime::preview(&studio.app, &project, false);
    assert!(named(&window, "forma-data-status").is_visible());
    add_record(&window, "must not replace corrupt data");
    assert_eq!(fs::read(&path).unwrap(), corrupt);
    assert_eq!(visible_record_rows(&window), 0);
    window.close();

    let mut project = records_project();
    let page = &mut project.pages[0];
    let entry = page.add(9, 24., 240., "Raw record JSON");
    let write = page.add(25, 260., 240., "Write records");
    page.nodes[write].config.variable = "tasks".into();
    let error = page.add(2, 500., 240., "waiting-invalid-records");
    page.connect(entry, write).unwrap();
    page.connect_ports(write, Outlet::Error, error, Inlet::Value)
        .unwrap();
    let window = runtime::preview(&studio.app, &project, false);
    add_record(&window, "Keep valid record");
    let before = saved_records(&project, true);
    let input = node_widget(&window, 0, entry)
        .downcast::<gtk::Entry>()
        .unwrap();
    input.set_text("[1,2]");
    input.emit_activate();
    assert_eq!(saved_records(&project, true), before);
    assert_eq!(visible_record_rows(&window), 1);
    assert_ne!(node_label(&window, 0, error), "waiting-invalid-records");
    window.close();
}

fn verify_feedback_and_close(studio: &Ui) {
    let mut project = Project::new(1, false);
    project
        .variables
        .push(variable("count", ValueKind::Number, json!(0), true));
    let page = &mut project.pages[0];
    page.layout_mode = 1;
    let read = page.add(24, 24., 24., "Read count");
    page.nodes[read].config.variable = "count".into();
    let add = page.add(14, 260., 24., "Increment");
    let write = page.add(25, 500., 24., "Write count");
    page.nodes[write].config.variable = "count".into();
    page.connect(read, add).unwrap();
    page.connect(add, write).unwrap();
    let started = std::time::Instant::now();
    let window = runtime::preview(&studio.app, &project, false);
    assert!(
        started.elapsed() < Duration::from_secs(5),
        "variable feedback must stop within one bounded event chain"
    );
    let serviced = Rc::new(Cell::new(false));
    let checked = serviced.clone();
    glib::idle_add_local_once(move || checked.set(true));
    let until = std::time::Instant::now() + Duration::from_secs(5);
    while !named(&window, "forma-flow-status-0").is_visible() && std::time::Instant::now() < until {
        glib::MainContext::default().iteration(false);
    }
    assert!(named(&window, "forma-flow-status-0").is_visible());
    assert!(
        serviced.get(),
        "persistent feedback must yield to other GTK events before exhausting its budget"
    );
    window.close();

    let mut project = records_project();
    let page = &mut project.pages[0];
    let start = page.add(0, 24., 240., "must be cancelled");
    let delay = page.add(17, 260., 240., "Wait");
    page.nodes[delay].config.delay_ms = 10;
    page.connect(start, delay).unwrap();
    page.connect(delay, 0).unwrap();
    let window = runtime::preview(&studio.app, &project, false);
    window.close();
    let until = std::time::Instant::now() + Duration::from_millis(25);
    while std::time::Instant::now() < until {
        while glib::MainContext::default().pending() {
            glib::MainContext::default().iteration(false);
        }
        std::thread::sleep(Duration::from_millis(1));
    }
    assert!(
        saved_records(&project, true).is_empty(),
        "closing a preview cancels delayed data mutation"
    );
}

fn verify_record_recovery_edges(studio: &Ui) {
    let duplicate = new_record("Keep both duplicate records for recovery").unwrap();
    let invalid_values = [
        json!([1, 2]),
        serde_json::to_value([duplicate.clone(), duplicate]).unwrap(),
    ];
    for value in invalid_values {
        let mut project = records_project();
        let page = &mut project.pages[0];
        let start = page.add(0, 24., 240., "[]");
        let write = page.add(25, 260., 240., "Clear at startup");
        page.nodes[write].config.variable = "tasks".into();
        page.connect(start, write).unwrap();
        let mut data = AppData::open(&project.data_id, &project.variables, true).unwrap();
        data.set("tasks", value).unwrap();
        let path = app_data::storage_path(&project.data_id, true).unwrap();
        let before = fs::read(&path).unwrap();
        let window = runtime::preview(&studio.app, &project, false);
        assert!(named(&window, "forma-data-status").is_visible());
        assert_eq!(
            fs::read(&path).unwrap(),
            before,
            "startup must not replace malformed or duplicate saved records"
        );
        add_record(&window, "must stay read-only");
        assert_eq!(fs::read(&path).unwrap(), before);
        window.close();
    }

    let mut project = records_project();
    let mut data = AppData::open(&project.data_id, &project.variables, true).unwrap();
    let records = vec![
        new_record("First").unwrap(),
        new_record("Second").unwrap(),
        new_record("Third").unwrap(),
    ];
    data.set("tasks", encode_records(&records).unwrap())
        .unwrap();
    project.pages[0].nodes[0].config.max_items = 1;
    let window = runtime::preview(&studio.app, &project, false);
    assert_eq!(
        visible_record_rows(&window),
        3,
        "lowering capacity does not truncate saved records"
    );
    add_record(&window, "blocked growth");
    assert_eq!(saved_records(&project, true).len(), 3);
    let first = &records[0].id;
    input(&window, &format!("forma-record-0-0-{first}-text"))
        .set_text("Edited while above capacity");
    button_named(&window, &format!("forma-record-0-0-{first}-save")).emit_clicked();
    named(&window, &format!("forma-record-0-0-{first}-done"))
        .downcast::<gtk::CheckButton>()
        .unwrap()
        .set_active(true);
    let accepted = saved_records(&project, true);
    assert_eq!(accepted.len(), 3);
    assert_eq!(accepted[0].text, "Edited while above capacity");
    assert!(accepted[0].done);
    button_named(
        &window,
        &format!("forma-record-0-0-{}-delete", records[2].id),
    )
    .emit_clicked();
    assert_eq!(
        saved_records(&project, true).len(),
        2,
        "deletion may reduce an over-capacity list incrementally"
    );
    button_named(
        &window,
        &format!("forma-record-0-0-{}-delete", records[1].id),
    )
    .emit_clicked();
    assert_eq!(saved_records(&project, true).len(), 1);
    window.close();
}

pub fn run(studio: &Ui) {
    let isolated = std::env::var_os("FORMA_APP_DATA_DIR")
        .expect("data GUI checks require isolated FORMA_APP_DATA_DIR");
    assert!(PathBuf::from(isolated).is_absolute());
    verify_records(studio);
    verify_shared_variables(studio);
    verify_calculate_branch(studio);
    verify_storage_failures(studio);
    verify_record_recovery_edges(studio);
    verify_feedback_and_close(studio);
    println!("PERSISTENT DATA FEATURES OK");
}
