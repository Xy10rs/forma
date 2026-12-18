//! Real GTK assertions shared by the studio and generated-application fixtures.
use crate::app_data::{AppData, ValueKind, Variable, decode_records};
use crate::model::{
    ActionKind, ActionRule, EventKind, Node, Page, Project, PropertyBinding, PropertyKind,
    ValueSource,
};
use gtk::{glib, prelude::*};
use serde_json::json;
use std::cell::Cell;
use std::rc::Rc;

fn descendants(root: &gtk::Widget) -> Vec<gtk::Widget> {
    let mut pending = vec![root.clone()];
    let mut result = vec![];
    while let Some(widget) = pending.pop() {
        let mut child = widget.first_child();
        while let Some(next) = child {
            child = next.next_sibling();
            pending.push(next);
        }
        result.push(widget);
    }
    result
}

fn named(root: &gtk::Widget, name: &str) -> gtk::Widget {
    descendants(root)
        .into_iter()
        .find(|widget| widget.widget_name() == name)
        .unwrap_or_else(|| panic!("missing runtime widget {name}"))
}

fn node<'a>(project: &'a Project, name: &str) -> &'a Node {
    project
        .pages
        .iter()
        .flat_map(|page| page.nodes.iter())
        .find(|node| node.name == name)
        .unwrap()
}

fn node_mut<'a>(project: &'a mut Project, name: &str) -> &'a mut Node {
    project
        .pages
        .iter_mut()
        .flat_map(|page| page.nodes.iter_mut())
        .find(|node| node.name == name)
        .unwrap()
}

fn object(window: &gtk::Window, project: &Project, name: &str) -> gtk::Widget {
    let (page, index) = project
        .pages
        .iter()
        .enumerate()
        .find_map(|(page, graph)| {
            graph
                .nodes
                .iter()
                .position(|node| node.name == name)
                .map(|index| (page, index))
        })
        .unwrap();
    named(
        &named(window.upcast_ref(), &format!("forma-page-{page}")),
        &format!("forma-node-{index}"),
    )
}

fn label(window: &gtk::Window, project: &Project, name: &str) -> String {
    object(window, project, name)
        .downcast::<gtk::Label>()
        .unwrap()
        .text()
        .into()
}

fn add(page: &mut Page, kind: usize, name: &str, text: &str, parent: &str) {
    let index = page.add(kind, 24., 24., text);
    page.nodes[index].name = name.into();
    page.nodes[index].parent = parent.into();
}

fn rule(
    event: EventKind,
    action: ActionKind,
    target: &str,
    source: ValueSource,
    value: &str,
) -> ActionRule {
    ActionRule {
        event,
        action,
        target: target.into(),
        source,
        value: value.into(),
    }
}

fn bind(project: &mut Project, name: &str, property: PropertyKind, variable: &str, two_way: bool) {
    node_mut(project, name).bindings.push(PropertyBinding {
        property,
        variable: variable.into(),
        two_way,
    });
}

fn fixture() -> Project {
    let mut project = Project::new(1, false);
    project.name = "Visual studio runtime check".into();
    for (name, kind, initial) in [
        ("draft", ValueKind::Text, json!("Initial draft")),
        ("secret", ValueKind::Text, json!("private")),
        ("notes", ValueKind::Text, json!("Initial notes")),
        ("caption", ValueKind::Text, json!("Bound heading")),
        ("amount", ValueKind::Number, json!(2)),
        ("flag", ValueKind::Boolean, json!(true)),
        ("choice", ValueKind::Text, json!("Option 2")),
        ("tasks", ValueKind::List, json!([])),
    ] {
        project.variables.push(Variable {
            name: name.into(),
            kind,
            initial,
            persistent: true,
        });
    }
    let page = &mut project.pages[0];
    page.layout_mode = 1;
    add(page, 29, "column", "Main form", "");
    let column = page.nodes[0].id.clone();
    add(page, 30, "row", "Toolbar", &column);
    let row = page.nodes.last().unwrap().id.clone();
    add(page, 32, "panel", "Details", &column);
    let panel = page.nodes.last().unwrap().id.clone();
    add(page, 31, "grid", "Fields", &panel);
    let grid = page.nodes.last().unwrap().id.clone();
    add(page, 38, "heading", "Heading", &grid);
    add(page, 35, "amount", "Amount", &grid);
    add(page, 34, "flag", "Show details", &row);
    add(page, 36, "password", "Password", &grid);
    add(page, 33, "image", "Artwork", &row);
    add(page, 37, "separator", "Separator", &column);
    add(page, 39, "expander", "Notes", &column);
    let expander = page.nodes.last().unwrap().id.clone();
    add(page, 42, "notes", "Notes", &expander);
    add(page, 40, "spinner", "Busy", &row);
    add(page, 41, "link", "Website", &expander);
    add(page, 9, "entry", "Task", &column);
    add(page, 1, "save", "Save task", &row);
    add(page, 2, "summary", "Waiting", &column);
    add(page, 28, "records", "Saved tasks", &column);
    page.nodes.last_mut().unwrap().config.variable = "tasks".into();
    page.nodes.last_mut().unwrap().config.max_items = 1;
    add(page, 20, "progress", "Progress", &grid);
    add(page, 19, "choice", "Choice", &grid);
    add(page, 1, "cascade", "Run visual action", &row);
    add(page, 7, "legacy_switch", "Legacy switch", &row);
    add(page, 1, "set_switch", "Set switch", &row);
    add(page, 1, "out_of_range", "Invalid number", &row);
    add(page, 0, "emitter", "1", "");
    let emitter = page.nodes.len() - 1;
    add(page, 14, "double", "Double", "");
    let double = page.nodes.len() - 1;
    page.nodes[double].config.operation = "multiply".into();
    page.nodes[double].config.number = 2.;
    page.connect(emitter, double).unwrap();
    let mut second = Page {
        name: "Review".into(),
        layout_mode: 1,
        ..Default::default()
    };
    add(&mut second, 2, "review", "Waiting", "");
    add(&mut second, 2, "opened", "Not opened", "");
    add(&mut second, 2, "audit", "No programmatic changes", "");
    add(&mut second, 2, "signal", "No signal", "");
    add(&mut second, 9, "mirror", "Shared draft", "");
    add(&mut second, 1, "back", "Back", "");
    project.pages.push(second);
    for name in ["entry", "mirror"] {
        bind(&mut project, name, PropertyKind::Value, "draft", true);
    }
    for name in ["summary", "review"] {
        bind(&mut project, name, PropertyKind::Text, "draft", false);
    }
    bind(
        &mut project,
        "heading",
        PropertyKind::Text,
        "caption",
        false,
    );
    bind(
        &mut project,
        "password",
        PropertyKind::Value,
        "secret",
        true,
    );
    bind(&mut project, "notes", PropertyKind::Value, "notes", true);
    bind(&mut project, "notes", PropertyKind::Enabled, "flag", false);
    bind(&mut project, "amount", PropertyKind::Value, "amount", true);
    bind(
        &mut project,
        "progress",
        PropertyKind::Value,
        "amount",
        false,
    );
    bind(&mut project, "flag", PropertyKind::Value, "flag", true);
    bind(
        &mut project,
        "legacy_switch",
        PropertyKind::Value,
        "flag",
        true,
    );
    bind(&mut project, "spinner", PropertyKind::Value, "flag", false);
    bind(
        &mut project,
        "separator",
        PropertyKind::Visible,
        "flag",
        false,
    );
    bind(&mut project, "choice", PropertyKind::Value, "choice", true);
    let id = |name: &str| node(&project, name).id.clone();
    let entry = id("entry");
    let image = id("image");
    let password = id("password");
    let opened = id("opened");
    let audit = id("audit");
    let signal = id("signal");
    let emitter = id("emitter");
    let legacy_switch = id("legacy_switch");
    let amount = id("amount");
    let home = project.pages[0].id.clone();
    let review = project.pages[1].id.clone();
    node_mut(&mut project, "flag").actions = vec![
        rule(
            EventKind::Change,
            ActionKind::SetVisible,
            &image,
            ValueSource::Event,
            "",
        ),
        rule(
            EventKind::Change,
            ActionKind::SetEnabled,
            &password,
            ValueSource::Event,
            "",
        ),
    ];
    node_mut(&mut project, "entry").actions = vec![
        rule(
            EventKind::Open,
            ActionKind::SetText,
            &entry,
            ValueSource::Literal,
            "Task title",
        ),
        rule(
            EventKind::Submit,
            ActionKind::WriteVariable,
            "caption",
            ValueSource::Event,
            "",
        ),
        rule(
            EventKind::Submit,
            ActionKind::SetValue,
            &password,
            ValueSource::Literal,
            "submitted",
        ),
    ];
    node_mut(&mut project, "save").actions = vec![
        rule(
            EventKind::Click,
            ActionKind::AppendRecord,
            "tasks",
            ValueSource::Widget,
            &entry,
        ),
        rule(
            EventKind::Click,
            ActionKind::Clear,
            &entry,
            ValueSource::Event,
            "",
        ),
        rule(
            EventKind::Click,
            ActionKind::WriteVariable,
            "caption",
            ValueSource::Literal,
            "Saved",
        ),
        rule(
            EventKind::Click,
            ActionKind::Navigate,
            &review,
            ValueSource::Event,
            "",
        ),
    ];
    node_mut(&mut project, "opened").actions = vec![rule(
        EventKind::Open,
        ActionKind::SetText,
        &opened,
        ValueSource::Literal,
        "Opened",
    )];
    node_mut(&mut project, "back").actions = vec![rule(
        EventKind::Click,
        ActionKind::Navigate,
        &home,
        ValueSource::Event,
        "",
    )];
    node_mut(&mut project, "mirror").actions = vec![rule(
        EventKind::Change,
        ActionKind::SetText,
        &audit,
        ValueSource::Literal,
        "Mirror edited",
    )];
    node_mut(&mut project, "cascade").actions = vec![rule(
        EventKind::Click,
        ActionKind::Emit,
        &emitter,
        ValueSource::Literal,
        "7",
    )];
    node_mut(&mut project, "double").actions = vec![rule(
        EventKind::Change,
        ActionKind::SetText,
        &signal,
        ValueSource::Event,
        "",
    )];
    node_mut(&mut project, "set_switch").actions = vec![rule(
        EventKind::Click,
        ActionKind::SetValue,
        &legacy_switch,
        ValueSource::Literal,
        "false",
    )];
    node_mut(&mut project, "out_of_range").actions = vec![
        rule(
            EventKind::Click,
            ActionKind::SetValue,
            &amount,
            ValueSource::Literal,
            "1001",
        ),
        rule(
            EventKind::Click,
            ActionKind::WriteVariable,
            "caption",
            ValueSource::Literal,
            "Invalid write",
        ),
    ];
    Project::parse(&serde_json::to_string(&project).unwrap())
        .expect("studio runtime fixture must validate")
}

fn settle() {
    let context = glib::MainContext::default();
    for _ in 0..2048 {
        if !context.pending() {
            return;
        }
        context.iteration(false);
    }
    panic!("the runtime did not yield a bounded event queue");
}

fn persisted(project: &Project, live: bool) -> AppData {
    AppData::open(&project.data_id, &project.variables, !live).unwrap()
}

fn verify_form(app: &adw::Application, live: bool) {
    let project = fixture();
    let window = crate::runtime::preview(app, &project, live);
    // These checks drive actual GTK controls. Pixel captures run separately;
    // keep animations from monopolizing the minimal test compositor's frames.
    window.set_visible(false);
    settle();
    let get = |name: &str| object(&window, &project, name);
    assert_eq!(get("row").parent(), Some(get("column")));
    assert_eq!(get("grid").parent().unwrap().parent(), Some(get("panel")));
    let grid = get("grid").downcast::<gtk::Grid>().unwrap();
    assert_eq!(grid.query_child(&get("heading")), (0, 0, 1, 1));
    assert_eq!(grid.query_child(&get("amount")), (1, 0, 1, 1));
    assert!(get("image").is::<gtk::Image>());
    assert!(get("link").is::<gtk::LinkButton>());
    assert!(get("separator").is::<gtk::Separator>());
    assert_eq!(label(&window, &project, "heading"), "Bound heading");
    let entry = get("entry").downcast::<gtk::Entry>().unwrap();
    let mirror = get("mirror").downcast::<gtk::Entry>().unwrap();
    let password = get("password").downcast::<gtk::Entry>().unwrap();
    assert_eq!(entry.text(), "Initial draft");
    assert_eq!(entry.placeholder_text().as_deref(), Some("Task title"));
    assert!(!gtk::prelude::EntryExt::is_visible(&password));
    assert_eq!(password.text(), "private");
    entry.set_text("Task ✓");
    settle();
    assert_eq!(
        persisted(&project, live).get("draft").unwrap(),
        json!("Task ✓")
    );
    assert_eq!(mirror.text(), "Task ✓");
    assert_eq!(label(&window, &project, "review"), "Task ✓");
    assert_eq!(label(&window, &project, "audit"), "No programmatic changes");
    entry.emit_activate();
    settle();
    assert_eq!(label(&window, &project, "heading"), "Task ✓");
    assert_eq!(password.text(), "submitted");
    assert_eq!(
        persisted(&project, live).get("secret").unwrap(),
        json!("submitted")
    );
    let amount = get("amount").downcast::<gtk::SpinButton>().unwrap();
    amount.set_value(42.);
    settle();
    assert_eq!(persisted(&project, live).get("amount").unwrap(), json!(42));
    assert!(
        (get("progress")
            .downcast::<gtk::ProgressBar>()
            .unwrap()
            .fraction()
            - 0.42)
            .abs()
            < 0.0001
    );
    get("out_of_range")
        .downcast::<gtk::Button>()
        .unwrap()
        .emit_clicked();
    settle();
    assert_eq!(amount.value(), 42.);
    assert_eq!(persisted(&project, live).get("amount").unwrap(), json!(42));
    assert_eq!(label(&window, &project, "heading"), "Task ✓");
    assert!(named(window.upcast_ref(), "forma-flow-status-0").get_visible());
    let choice = get("choice").downcast::<gtk::DropDown>().unwrap();
    assert_eq!(choice.selected(), 1);
    choice.set_selected(2);
    settle();
    assert_eq!(
        persisted(&project, live).get("choice").unwrap(),
        json!("Option 3")
    );
    let flag = get("flag").downcast::<gtk::CheckButton>().unwrap();
    flag.set_active(false);
    settle();
    assert!(!get("image").get_visible());
    assert!(!get("separator").get_visible());
    assert!(!password.is_sensitive());
    assert!(!get("notes").is_sensitive());
    assert!(
        !get("spinner")
            .downcast::<gtk::Spinner>()
            .unwrap()
            .is_spinning()
    );
    flag.set_active(true);
    settle();
    assert!(get("image").get_visible());
    assert!(password.is_sensitive());
    let legacy_switch = get("legacy_switch").downcast::<gtk::CheckButton>().unwrap();
    assert!(legacy_switch.is_active());
    get("set_switch")
        .downcast::<gtk::Button>()
        .unwrap()
        .emit_clicked();
    settle();
    assert!(!legacy_switch.is_active());
    assert!(!flag.is_active());
    assert_eq!(persisted(&project, live).get("flag").unwrap(), json!(false));
    legacy_switch.set_active(true);
    settle();
    assert!(flag.is_active());
    assert_eq!(persisted(&project, live).get("flag").unwrap(), json!(true));
    let view = descendants(&get("notes"))
        .into_iter()
        .find_map(|widget| widget.downcast::<gtk::TextView>().ok())
        .unwrap();
    view.buffer().set_text("Notes without Python");
    settle();
    assert_eq!(
        persisted(&project, live).get("notes").unwrap(),
        json!("Notes without Python")
    );
    get("cascade")
        .downcast::<gtk::Button>()
        .unwrap()
        .emit_clicked();
    settle();
    assert_eq!(label(&window, &project, "signal"), "14");
    let save = get("save").downcast::<gtk::Button>().unwrap();
    save.emit_clicked();
    settle();
    let records = decode_records(&persisted(&project, live).get("tasks").unwrap()).unwrap();
    assert_eq!(records.len(), 1);
    assert_eq!(records[0].text, "Task ✓");
    assert!(entry.text().is_empty());
    assert!(mirror.text().is_empty());
    let tabs = named(window.upcast_ref(), "forma-runtime-screens")
        .downcast::<gtk::Stack>()
        .unwrap();
    assert_eq!(tabs.visible_child_name().as_deref(), Some("1"));
    assert_eq!(label(&window, &project, "opened"), "Opened");
    assert_eq!(label(&window, &project, "heading"), "Saved");
    get("back")
        .downcast::<gtk::Button>()
        .unwrap()
        .emit_clicked();
    settle();
    assert_eq!(tabs.visible_child_name().as_deref(), Some("0"));
    entry.set_text("Keep this rejected task");
    save.emit_clicked();
    settle();
    assert_eq!(
        entry.text(),
        "Keep this rejected task",
        "failed append must stop Clear and Navigate in this action sequence"
    );
    assert_eq!(tabs.visible_child_name().as_deref(), Some("0"));
    assert!(named(window.upcast_ref(), "forma-flow-status-0").get_visible());
    assert_eq!(
        decode_records(&persisted(&project, live).get("tasks").unwrap()).unwrap(),
        records
    );
    assert!(
        decode_records(&persisted(&project, !live).get("tasks").unwrap())
            .unwrap()
            .is_empty(),
        "preview and installed application namespaces must stay separate"
    );
    let mut external = persisted(&project, live);
    external.set("draft", json!("External writer")).unwrap();
    entry.set_text("Rejected overwrite");
    settle();
    assert_eq!(
        entry.text(),
        "Keep this rejected task",
        "failed two-way write must restore accepted control value"
    );
    assert_eq!(
        persisted(&project, live).get("draft").unwrap(),
        json!("External writer")
    );
    window.close();
    entry.set_text("After close");
    save.emit_clicked();
    settle();
    assert_eq!(
        persisted(&project, live).get("draft").unwrap(),
        json!("External writer")
    );
    assert_eq!(
        decode_records(&persisted(&project, live).get("tasks").unwrap()).unwrap(),
        records
    );
}

fn verify_navigation_limit(app: &adw::Application, live: bool) {
    let mut project = Project::new(1, false);
    project.pages.push(Page {
        name: "Second".into(),
        ..Default::default()
    });
    let ids: Vec<_> = project.pages.iter().map(|page| page.id.clone()).collect();
    for (index, page) in project.pages.iter_mut().enumerate() {
        let button = page.add(1, 24., 24., "Redirect");
        page.nodes[button].actions.push(rule(
            EventKind::Open,
            ActionKind::Navigate,
            &ids[1 - index],
            ValueSource::Event,
            "",
        ));
    }
    let count = Rc::new(Cell::new(0usize));
    let traced = count.clone();
    let window = crate::runtime::preview_with_trace(
        app,
        &project,
        live,
        Some(Rc::new(move |_, _, _, _| traced.set(traced.get() + 1))),
    );
    window.set_visible(false);
    settle();
    assert!(
        count.get() < 1600,
        "navigation loops must share the original bounded event chain"
    );
    assert!(descendants(window.upcast_ref()).iter().any(|widget| {
        widget.widget_name().starts_with("forma-flow-status-") && widget.get_visible()
    }));
    window.close();
    let after_close = count.get();
    settle();
    assert_eq!(count.get(), after_close);
    let count = Rc::new(Cell::new(0usize));
    let traced = count.clone();
    let pending = crate::runtime::preview_with_trace(
        app,
        &project,
        live,
        Some(Rc::new(move |_, _, _, _| traced.set(traced.get() + 1))),
    );
    pending.set_visible(false);
    pending.close();
    let after_close = count.get();
    settle();
    assert_eq!(
        count.get(),
        after_close,
        "closing cancels pending action work"
    );
}

fn verify_invalid_initial_binding(app: &adw::Application, live: bool) {
    let mut project = Project::new(1, false);
    project.variables.push(Variable {
        name: "amount".into(),
        kind: ValueKind::Number,
        initial: json!(200),
        persistent: true,
    });
    let input = project.pages[0].add(35, 24., 24., "Amount");
    project.pages[0].nodes[input].name = "amount".into();
    project.pages[0].nodes[input]
        .bindings
        .push(PropertyBinding {
            property: PropertyKind::Value,
            variable: "amount".into(),
            two_way: true,
        });
    let window = crate::runtime::preview(app, &project, live);
    window.set_visible(false);
    settle();
    assert!(
        named(window.upcast_ref(), "forma-flow-status-0").get_visible(),
        "invalid saved numeric binding must remain visible after startup events"
    );
    assert_eq!(
        persisted(&project, live).get("amount").unwrap(),
        json!(200),
        "hydration must not silently clamp or overwrite application data"
    );
    let input = object(&window, &project, "amount")
        .downcast::<gtk::SpinButton>()
        .unwrap();
    input.set_value(50.);
    settle();
    assert_eq!(persisted(&project, live).get("amount").unwrap(), json!(50));
    window.close();
}

pub fn run(app: &adw::Application, live: bool) {
    assert!(
        std::env::var_os("FORMA_APP_DATA_DIR").is_some(),
        "studio runtime checks require isolated application data"
    );
    verify_form(app, live);
    verify_invalid_initial_binding(app, live);
    verify_navigation_limit(app, live);
    println!("STUDIO RUNTIME OK");
}
