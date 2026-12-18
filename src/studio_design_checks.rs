//! GUI coverage for the shared screen/graph document and the real hierarchy controls.
use super::*;

fn named(root: &gtk::Widget, name: &str) -> gtk::Widget {
    descendants(root)
        .into_iter()
        .find(|widget| widget.widget_name() == name)
        .unwrap_or_else(|| panic!("Missing design control: {name}"))
}

fn choice(root: &gtk::Widget, name: &str) -> gtk::DropDown {
    named(root, name).downcast().unwrap()
}

fn choices(dropdown: &gtk::DropDown) -> Vec<String> {
    let model = dropdown.model().unwrap();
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

fn choose(dropdown: &gtk::DropDown, text: &str) {
    let index = choices(dropdown)
        .iter()
        .position(|value| value == text)
        .unwrap_or_else(|| panic!("Missing design choice: {text}"));
    dropdown.set_selected(index as u32);
}

fn press(root: &gtk::Widget, name: &str) {
    named(root, name)
        .downcast::<gtk::Button>()
        .unwrap()
        .emit_clicked();
}

fn item(root: &gtk::Widget, id: &str) -> gtk::Widget {
    named(root, &format!("design-item-{id}"))
}

fn inside(child: &gtk::Widget, parent: &gtk::Widget) -> bool {
    let mut current = child.parent();
    while let Some(widget) = current {
        if widget == *parent {
            return true;
        }
        current = widget.parent();
    }
    false
}

pub fn run(studio: &Ui) {
    assert!(std::env::var_os("FORMA_TEST").is_some());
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
    let original_workspace = studio.workspace.visible_child_name();
    let designer = studio.design.borrow().as_ref().unwrap().clone();
    let root = designer.widget();
    let original_viewport = choice(&root, "design-viewport").selected();

    let mut project = Project::new(1, false);
    let page = &mut project.pages[0];
    page.name = "Design fixture".into();
    page.layout_mode = 1;
    let column = page.add(29, 40., 40., "Form");
    let row = page.add(30, 300., 40., "Actions");
    let grid = page.add(31, 300., 180., "Fields");
    let first = page.add(1, 560., 40., "First");
    let second = page.add(1, 560., 180., "Second");
    let output = page.add(2, 800., 40., "Result");
    let hidden = page.add(34, 560., 320., "Hidden checkbox");
    let disabled = page.add(35, 800., 320., "Disabled number");
    let column_id = page.nodes[column].id.clone();
    let row_id = page.nodes[row].id.clone();
    let grid_id = page.nodes[grid].id.clone();
    let first_id = page.nodes[first].id.clone();
    let second_id = page.nodes[second].id.clone();
    let hidden_id = page.nodes[hidden].id.clone();
    let disabled_id = page.nodes[disabled].id.clone();
    page.set_parent(row, &column_id).unwrap();
    page.set_parent(grid, &column_id).unwrap();
    page.set_parent(output, &column_id).unwrap();
    page.set_parent(first, &row_id).unwrap();
    page.set_parent(second, &row_id).unwrap();
    page.set_parent(hidden, &grid_id).unwrap();
    page.set_parent(disabled, &grid_id).unwrap();
    page.nodes[hidden].visible = false;
    page.nodes[disabled].enabled = false;
    page.connect(first, output).unwrap();
    let connections = page.links.clone();
    studio.reset(project.clone(), None);
    studio.workspace.set_visible_child_name("design");
    designer.sync();
    assert!(inside(&item(&root, &first_id), &item(&root, &row_id)));
    assert!(inside(&item(&root, &row_id), &item(&root, &column_id)));
    assert!(inside(&item(&root, &hidden_id), &item(&root, &grid_id)));
    assert!(item(&root, &hidden_id).is_visible());
    assert!(item(&root, &hidden_id).opacity() < 0.5);
    assert!(item(&root, &disabled_id).is_sensitive());
    assert!(
        descendants(&item(&root, &disabled_id))
            .iter()
            .all(|widget| !widget.is_focusable())
    );

    // The object tree selects the same graph node and changes only selection CSS.
    let tree = named(&root, "design-tree")
        .downcast::<gtk::ListBox>()
        .unwrap();
    let first_row = named(&root, &format!("design-row-{first_id}"))
        .downcast::<gtk::ListBoxRow>()
        .unwrap();
    let old_item = item(&root, &first_id);
    tree.select_row(Some(&first_row));
    assert_eq!(studio.sel.get(), Some(first));
    assert!(old_item.has_css_class("layout-selected"));
    assert_eq!(*studio.p.borrow(), project);
    studio.workspace.set_visible_child_name("logic");
    studio.workspace.set_visible_child_name("design");
    assert_eq!(studio.sel.get(), Some(first));
    assert_eq!(
        old_item,
        item(&root, &first_id),
        "workspace switches preserve the existing preview"
    );
    studio.select(Some(second));
    assert!(!old_item.has_css_class("layout-selected"));
    assert!(item(&root, &second_id).has_css_class("layout-selected"));

    // Clicking a mock selects it. It does not execute widget behavior or touch data.
    let hidden_item = item(&root, &hidden_id);
    let controllers = hidden_item.observe_controllers();
    let click = (0..controllers.n_items())
        .find_map(|index| {
            controllers
                .item(index)
                .and_then(|controller| controller.downcast::<gtk::GestureClick>().ok())
        })
        .unwrap();
    click.emit_by_name::<()>("pressed", &[&1i32, &1f64, &1f64]);
    assert_eq!(studio.sel.get(), Some(hidden));
    assert_eq!(*studio.p.borrow(), project);

    // Reordering changes layout order without moving graph indices or its links.
    studio.select(Some(first));
    let before_order = studio.p.borrow().clone();
    let history = studio.past.borrow().len();
    press(&root, "design-down");
    assert_eq!(
        studio.p.borrow().pages[0].children(&row_id),
        vec![second, first]
    );
    assert_eq!(studio.p.borrow().pages[0].links, connections);
    assert_eq!(
        studio.p.borrow().pages[0].node_index(&first_id),
        Some(first)
    );
    assert_eq!(studio.past.borrow().len(), history + 1);
    let reordered = studio.p.borrow().clone();
    studio.history(false);
    assert_eq!(*studio.p.borrow(), before_order);
    studio.history(true);
    assert_eq!(*studio.p.borrow(), reordered);
    designer.sync();

    studio.select(Some(first));
    let parent = choice(&root, "design-parent");
    choose(&parent, &format!("Fields · {}", tr(BLOCKS[31])));
    assert_eq!(studio.p.borrow().pages[0].nodes[first].parent, grid_id);
    assert_eq!(studio.p.borrow().pages[0].links, connections);
    assert!(inside(&item(&root, &first_id), &item(&root, &grid_id)));
    assert!(!inside(&item(&root, &first_id), &item(&root, &row_id)));
    assert!(item(&root, &first_id).has_css_class("layout-selected"));

    // A parent can never be placed in its own subtree through this selector.
    studio.select(Some(column));
    let names = choices(&choice(&root, "design-parent"));
    assert_eq!(names, vec![tr("Screen root")]);
    studio.select(Some(grid));
    choose(&choice(&root, "design-kind"), tr(BLOCKS[38]));
    let count = studio.p.borrow().pages[0].nodes.len();
    let history = studio.past.borrow().len();
    press(&root, "design-add");
    let added = studio.sel.get().unwrap();
    assert_eq!(studio.p.borrow().pages[0].nodes.len(), count + 1);
    assert_eq!(studio.p.borrow().pages[0].nodes[added].kind, 38);
    assert_eq!(studio.p.borrow().pages[0].nodes[added].parent, grid_id);
    assert_eq!(studio.past.borrow().len(), history + 1);
    let added_id = studio.p.borrow().pages[0].nodes[added].id.clone();
    assert!(inside(&item(&root, &added_id), &item(&root, &grid_id)));

    // Delete removes a complete visual subtree and its graph connections; one
    // undo restores every node, connection, property and stable identity.
    studio.select(Some(grid));
    let before_delete = studio.p.borrow().clone();
    press(&root, "design-delete");
    assert!(studio.p.borrow().pages[0].node_index(&grid_id).is_none());
    assert!(studio.p.borrow().pages[0].node_index(&first_id).is_none());
    assert!(studio.p.borrow().pages[0].node_index(&added_id).is_none());
    assert!(studio.p.borrow().pages[0].links.is_empty());
    studio.history(false);
    assert_eq!(*studio.p.borrow(), before_delete);
    designer.sync();

    // External property edits update the same document and preserve selected ID.
    studio.select(Some(second));
    studio.edit(|p| p.pages[0].nodes[second].text = "Continue".into());
    designer.sync();
    assert_eq!(studio.sel.get(), Some(second));
    assert!(item(&root, &second_id).has_css_class("layout-selected"));
    assert!(descendants(&item(&root, &second_id)).iter().any(|widget| {
        widget
            .downcast_ref::<gtk::Button>()
            .is_some_and(|button| button.label().as_deref() == Some("Continue"))
    }));
    let parsed = Project::parse(&serde_json::to_string(&*studio.p.borrow()).unwrap()).unwrap();
    assert_eq!(parsed, *studio.p.borrow());

    // A root drag commits one history entry; intermediate motion is not a series
    // of separate edits. Layout and viewport controls act independently.
    let mut free = Project::new(1, false);
    let index = free.pages[0].add(1, 40., 40., "Move me");
    free.pages[0].nodes[index].layout.left = 20;
    free.pages[0].nodes[index].layout.top = 30;
    let free_id = free.pages[0].nodes[index].id.clone();
    studio.reset(free.clone(), None);
    designer.sync();
    let free_item = item(&root, &free_id);
    let controllers = free_item.observe_controllers();
    let drag = (0..controllers.n_items())
        .find_map(|index| {
            controllers
                .item(index)
                .and_then(|controller| controller.downcast::<gtk::GestureDrag>().ok())
        })
        .unwrap();
    drag.emit_by_name::<()>("drag-begin", &[&1f64, &1f64]);
    drag.emit_by_name::<()>("drag-update", &[&20f64, &10f64]);
    drag.emit_by_name::<()>("drag-update", &[&80f64, &40f64]);
    assert!(studio.past.borrow().is_empty());
    drag.emit_by_name::<()>("drag-end", &[&80f64, &40f64]);
    assert_eq!(studio.p.borrow().pages[0].nodes[index].layout.left, 100);
    assert_eq!(studio.p.borrow().pages[0].nodes[index].layout.top, 70);
    assert_eq!(studio.past.borrow().len(), 1);
    studio.history(false);
    assert_eq!(*studio.p.borrow(), free);
    choice(&root, "design-layout").set_selected(1);
    assert_eq!(studio.p.borrow().pages[0].layout_mode, 1);
    let before_viewport = studio.p.borrow().clone();
    let history = studio.past.borrow().len();
    choice(&root, "design-viewport").set_selected(2);
    assert_eq!(named(&root, "design-screen").width_request(), 390);
    assert_eq!(*studio.p.borrow(), before_viewport);
    assert_eq!(studio.past.borrow().len(), history);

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
    choice(&root, "design-viewport").set_selected(original_viewport);
    if let Some(workspace) = original_workspace {
        studio.workspace.set_visible_child_name(&workspace);
    }
    studio.refresh();
    assert_eq!(*studio.p.borrow(), original);
    println!("DESIGN WORKSPACE FEATURES OK");
}
