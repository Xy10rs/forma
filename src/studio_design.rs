//! The screen and object tree are views of the editor's Project, never a draft.
//! Stable object identities keep selection and hierarchy independent of graph indices.
use super::*;
use std::collections::HashSet;
use std::rc::Weak;

#[derive(Clone, PartialEq)]
struct TreeKey {
    id: String,
    parent: String,
    kind: usize,
    order: i32,
}

#[derive(Clone, PartialEq)]
struct RenderNode {
    id: String,
    parent: String,
    kind: usize,
    text: String,
    layout: Layout,
    appearance: Appearance,
    config: BlockConfig,
    visible: bool,
    enabled: bool,
}

#[derive(PartialEq)]
struct RenderKey {
    page: String,
    mode: usize,
    viewport: usize,
    nodes: Vec<RenderNode>,
}

struct ObjectRow {
    id: String,
    row: gtk::ListBoxRow,
    caption: gtk::Label,
    state: gtk::Image,
}

struct PreviewItem {
    id: String,
    wrapper: gtk::Box,
}

/// Only transient workspace state lives here. All document changes go through
/// Studio's history, including a single transaction for a complete pointer drag.
pub struct Designer {
    studio: Weak<Studio>,
    root: Panel,
    tree: gtk::ListBox,
    tree_empty: gtk::Label,
    surface: Panel,
    screen_name: gtk::Label,
    hint: gtk::Label,
    palette: gtk::DropDown,
    kinds: Vec<usize>,
    parent: gtk::DropDown,
    parents: RefCell<Vec<String>>,
    parent_labels: RefCell<Vec<String>>,
    layout: gtk::DropDown,
    viewport: gtk::DropDown,
    up: gtk::Button,
    down: gtk::Button,
    remove: gtk::Button,
    rows: RefCell<Vec<ObjectRow>>,
    items: RefCell<Vec<PreviewItem>>,
    tree_key: RefCell<(String, Vec<TreeKey>)>,
    render_key: RefCell<Option<RenderKey>>,
    pending: RefCell<Option<glib::SourceId>>,
    active: Cell<bool>,
    syncing: Cell<bool>,
}

fn short_name(node: &Node) -> String {
    let text = if node.name.trim().is_empty() {
        if node.text.trim().is_empty() {
            tr(BLOCKS[node.kind])
        } else {
            &node.text
        }
    } else {
        &node.name
    };
    let mut result: String = text.chars().take(48).collect();
    if text.chars().count() > 48 {
        result.push('…');
    }
    result.replace(['\n', '\r'], " ")
}

fn render_key(page: &Page, viewport: usize) -> RenderKey {
    RenderKey {
        page: page.id.clone(),
        mode: page.layout_mode,
        viewport,
        nodes: page
            .nodes
            .iter()
            .filter(|node| block_visible(node.kind))
            .map(|node| RenderNode {
                id: node.id.clone(),
                parent: node.parent.clone(),
                kind: node.kind,
                text: node.text.clone(),
                layout: node.layout.clone(),
                appearance: node.appearance.clone(),
                config: node.config.clone(),
                visible: node.visible,
                enabled: node.enabled,
            })
            .collect(),
    }
}

fn icon_button(icon: &str, tip: &str, name: &str) -> gtk::Button {
    let button = gtk::Button::from_icon_name(icon);
    button.set_tooltip_text(Some(tr(tip)));
    button.set_widget_name(name);
    button.add_css_class("flat");
    button
}

impl Designer {
    pub fn new(studio: &Ui) -> Rc<Self> {
        let root = Panel::new(Vertical, 0);
        root.set_widget_name("design-workspace");
        root.add_css_class("design-workspace");
        root.set_hexpand(true);
        root.set_vexpand(true);

        let bar = Panel::new(Horizontal, 6);
        padded(&bar, 8);
        bar.add_css_class("toolbar");
        root.append(&bar);
        bar.append(&label(tr("Screen layout"), "dim-label"));
        let layout =
            gtk::DropDown::from_strings(&[tr("Free placement"), tr("Vertical"), tr("Horizontal")]);
        layout.set_widget_name("design-layout");
        bar.append(&layout);
        let spacer = Panel::new(Horizontal, 0);
        spacer.set_hexpand(true);
        bar.append(&spacer);
        let viewport = gtk::DropDown::from_strings(&[
            tr("Desktop · 960 × 640"),
            tr("Tablet · 768 × 1024"),
            tr("Phone · 390 × 844"),
        ]);
        viewport.set_widget_name("design-viewport");
        viewport.set_tooltip_text(Some(tr(
            "Design viewport; exported windows remain resizable",
        )));
        bar.append(&viewport);
        root.append(&gtk::Separator::new(Horizontal));

        let split = gtk::Paned::new(Horizontal);
        split.set_position(235);
        split.set_shrink_start_child(false);
        split.set_shrink_end_child(false);
        split.set_resize_start_child(false);
        split.set_resize_end_child(true);
        split.set_vexpand(true);
        root.append(&split);

        let objects = Panel::new(Vertical, 8);
        objects.set_size_request(210, -1);
        padded(&objects, 8);
        split.set_start_child(Some(&objects));
        objects.append(&label(tr("Objects"), "heading"));
        let kinds: Vec<usize> = (0..BLOCKS.len())
            .filter(|kind| block_visible(*kind))
            .collect();
        let labels: Vec<&str> = kinds.iter().map(|kind| tr(BLOCKS[*kind])).collect();
        let palette = gtk::DropDown::from_strings(&labels);
        palette.set_widget_name("design-kind");
        palette.set_hexpand(true);
        palette.set_enable_search(true);
        let add_bar = Panel::new(Horizontal, 4);
        add_bar.append(&palette);
        let add = icon_button("list-add-symbolic", "Add element", "design-add");
        add_bar.append(&add);
        objects.append(&add_bar);
        let tree_scroll = gtk::ScrolledWindow::builder()
            .hscrollbar_policy(gtk::PolicyType::Never)
            .vexpand(true)
            .min_content_height(150)
            .build();
        let tree = gtk::ListBox::new();
        tree.set_widget_name("design-tree");
        tree.set_selection_mode(gtk::SelectionMode::Single);
        tree.add_css_class("navigation-sidebar");
        tree_scroll.set_child(Some(&tree));
        objects.append(&tree_scroll);
        let tree_empty = label(
            tr("Add an element to start designing this screen."),
            "dim-label",
        );
        tree_empty.set_wrap(true);
        objects.append(&tree_empty);
        objects.append(&label(tr("Parent container"), "dim-label"));
        let parent = gtk::DropDown::from_strings(&[tr("Screen root")]);
        parent.set_widget_name("design-parent");
        parent.set_enable_search(true);
        objects.append(&parent);
        let order_bar = Panel::new(Horizontal, 4);
        let up = icon_button("go-up-symbolic", "Move earlier", "design-up");
        let down = icon_button("go-down-symbolic", "Move later", "design-down");
        let remove = icon_button(
            "user-trash-symbolic",
            "Delete element and its children",
            "design-delete",
        );
        remove.add_css_class("error");
        order_bar.append(&up);
        order_bar.append(&down);
        let spacer = Panel::new(Horizontal, 0);
        spacer.set_hexpand(true);
        order_bar.append(&spacer);
        order_bar.append(&remove);
        objects.append(&order_bar);

        let workspace = Panel::new(Vertical, 0);
        workspace.set_hexpand(true);
        workspace.set_vexpand(true);
        split.set_end_child(Some(&workspace));
        let scroll = gtk::ScrolledWindow::new();
        scroll.set_hexpand(true);
        scroll.set_vexpand(true);
        scroll.add_css_class("design-canvas");
        workspace.append(&scroll);
        let paper = Panel::new(Vertical, 12);
        padded(&paper, 32);
        paper.set_halign(gtk::Align::Start);
        paper.set_valign(gtk::Align::Start);
        let screen_name = label("", "title-3");
        paper.append(&screen_name);
        let surface = Panel::new(Vertical, 0);
        surface.set_widget_name("design-surface");
        surface.add_css_class("view");
        surface.add_css_class("frame");
        paper.append(&surface);
        scroll.set_child(Some(&paper));
        let hint = label(
            tr("Select an element to edit its properties. Drag root elements in Free placement."),
            "dim-label",
        );
        hint.set_wrap(true);
        padded(&hint, 10);
        workspace.append(&hint);

        let designer = Rc::new(Self {
            studio: Rc::downgrade(studio),
            root,
            tree,
            tree_empty,
            surface,
            screen_name,
            hint,
            palette,
            kinds,
            parent,
            parents: RefCell::new(vec![String::new()]),
            parent_labels: RefCell::new(vec![tr("Screen root").to_owned()]),
            layout,
            viewport,
            up,
            down,
            remove,
            rows: RefCell::new(vec![]),
            items: RefCell::new(vec![]),
            tree_key: RefCell::new((String::new(), vec![])),
            render_key: RefCell::new(None),
            pending: RefCell::new(None),
            active: Cell::new(false),
            syncing: Cell::new(false),
        });
        let weak = Rc::downgrade(&designer);
        add.connect_clicked(move |_| {
            if let Some(designer) = weak.upgrade() {
                designer.add_selected_kind();
            }
        });
        for (button, earlier) in [(&designer.up, true), (&designer.down, false)] {
            let weak = Rc::downgrade(&designer);
            button.connect_clicked(move |_| {
                if let Some(designer) = weak.upgrade() {
                    designer.move_selected(earlier);
                }
            });
        }
        let weak = Rc::downgrade(&designer);
        designer.remove.connect_clicked(move |_| {
            if let Some(designer) = weak.upgrade() {
                designer.remove_selected();
            }
        });
        let weak = Rc::downgrade(&designer);
        designer.tree.connect_row_selected(move |_, row| {
            let Some(designer) = weak.upgrade() else {
                return;
            };
            if designer.syncing.get() {
                return;
            }
            let Some(studio) = designer.studio.upgrade() else {
                return;
            };
            let id = row.and_then(|row| {
                designer
                    .rows
                    .borrow()
                    .iter()
                    .find(|item| item.row == *row)
                    .map(|item| item.id.clone())
            });
            let index =
                id.and_then(|id| studio.p.borrow().pages[studio.page.get()].node_index(&id));
            studio.select(index);
        });
        let weak = Rc::downgrade(&designer);
        designer.parent.connect_selected_notify(move |dropdown| {
            let Some(designer) = weak.upgrade() else {
                return;
            };
            if designer.syncing.get() {
                return;
            }
            let parent = designer
                .parents
                .borrow()
                .get(dropdown.selected() as usize)
                .cloned();
            if let Some(parent) = parent {
                designer.reparent_selected(&parent);
            }
        });
        let weak = Rc::downgrade(&designer);
        designer.layout.connect_selected_notify(move |dropdown| {
            let Some(designer) = weak.upgrade() else {
                return;
            };
            if designer.syncing.get() {
                return;
            }
            let Some(studio) = designer.studio.upgrade() else {
                return;
            };
            let page = studio.page.get();
            let mode = dropdown.selected() as usize;
            if mode < 3 {
                studio.edit(|p| p.pages[page].layout_mode = mode);
                designer.sync();
            }
        });
        let weak = Rc::downgrade(&designer);
        designer.viewport.connect_selected_notify(move |_| {
            if let Some(designer) = weak.upgrade() {
                designer.sync();
            }
        });
        designer.sync();
        designer
    }

    pub fn widget(&self) -> gtk::Widget {
        self.root.clone().upcast()
    }

    pub fn set_active(self: &Rc<Self>, active: bool) {
        self.active.set(active);
        if active {
            self.sync();
        } else if let Some(pending) = self.pending.borrow_mut().take() {
            pending.remove();
        }
    }

    /// Edits can arrive at typing speed. A short, cancellable debounce updates
    /// the design after a pause without rebuilding the focused property editor.
    pub fn queue_sync(self: &Rc<Self>) {
        if !self.active.get() {
            return;
        }
        if let Some(pending) = self.pending.borrow_mut().take() {
            pending.remove();
        }
        let weak = Rc::downgrade(self);
        let source = glib::timeout_add_local_once(Duration::from_millis(180), move || {
            if let Some(designer) = weak.upgrade() {
                designer.pending.borrow_mut().take();
                designer.sync();
            }
        });
        self.pending.replace(Some(source));
    }

    pub fn sync(&self) {
        let Some(studio) = self.studio.upgrade() else {
            return;
        };
        let page_index = studio.page.get();
        let Some(page) = studio.p.borrow().pages.get(page_index).cloned() else {
            return;
        };
        self.syncing.set(true);
        self.layout.set_selected(page.layout_mode as u32);
        self.screen_name.set_text(&page.name);
        let key: Vec<TreeKey> = page
            .nodes
            .iter()
            .filter(|node| block_visible(node.kind))
            .map(|node| TreeKey {
                id: node.id.clone(),
                parent: node.parent.clone(),
                kind: node.kind,
                order: node.layout.order,
            })
            .collect();
        let tree_changed = {
            let previous = self.tree_key.borrow();
            previous.0 != page.id || previous.1 != key
        };
        if tree_changed {
            self.rebuild_tree(&page);
            self.tree_key.replace((page.id.clone(), key));
        }
        for object in self.rows.borrow().iter() {
            if let Some(index) = page.node_index(&object.id) {
                let node = &page.nodes[index];
                object.caption.set_text(&short_name(node));
                object.row.set_tooltip_text(Some(&format!(
                    "{} · {}",
                    short_name(node),
                    tr(BLOCKS[node.kind])
                )));
                object.state.set_icon_name(Some(if !node.visible {
                    "view-conceal-symbolic"
                } else if !node.enabled {
                    "changes-prevent-symbolic"
                } else {
                    ""
                }));
                object.state.set_visible(!node.visible || !node.enabled);
            }
        }
        let next_render = render_key(&page, self.viewport.selected() as usize);
        if self.render_key.borrow().as_ref() != Some(&next_render) {
            self.rebuild_surface(&studio, &page);
            self.render_key.replace(Some(next_render));
        }
        self.syncing.set(false);
        self.selection();
    }

    /// Selection changes update existing widgets only. Graph and Design share
    /// Studio.sel, so switching workspaces never changes the selected object.
    pub fn selection(&self) {
        let Some(studio) = self.studio.upgrade() else {
            return;
        };
        let p = studio.p.borrow();
        let Some(page) = p.pages.get(studio.page.get()) else {
            return;
        };
        let selected = studio.sel.get().and_then(|index| page.nodes.get(index));
        let selected_id = selected.map(|node| node.id.as_str());
        self.syncing.set(true);
        let rows = self.rows.borrow();
        let row = rows.iter().find(|row| Some(row.id.as_str()) == selected_id);
        self.tree.select_row(row.map(|item| &item.row));
        for item in self.items.borrow().iter() {
            if Some(item.id.as_str()) == selected_id {
                item.wrapper.add_css_class("layout-selected");
            } else {
                item.wrapper.remove_css_class("layout-selected");
            }
        }
        let selected_index = studio.sel.get().filter(|index| {
            page.nodes
                .get(*index)
                .is_some_and(|node| block_visible(node.kind))
        });
        let mut candidates = vec![String::new()];
        let mut names = vec![tr("Screen root").to_owned()];
        let excluded: HashSet<usize> = selected_index.map_or_else(HashSet::new, |index| {
            let mut nodes = page.descendants(index);
            nodes.push(index);
            nodes.into_iter().collect()
        });
        for (index, node) in page.nodes.iter().enumerate() {
            if block_container(node.kind) && !excluded.contains(&index) {
                candidates.push(node.id.clone());
                names.push(format!("{} · {}", short_name(node), tr(BLOCKS[node.kind])));
            }
        }
        let parent_id = selected.map_or("", |node| node.parent.as_str());
        let parent_index = candidates
            .iter()
            .position(|id| id == parent_id)
            .unwrap_or(0);
        // Replacing a dropdown model inside notify::selected queues a second
        // notification after the current callback. Keep unchanged choices and
        // ignore repeated parent requests below.
        if *self.parents.borrow() != candidates || *self.parent_labels.borrow() != names {
            let strings: Vec<&str> = names.iter().map(String::as_str).collect();
            self.parent.set_model(Some(&gtk::StringList::new(&strings)));
            self.parents.replace(candidates);
            self.parent_labels.replace(names);
        }
        if self.parent.selected() != parent_index as u32 {
            self.parent.set_selected(parent_index as u32);
        }
        self.parent.set_sensitive(selected_index.is_some());
        self.remove.set_sensitive(selected_index.is_some());
        let siblings = selected.map_or_else(Vec::new, |node| page.children(&node.parent));
        let siblings: Vec<_> = siblings
            .into_iter()
            .filter(|index| block_visible(page.nodes[*index].kind))
            .collect();
        let position =
            selected_index.and_then(|index| siblings.iter().position(|other| *other == index));
        self.up
            .set_sensitive(position.is_some_and(|position| position > 0));
        self.down
            .set_sensitive(position.is_some_and(|position| position + 1 < siblings.len()));
        if let Some(node) = selected.filter(|node| block_visible(node.kind)) {
            self.hint.set_text(&format!(
                "{} · {}",
                short_name(node),
                tr(if !node.visible {
                    "Hidden at runtime; remains selectable in Design."
                } else if !node.enabled {
                    "Disabled at runtime; remains editable in Design."
                } else if node.parent.is_empty() && page.layout_mode == 0 {
                    "Drag to position. Properties and events are shared with the graph."
                } else {
                    "Use the parent and order controls to arrange this element."
                })
            ));
        } else {
            self.hint.set_text(tr(
                "Select an element to edit its properties. Drag root elements in Free placement.",
            ));
        }
        self.syncing.set(false);
    }

    fn rebuild_tree(&self, page: &Page) {
        self.rows.borrow_mut().clear();
        while let Some(child) = self.tree.first_child() {
            self.tree.remove(&child);
        }
        let mut rows = vec![];
        let mut seen = HashSet::new();
        self.add_tree_children(page, "", 0, &mut seen, &mut rows);
        // Valid projects are complete trees. Keep an orphan discoverable while
        // an imported document is being diagnosed instead of hiding its data.
        for (index, node) in page.nodes.iter().enumerate() {
            if block_visible(node.kind) && seen.insert(index) {
                self.add_tree_row(node, 0, &mut rows);
            }
        }
        self.tree_empty.set_visible(rows.is_empty());
        self.rows.replace(rows);
    }

    fn add_tree_children(
        &self,
        page: &Page,
        parent: &str,
        depth: i32,
        seen: &mut HashSet<usize>,
        rows: &mut Vec<ObjectRow>,
    ) {
        if depth > 32 {
            return;
        }
        for index in page.children(parent) {
            let node = &page.nodes[index];
            if !block_visible(node.kind) || !seen.insert(index) {
                continue;
            }
            self.add_tree_row(node, depth, rows);
            self.add_tree_children(page, &node.id, depth + 1, seen, rows);
        }
    }

    fn add_tree_row(&self, node: &Node, depth: i32, rows: &mut Vec<ObjectRow>) {
        let row = gtk::ListBoxRow::new();
        row.set_widget_name(&format!("design-row-{}", node.id));
        let line = Panel::new(Horizontal, 6);
        padded(&line, 5);
        line.set_margin_start(5 + depth * 16);
        line.append(&gtk::Image::from_icon_name(block_icon(node.kind)));
        let caption = label(&short_name(node), "body");
        caption.set_ellipsize(gtk::pango::EllipsizeMode::End);
        caption.set_max_width_chars(20);
        caption.set_hexpand(true);
        line.append(&caption);
        let state = gtk::Image::new();
        line.append(&state);
        row.set_child(Some(&line));
        self.tree.append(&row);
        rows.push(ObjectRow {
            id: node.id.clone(),
            row,
            caption,
            state,
        });
    }

    fn rebuild_surface(&self, studio: &Ui, page: &Page) {
        self.items.borrow_mut().clear();
        clear(&self.surface);
        let (width, height) = match self.viewport.selected() {
            1 => (768, 1024),
            2 => (390, 844),
            _ => (960, 640),
        };
        let fixed = gtk::Fixed::new();
        let flow = Panel::new(
            if page.layout_mode == 2 {
                Horizontal
            } else {
                Vertical
            },
            12,
        );
        padded(&flow, 24);
        let content: gtk::Widget = if page.layout_mode == 0 {
            fixed.clone().upcast()
        } else {
            flow.clone().upcast()
        };
        content.set_size_request(width, height);
        content.set_widget_name("design-screen");
        self.surface.append(&content);
        let mut seen = HashSet::new();
        let mut items = vec![];
        let mut roots = page.children("");
        roots.retain(|index| block_visible(page.nodes[*index].kind));
        for index in roots {
            let Some(item) = self.build_item(studio, page, index, 0, &mut seen, &mut items) else {
                continue;
            };
            let node = &page.nodes[index];
            if page.layout_mode == 0 {
                fixed.put(&item, node.layout.left.into(), node.layout.top.into());
                self.install_drag(studio, page, node, &fixed, &item);
            } else {
                flow.append(&item);
            }
        }
        if items.is_empty() {
            let empty = label(
                tr("Your screen starts here. Add a container, then place elements inside it."),
                "dim-label",
            );
            empty.set_wrap(true);
            empty.set_max_width_chars(40);
            if page.layout_mode == 0 {
                fixed.put(&empty, 32., 32.);
            } else {
                flow.append(&empty);
            }
        }
        self.items.replace(items);
        let background = gtk::GestureClick::new();
        background.set_propagation_phase(gtk::PropagationPhase::Bubble);
        let weak_studio = Rc::downgrade(studio);
        let weak_content = content.downgrade();
        background.connect_pressed(move |gesture, _, x, y| {
            let Some(content) = weak_content.upgrade() else {
                return;
            };
            if nearest_object(&content, x, y).is_none() {
                if let Some(studio) = weak_studio.upgrade() {
                    studio.select(None);
                    gesture.set_state(gtk::EventSequenceState::Claimed);
                }
            }
        });
        content.add_controller(background);
    }

    fn build_item(
        &self,
        studio: &Ui,
        page: &Page,
        index: usize,
        depth: usize,
        seen: &mut HashSet<usize>,
        items: &mut Vec<PreviewItem>,
    ) -> Option<gtk::Box> {
        if depth > 32 || !seen.insert(index) {
            return None;
        }
        let node = &page.nodes[index];
        if !block_visible(node.kind) {
            return None;
        }
        let visual = appearance::widget(node);
        let mut mock_children = vec![visual.clone()];
        while let Some(widget) = mock_children.pop() {
            widget.set_focusable(false);
            let mut child = widget.first_child();
            while let Some(next) = child {
                child = next.next_sibling();
                mock_children.push(next);
            }
        }
        let wrapper = Panel::new(Vertical, 0);
        wrapper.set_widget_name(&format!("design-item-{}", node.id));
        wrapper.add_css_class("design-item");
        wrapper.set_hexpand(node.layout.expand);
        wrapper.set_halign(if node.layout.expand {
            gtk::Align::Fill
        } else {
            gtk::Align::Start
        });
        wrapper.set_valign(gtk::Align::Start);
        wrapper.set_tooltip_text(Some(&format!(
            "{} · {}",
            short_name(node),
            tr(BLOCKS[node.kind])
        )));
        if !node.visible || !node.enabled {
            wrapper.set_opacity(if node.visible { 0.65 } else { 0.42 });
        }
        if block_container(node.kind) {
            wrapper.add_css_class("design-container");
            visual.set_size_request(node.layout.width.max(100), node.layout.height.max(40));
            let mut ordinal = 0;
            for child_index in page.children(&node.id) {
                if let Some(child) =
                    self.build_item(studio, page, child_index, depth + 1, seen, items)
                {
                    appearance::append_child(&visual, node, child.upcast_ref(), ordinal);
                    ordinal += 1;
                }
            }
            if let Some(expander) = visual.downcast_ref::<gtk::Expander>() {
                expander.set_expanded(true);
            }
        }
        wrapper.append(&visual);
        let click = gtk::GestureClick::new();
        click.set_propagation_phase(gtk::PropagationPhase::Capture);
        let weak_studio = Rc::downgrade(studio);
        let id = node.id.clone();
        let page_id = page.id.clone();
        let weak_wrapper = wrapper.downgrade();
        click.connect_pressed(move |gesture, _, x, y| {
            let Some(wrapper) = weak_wrapper.upgrade() else {
                return;
            };
            if nearest_object(wrapper.upcast_ref(), x, y).as_deref() != Some(&id) {
                gesture.set_state(gtk::EventSequenceState::Denied);
                return;
            }
            let Some(studio) = weak_studio.upgrade() else {
                return;
            };
            let index = {
                let p = studio.p.borrow();
                let current = &p.pages[studio.page.get()];
                if current.id != page_id {
                    return;
                }
                current.node_index(&id)
            };
            studio.select(index);
            gesture.set_state(gtk::EventSequenceState::Claimed);
        });
        wrapper.add_controller(click);
        items.push(PreviewItem {
            id: node.id.clone(),
            wrapper: wrapper.clone(),
        });
        Some(wrapper)
    }

    fn install_drag(
        &self,
        studio: &Ui,
        page: &Page,
        node: &Node,
        fixed: &gtk::Fixed,
        wrapper: &gtk::Box,
    ) {
        let gesture = gtk::GestureDrag::new();
        gesture.set_propagation_phase(gtk::PropagationPhase::Capture);
        let before = Rc::new(RefCell::new(None::<Project>));
        let origin = Rc::new(Cell::new((0i32, 0i32)));
        let weak_studio = Rc::downgrade(studio);
        let id = node.id.clone();
        let page_id = page.id.clone();
        let weak_wrapper = wrapper.downgrade();
        let begin_before = before.clone();
        let begin_origin = origin.clone();
        let begin_id = id.clone();
        let begin_page = page_id.clone();
        gesture.connect_drag_begin(move |gesture, x, y| {
            let Some(wrapper) = weak_wrapper.upgrade() else {
                return;
            };
            if nearest_object(wrapper.upcast_ref(), x, y).as_deref() != Some(&begin_id) {
                gesture.set_state(gtk::EventSequenceState::Denied);
                return;
            }
            let Some(studio) = weak_studio.upgrade() else {
                return;
            };
            let index = {
                let p = studio.p.borrow();
                let page = &p.pages[studio.page.get()];
                if page.id != begin_page {
                    return;
                }
                let Some(index) = page.node_index(&begin_id) else {
                    return;
                };
                begin_origin.set((page.nodes[index].layout.left, page.nodes[index].layout.top));
                begin_before.replace(Some(p.clone()));
                index
            };
            studio.select(Some(index));
            gesture.set_state(gtk::EventSequenceState::Claimed);
        });
        let weak_studio = Rc::downgrade(studio);
        let weak_fixed = fixed.downgrade();
        let weak_wrapper = wrapper.downgrade();
        let update_before = before.clone();
        let update_id = id.clone();
        let update_page = page_id.clone();
        gesture.connect_drag_update(move |_, dx, dy| {
            if update_before.borrow().is_none() {
                return;
            }
            let (Some(studio), Some(fixed), Some(wrapper)) = (
                weak_studio.upgrade(),
                weak_fixed.upgrade(),
                weak_wrapper.upgrade(),
            ) else {
                return;
            };
            let mut p = studio.p.borrow_mut();
            let page = &mut p.pages[studio.page.get()];
            if page.id != update_page {
                return;
            }
            let Some(index) = page.node_index(&update_id) else {
                return;
            };
            let (x, y) = origin.get();
            let layout = &mut page.nodes[index].layout;
            layout.left = (x + dx.round() as i32).clamp(0, 10000);
            layout.top = (y + dy.round() as i32).clamp(0, 10000);
            fixed.move_(&wrapper, layout.left.into(), layout.top.into());
            studio.canvas.queue_draw();
        });
        let weak_studio = Rc::downgrade(studio);
        gesture.connect_drag_end(move |_, _, _| {
            let Some(studio) = weak_studio.upgrade() else {
                return;
            };
            if let Some(previous) = before.borrow_mut().take() {
                studio.remember(previous);
                studio.inspect();
            }
        });
        wrapper.add_controller(gesture.clone());
        // Both gestures see the same captured sequence: selecting a root must
        // not cancel the drag gesture or allow its mock control to activate.
        let controllers = wrapper.observe_controllers();
        for index in 0..controllers.n_items() {
            if let Some(click) = controllers
                .item(index)
                .and_then(|item| item.downcast::<gtk::GestureClick>().ok())
            {
                gesture.group_with(&click);
            }
        }
    }

    fn add_selected_kind(&self) {
        let Some(studio) = self.studio.upgrade() else {
            return;
        };
        let Some(kind) = self.kinds.get(self.palette.selected() as usize).copied() else {
            return;
        };
        let page_index = studio.page.get();
        let parent = {
            let p = studio.p.borrow();
            if p.pages[page_index].nodes.len() >= 2000 || p.object_count() >= 10_000 {
                studio.msg(tr("This graph has reached its block limit."));
                return;
            }
            studio
                .sel
                .get()
                .and_then(|index| p.pages[page_index].nodes.get(index))
                .map_or_else(String::new, |node| {
                    if block_container(node.kind) {
                        node.id.clone()
                    } else {
                        node.parent.clone()
                    }
                })
        };
        let mut added = 0;
        studio.edit(|p| {
            let variable = if kind == 28 {
                if let Some(variable) = p
                    .variables
                    .iter()
                    .find(|variable| variable.kind == app_data::ValueKind::List)
                {
                    Some(variable.name.clone())
                } else {
                    let mut name = "records".to_owned();
                    let mut suffix = 2;
                    while p.variables.iter().any(|variable| variable.name == name) {
                        name = format!("records_{suffix}");
                        suffix += 1;
                    }
                    p.variables.push(app_data::Variable {
                        name: name.clone(),
                        kind: app_data::ValueKind::List,
                        initial: serde_json::json!([]),
                        persistent: true,
                    });
                    Some(name)
                }
            } else {
                None
            };
            let page = &mut p.pages[page_index];
            let count = page.nodes.len();
            added = page.add(
                kind,
                48. + (count % 4) as f64 * 232.,
                48. + ((count / 4) % 24) as f64 * 112.,
                i18n::in_language(&p.language, DEFAULT[kind]),
            );
            if let Some(variable) = variable {
                page.nodes[added].config.variable = variable;
            }
            if kind == 19 {
                page.nodes[added].config.options = ["Option 1", "Option 2", "Option 3"]
                    .into_iter()
                    .map(|text| i18n::in_language(&p.language, text).to_owned())
                    .collect();
            }
            if let Err(error) = page.set_parent(added, &parent) {
                studio.msg(&error);
            }
        });
        studio.select(Some(added));
        self.sync();
        studio.msg(&i18n::format("Added {}", &[tr(BLOCKS[kind])]));
    }

    fn reparent_selected(&self, parent: &str) {
        let Some(studio) = self.studio.upgrade() else {
            return;
        };
        let Some(index) = studio.sel.get() else {
            return;
        };
        let page = studio.page.get();
        if studio.p.borrow().pages[page]
            .nodes
            .get(index)
            .is_none_or(|node| node.parent == parent)
        {
            return;
        }
        let mut result = Ok(());
        studio.edit(|p| result = p.pages[page].set_parent(index, parent));
        if let Err(error) = result {
            studio.msg(&error);
        }
        studio.select(Some(index));
        self.sync();
    }

    fn move_selected(&self, earlier: bool) {
        let Some(studio) = self.studio.upgrade() else {
            return;
        };
        let Some(index) = studio.sel.get() else {
            return;
        };
        let page_index = studio.page.get();
        let target = {
            let p = studio.p.borrow();
            let page = &p.pages[page_index];
            let Some(node) = page.nodes.get(index) else {
                return;
            };
            let siblings: Vec<_> = page
                .children(&node.parent)
                .into_iter()
                .filter(|index| block_visible(page.nodes[*index].kind))
                .collect();
            let Some(position) = siblings.iter().position(|other| *other == index) else {
                return;
            };
            if earlier {
                if position == 0 {
                    return;
                }
                Some(siblings[position - 1])
            } else {
                if position + 1 >= siblings.len() {
                    return;
                }
                siblings.get(position + 2).copied()
            }
        };
        let mut result = Ok(());
        studio.edit(|p| result = p.pages[page_index].move_before(index, target));
        if let Err(error) = result {
            studio.msg(&error);
        }
        self.sync();
    }

    fn remove_selected(&self) {
        let Some(studio) = self.studio.upgrade() else {
            return;
        };
        let Some(index) = studio.sel.get() else {
            return;
        };
        let page_index = studio.page.get();
        let parent = {
            let p = studio.p.borrow();
            let Some(node) = p.pages[page_index].nodes.get(index) else {
                return;
            };
            node.parent.clone()
        };
        studio.edit(|p| p.remove_node(page_index, index));
        let parent_index = studio.p.borrow().pages[page_index].node_index(&parent);
        studio.select(parent_index);
        self.sync();
    }
}

/// A container's capture gesture must not steal a nested child's selection.
/// Looking up the closest wrapper also prevents mock inputs from handling clicks.
fn nearest_object(root: &gtk::Widget, x: f64, y: f64) -> Option<String> {
    let mut widget = root
        .pick(x, y, gtk::PickFlags::DEFAULT)
        .or_else(|| Some(root.clone()));
    while let Some(current) = widget {
        let name = current.widget_name();
        if let Some(id) = name.strip_prefix("design-item-") {
            return Some(id.to_owned());
        }
        if current == *root {
            break;
        }
        widget = current.parent();
    }
    None
}

impl Drop for Designer {
    fn drop(&mut self) {
        if let Some(pending) = self.pending.get_mut().take() {
            pending.remove();
        }
    }
}
