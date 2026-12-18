//! Exercise the actual editor controls in the isolated FORMA_TEST GUI fixture.
use super::*;
use crate::app_data::{ValueKind, Variable};

fn named(root: &gtk::Widget, name: &str) -> gtk::Widget {
    descendants(root)
        .into_iter()
        .find(|widget| widget.widget_name() == name)
        .unwrap_or_else(|| panic!("Missing editor data control: {name}"))
}

fn choice(root: &gtk::Widget, name: &str) -> gtk::DropDown {
    named(root, name).downcast().unwrap()
}

fn input(root: &gtk::Widget, name: &str) -> gtk::Entry {
    named(root, name).downcast().unwrap()
}

fn initial(root: &gtk::Widget) -> gtk::TextBuffer {
    named(root, "variable-initial")
        .downcast::<gtk::TextView>()
        .unwrap()
        .buffer()
}

fn save_variable(root: &gtk::Widget) {
    named(root, "variable-save")
        .downcast::<gtk::Button>()
        .unwrap()
        .emit_clicked();
}

fn values(dropdown: &gtk::DropDown) -> Vec<String> {
    let model = dropdown.model().expect("dropdown model");
    (0..model.n_items())
        .map(|index| {
            model
                .item(index)
                .unwrap()
                .downcast::<gtk::StringObject>()
                .unwrap()
                .string()
                .to_string()
        })
        .collect()
}

fn choose(dropdown: &gtk::DropDown, wanted: &str) {
    let index = values(dropdown)
        .iter()
        .position(|value| value == wanted)
        .unwrap_or_else(|| panic!("Missing dropdown choice: {wanted}"));
    dropdown.set_selected(index as u32);
}

fn windows() -> Vec<gtk::Window> {
    gtk::Window::list_toplevels()
        .into_iter()
        .filter_map(|widget| widget.downcast::<gtk::Window>().ok())
        .collect()
}

fn close_created_windows(original: &[gtk::Window]) {
    for window in windows() {
        if !original.contains(&window) {
            window.close();
        }
    }
}

fn error_visible(root: &gtk::Widget) {
    let error = named(root, "variable-error")
        .downcast::<gtk::Label>()
        .unwrap();
    assert!(error.is_visible(), "invalid variable needs a visible error");
    assert!(
        !error.text().is_empty(),
        "invalid variable needs an explanation"
    );
}

fn connect(studio: &Ui, from: usize, outlet: Outlet, to: usize, inlet: Inlet) {
    studio.select(Some(from));
    let root = studio.props.upcast_ref();
    let output = choice(root, "connection-output");
    choose(&output, tr(outlet.label()));
    let destination = choice(root, "connection-input");
    let target_prefix = format!("#{} · ", to + 1);
    let selected = values(&destination)
        .iter()
        .position(|value| {
            value.starts_with(&target_prefix)
                && value.split(" · ").nth(2) == Some(tr(inlet.label()))
        })
        .unwrap_or_else(|| panic!("Missing destination #{to} input {inlet:?}"));
    destination.set_selected(selected as u32);
    let before = studio.p.borrow().pages[0].links.len();
    let history = studio.past.borrow().len();
    named(root, "connection-add")
        .downcast::<gtk::Button>()
        .unwrap()
        .emit_clicked();
    let expected = Connection::ports(from, outlet, to, inlet);
    assert!(studio.p.borrow().pages[0].links.contains(&expected));
    assert_eq!(studio.p.borrow().pages[0].links.len(), before + 1);
    assert_eq!(studio.past.borrow().len(), history + 1);
}

fn connect_on_canvas(studio: &Ui, from: usize, outlet: Outlet, to: usize, inlet: Inlet) {
    let project = studio.p.borrow().clone();
    let source = &project.pages[0].nodes[from];
    let target = &project.pages[0].nodes[to];
    let (x, y) = output_port_position(source, outlet);
    let (u, v) = input_port_position(target, inlet);
    let zoom = studio.zoom.get();
    studio.start(x * zoom, y * zoom);
    assert_eq!(studio.port.get(), Some((from, outlet)));
    assert!(studio.drag.borrow().is_none());
    studio.start(u * zoom, v * zoom);
    assert!(studio.port.get().is_none());
    assert!(studio.drag.borrow().is_none());
    assert!(
        studio.p.borrow().pages[0]
            .links
            .contains(&Connection::ports(from, outlet, to, inlet))
    );
    assert_eq!(studio.p.borrow().pages[0].nodes, project.pages[0].nodes);
}

pub fn run(studio: &Ui) {
    assert!(std::env::var_os("FORMA_TEST").is_some());
    let original_windows = windows();
    let original = studio.p.borrow().clone();
    let original_path = studio.path.borrow().clone();
    let original_saved = studio.saved.borrow().clone();
    let original_past = studio.past.borrow().clone();
    let original_future = studio.future.borrow().clone();
    let original_clipboard = studio.clipboard.borrow().clone();
    let original_drag = studio.drag.borrow().clone();
    let original_page = studio.page.get();
    let original_selection = studio.sel.get();
    let original_port = studio.port.get();
    let original_zoom = studio.zoom.get();
    let original_scroll = (
        studio.scroll.hadjustment().value(),
        studio.scroll.vadjustment().value(),
    );

    let blank = Project::new(1, false);
    studio.reset(blank.clone(), None);
    let editor = studio.variable_editor(None);
    let root = editor.upcast_ref();
    let name = input(root, "variable-name");
    let kind = choice(root, "variable-type");
    let persistent = named(root, "variable-persistent")
        .downcast::<gtk::CheckButton>()
        .unwrap();
    name.set_text("unit_price");
    choose(&kind, tr("Number"));
    persistent.set_active(true);
    initial(root).set_text("not a number");
    save_variable(root);
    error_visible(root);
    assert_eq!(*studio.p.borrow(), blank);
    assert!(studio.past.borrow().is_empty());

    name.set_text("invalid-name");
    initial(root).set_text("12.5");
    save_variable(root);
    error_visible(root);
    assert_eq!(*studio.p.borrow(), blank);
    assert!(studio.past.borrow().is_empty());

    name.set_text("unit_price");
    save_variable(root);
    assert_eq!(
        studio.p.borrow().variables,
        vec![Variable {
            name: "unit_price".into(),
            kind: ValueKind::Number,
            initial: serde_json::json!(12.5),
            persistent: true,
        }]
    );
    assert_eq!(studio.p.borrow().data_id, blank.data_id);
    assert_eq!(studio.past.borrow().len(), 1);
    let with_number = studio.p.borrow().clone();
    close_created_windows(&original_windows);
    studio.history(false);
    assert_eq!(*studio.p.borrow(), blank);
    studio.history(true);
    assert_eq!(*studio.p.borrow(), with_number);

    // Existing identity/type controls stay fixed so saved values remain usable.
    let editor = studio.variable_editor(Some(0));
    let root = editor.upcast_ref();
    let name = input(root, "variable-name");
    let kind = choice(root, "variable-type");
    assert_eq!(name.text(), "unit_price");
    assert!(!name.is_editable());
    assert!(!kind.is_sensitive());
    assert_eq!(values(&kind)[kind.selected() as usize], tr("Number"));
    initial(root).set_text("25.75");
    named(root, "variable-persistent")
        .downcast::<gtk::CheckButton>()
        .unwrap()
        .set_active(false);
    save_variable(root);
    let updated = studio.p.borrow().variables[0].clone();
    assert_eq!(updated.name, "unit_price");
    assert_eq!(updated.kind, ValueKind::Number);
    assert_eq!(updated.initial, serde_json::json!(25.75));
    assert!(!updated.persistent);
    close_created_windows(&original_windows);
    studio.history(false);
    assert_eq!(*studio.p.borrow(), with_number);

    // Duplicate names cannot silently replace a previously saved definition.
    let editor = studio.variable_editor(None);
    let root = editor.upcast_ref();
    input(root, "variable-name").set_text("unit_price");
    initial(root).set_text("duplicate text variable");
    let history = studio.past.borrow().len();
    save_variable(root);
    error_visible(root);
    assert_eq!(*studio.p.borrow(), with_number);
    assert_eq!(studio.past.borrow().len(), history);
    close_created_windows(&original_windows);

    let mut bound = with_number.clone();
    bound.variables.push(Variable {
        name: "tasks".into(),
        kind: ValueKind::List,
        initial: serde_json::json!([]),
        persistent: true,
    });
    let read = bound.pages[0].add(24, 24., 24., "Read unit price");
    studio.reset(bound, None);
    studio.select(Some(read));
    let binding = choice(studio.props.upcast_ref(), "block-variable");
    choose(&binding, "unit_price");
    assert_eq!(
        studio.p.borrow().pages[0].nodes[read].config.variable,
        "unit_price"
    );
    assert!(studio.valid_snapshot());
    let snapshot = studio.p.borrow().clone();
    let parsed = Project::parse(&serde_json::to_string(&snapshot).unwrap()).unwrap();
    assert_eq!(parsed, snapshot);
    studio.reset(parsed, None);
    studio.select(Some(read));
    let binding = choice(studio.props.upcast_ref(), "block-variable");
    assert_eq!(values(&binding)[binding.selected() as usize], "unit_price");

    let mut with_records = studio.p.borrow().clone();
    let records = with_records.pages[0].add(28, 300., 24., "Tasks");
    studio.reset(with_records, None);
    studio.select(Some(records));
    let binding = choice(studio.props.upcast_ref(), "block-variable");
    assert!(!values(&binding).iter().any(|name| name == "unit_price"));
    choose(&binding, "tasks");
    assert_eq!(
        studio.p.borrow().pages[0].nodes[records].config.variable,
        "tasks"
    );
    assert!(studio.valid_snapshot());
    let before_records_edit = studio.p.borrow().clone();
    let editor = studio.variable_editor(Some(1));
    let root = editor.upcast_ref();
    initial(root).set_text("[1,2]");
    save_variable(root);
    error_visible(root);
    assert_eq!(*studio.p.borrow(), before_records_edit);
    close_created_windows(&original_windows);

    // Named inputs and branch outputs must survive the actual picker and save.
    let mut ports = Project::new(1, false);
    let page = &mut ports.pages[0];
    let a = page.add(9, 24., 24., "A input");
    let b = page.add(9, 24., 150., "B input");
    let run = page.add(1, 24., 280., "Calculate now");
    let calculate = page.add(27, 300., 24., "Calculate");
    let branch = page.add(26, 560., 24., "Branch");
    let no = page.add(2, 840., 24., "No result");
    let error = page.add(2, 840., 150., "Error result");
    let yes = page.add(2, 840., 280., "Yes result");
    studio.reset(ports, None);
    connect(studio, a, Outlet::Value, calculate, Inlet::A);
    connect(studio, b, Outlet::Value, calculate, Inlet::B);
    connect(studio, run, Outlet::Value, calculate, Inlet::Run);
    connect(studio, calculate, Outlet::Value, branch, Inlet::Value);
    connect(studio, branch, Outlet::No, no, Inlet::Value);
    connect(studio, branch, Outlet::Error, error, Inlet::Value);
    connect(studio, branch, Outlet::Yes, yes, Inlet::Value);
    let connected = studio.p.borrow().clone();
    assert!(studio.valid_snapshot());
    assert_eq!(
        Project::parse(&serde_json::to_string(&connected).unwrap()).unwrap(),
        connected
    );
    studio.history(false);
    assert_eq!(studio.p.borrow().pages[0].links.len(), 6);
    studio.history(true);
    assert_eq!(*studio.p.borrow(), connected);

    let mut canvas_ports = Project::new(1, false);
    let page = &mut canvas_ports.pages[0];
    let source = page.add(1, 48., 220., "Supply B");
    let branch = page.add(26, 48., 48., "Branch");
    let calculate = page.add(27, 340., 48., "Calculate");
    let output = page.add(2, 640., 48., "Output");
    assert_eq!(
        output_port_position(&page.nodes[branch], Outlet::No),
        (240., 110.)
    );
    assert_eq!(
        input_port_position(&page.nodes[calculate], Inlet::B),
        (340., 110.)
    );
    assert_eq!(
        output_port_position(&page.nodes[calculate], Outlet::Error),
        (532., 128.)
    );
    studio.reset(canvas_ports, None);
    studio.zoom(1.25);
    connect_on_canvas(studio, branch, Outlet::No, output, Inlet::Value);
    connect_on_canvas(studio, source, Outlet::Value, calculate, Inlet::B);
    connect_on_canvas(studio, calculate, Outlet::Error, output, Inlet::Value);
    let connected_canvas = studio.p.borrow().clone();
    studio.history(false);
    assert_eq!(studio.p.borrow().pages[0].links.len(), 2);
    studio.history(true);
    assert_eq!(*studio.p.borrow(), connected_canvas);
    // Starting another named connection and clicking the background cancels it.
    let node = studio.p.borrow().pages[0].nodes[branch].clone();
    let (x, y) = output_port_position(&node, Outlet::Yes);
    studio.start(x * 1.25, y * 1.25);
    assert_eq!(studio.port.get(), Some((branch, Outlet::Yes)));
    studio.start(1300., 700.);
    assert!(studio.port.get().is_none());
    assert_eq!(*studio.p.borrow(), connected_canvas);

    // A fresh, otherwise clean starter still needs its persistent data identity
    // in recovery once it is previewed, even before the user edits the design.
    let starter = templates::create_project(10, i18n::language());
    studio.reset(starter.clone(), None);
    studio.saved.replace(Some(starter.clone()));
    studio.update();
    assert!(studio.path.borrow().is_none());
    assert_eq!(studio.saved.borrow().as_ref(), Some(&starter));
    studio.preview_checked();
    assert!(studio.saved.borrow().is_none());
    let recovery = project_store::read_recovery(&studio.session.recovery_path)
        .unwrap()
        .expect("previewed persistent starter must be recoverable");
    assert_eq!(recovery.project.data_id, starter.data_id);
    assert_eq!(recovery.project, starter);
    assert!(recovery.original_path.is_none());

    close_created_windows(&original_windows);
    studio.reset(original.clone(), original_path);
    studio.saved.replace(original_saved);
    studio.past.replace(original_past);
    studio.future.replace(original_future);
    studio.clipboard.replace(original_clipboard);
    studio.drag.replace(original_drag);
    studio.page.set(original_page);
    studio.select(original_selection);
    studio.port.set(original_port);
    studio.zoom(original_zoom);
    studio.scroll.hadjustment().set_value(original_scroll.0);
    studio.scroll.vadjustment().set_value(original_scroll.1);
    studio.refresh();
    assert_eq!(*studio.p.borrow(), original);
    assert!(
        windows()
            .iter()
            .all(|window| !window.is_visible() || original_windows.contains(window))
    );
    println!("EDITOR DATA FEATURES OK");
}
