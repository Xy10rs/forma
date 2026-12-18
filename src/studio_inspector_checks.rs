//! Exercise event/binding dialogs and component reuse through actual GTK controls.
use super::*;

fn named(root: &gtk::Widget, name: &str) -> gtk::Widget {
    descendants(root)
        .into_iter()
        .find(|widget| widget.widget_name() == name)
        .unwrap_or_else(|| panic!("Missing studio inspector control: {name}"))
}

fn choose(root: &gtk::Widget, name: &str, text: &str) {
    let choice = named(root, name).downcast::<gtk::DropDown>().unwrap();
    let model = choice.model().unwrap();
    let index = (0..model.n_items())
        .find(|index| {
            model
                .item(*index)
                .unwrap()
                .downcast::<gtk::StringObject>()
                .unwrap()
                .string()
                == text
        })
        .unwrap_or_else(|| panic!("Missing choice {text} in {name}"));
    choice.set_selected(index);
}

fn click(root: &gtk::Widget, name: &str) {
    named(root, name)
        .downcast::<gtk::Button>()
        .unwrap()
        .emit_clicked();
}

fn windows() -> Vec<gtk::Window> {
    gtk::Window::list_toplevels()
        .into_iter()
        .filter_map(|widget| widget.downcast().ok())
        .collect()
}

fn close_created(original: &[gtk::Window]) {
    for window in windows() {
        if !original.contains(&window) {
            window.close();
        }
    }
}

pub fn run(studio: &Ui) {
    let original = studio.p.borrow().clone();
    let previous_windows = windows();
    let mut project = Project::new(1, false);
    project.variables.push(app_data::Variable {
        name: "display_name".into(),
        kind: app_data::ValueKind::Text,
        initial: serde_json::json!("Ada"),
        persistent: true,
    });
    project.variables.push(app_data::Variable {
        name: "details_visible".into(),
        kind: app_data::ValueKind::Boolean,
        initial: serde_json::json!(true),
        persistent: false,
    });
    let page = &mut project.pages[0];
    page.name = "Screen".into();
    page.layout_mode = 1;
    let column = page.add(29, 20., 20., "Column");
    let entry = page.add(9, 20., 140., "Name");
    let button = page.add(1, 260., 140., "Apply");
    let output = page.add(2, 500., 140., "Waiting");
    page.nodes[entry].name = "Name".into();
    page.nodes[button].name = "Apply".into();
    page.nodes[output].name = "Status".into();
    let parent = page.nodes[column].id.clone();
    for index in [entry, button, output] {
        page.set_parent(index, &parent).unwrap();
    }
    studio.reset(project, None);
    studio.select(Some(button));
    let before = studio.p.borrow().clone();
    let editor = studio.action_editor(0, button, None);
    let root = editor.upcast_ref();
    choose(root, "action-event", tr("Click"));
    choose(root, "action-kind", tr("Set text"));
    choose(root, "action-target", "Screen / Status");
    choose(root, "action-source", tr("Object value"));
    choose(root, "action-widget", "Screen / Name");
    assert_eq!(
        *studio.p.borrow(),
        before,
        "dialog edits must be transactional"
    );
    click(root, "action-save");
    assert_eq!(studio.p.borrow().pages[0].nodes[button].actions.len(), 1);
    assert_eq!(studio.past.borrow().len(), 1);
    assert!(studio.valid_snapshot());
    close_created(&previous_windows);
    studio.history(false);
    assert!(studio.p.borrow().pages[0].nodes[button].actions.is_empty());
    studio.history(true);
    let bindings = studio.bindings_editor(0, entry);
    choose(bindings.upcast_ref(), "binding-value", "display_name");
    let two_way = descendants(bindings.upcast_ref())
        .into_iter()
        .filter_map(|w| w.downcast::<gtk::CheckButton>().ok())
        .find(|w| w.is_visible())
        .unwrap();
    two_way.set_active(true);
    click(bindings.upcast_ref(), "binding-save");
    let binding = studio.p.borrow().pages[0].nodes[entry].bindings[0].clone();
    assert_eq!(binding.variable, "display_name");
    assert!(binding.two_way);
    assert!(studio.p.borrow().variable_is_used("display_name"));
    let visibility = studio.bindings_editor(0, output);
    choose(
        visibility.upcast_ref(),
        "binding-visible",
        "details_visible",
    );
    click(visibility.upcast_ref(), "binding-save");
    assert!(studio.valid_snapshot());

    // A saved component copies the full subtree and remaps internal behavior.
    studio.select(Some(column));
    let save = studio.save_component_dialog().unwrap();
    named(save.upcast_ref(), "component-name")
        .downcast::<gtk::Entry>()
        .unwrap()
        .set_text("Profile form");
    click(save.upcast_ref(), "component-save");
    assert_eq!(studio.p.borrow().components.len(), 1);
    studio.select(None);
    let library = studio.library.borrow().as_ref().unwrap().clone();
    library.sync();
    let root = studio.workspace.visible_child().unwrap();
    click(&root, "component-insert-0");
    assert_eq!(studio.p.borrow().pages[0].nodes.len(), 8);
    assert!(studio.valid_snapshot());
    let project = studio.p.borrow();
    let nodes = &project.pages[0].nodes;
    assert_ne!(nodes[entry].id, nodes[entry + 4].id);
    assert_eq!(nodes[button + 4].actions[0].target, nodes[output + 4].id);
    assert_eq!(nodes[button + 4].actions[0].value, nodes[entry + 4].id);
    drop(project);
    studio.history(false);
    assert_eq!(studio.p.borrow().pages[0].nodes.len(), 4);
    studio.history(true);
    assert!(studio.valid_snapshot());
    // The shared screen selector must not recursively reset its own GTK model.
    studio.edit(|project| {
        project.pages.push(Page {
            name: "Second screen".into(),
            ..Page::default()
        })
    });
    studio.sidebar();
    studio.screen.set_selected(1);
    assert_eq!(studio.page.get(), 1);
    studio.screen.set_selected(0);
    assert_eq!(studio.page.get(), 0);
    studio.sidebar();
    assert_eq!(studio.page.get(), 0);
    close_created(&previous_windows);
    studio.reset(original, None);
    println!("STUDIO INSPECTOR OK");
}
