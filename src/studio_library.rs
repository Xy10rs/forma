//! Shared project data, reusable component snapshots, and embedded resources.
use super::*;
use std::rc::Weak;

pub struct Library {
    studio: Weak<Studio>,
    data: Panel,
    components: Panel,
    resources: Panel,
    scheduled: Cell<bool>,
}

fn note(body: &Panel, text: &str) {
    let value = label(tr(text), "dim-label");
    value.set_wrap(true);
    value.set_max_width_chars(86);
    body.append(&value);
}

fn surface(title: &str) -> Panel {
    let body = Panel::new(Vertical, 12);
    padded(&body, 22);
    body.append(&label(tr(title), "title-1"));
    body
}

fn scroll(body: &Panel) -> gtk::Widget {
    let scroll = gtk::ScrolledWindow::new();
    scroll.set_policy(gtk::PolicyType::Never, gtk::PolicyType::Automatic);
    scroll.set_child(Some(body));
    scroll.upcast()
}

fn card(title: &str) -> Panel {
    let card = Panel::new(Vertical, 8);
    padded(&card, 14);
    card.add_css_class("card");
    card.append(&label(title, "heading"));
    card
}

impl Library {
    pub fn new(studio: &Ui) -> Rc<Self> {
        Rc::new(Self {
            studio: Rc::downgrade(studio),
            data: surface("Application data"),
            components: surface("Component library"),
            resources: surface("Project resources"),
            scheduled: Cell::new(false),
        })
    }

    pub fn data_widget(&self) -> gtk::Widget {
        scroll(&self.data)
    }
    pub fn components_widget(&self) -> gtk::Widget {
        scroll(&self.components)
    }
    pub fn resources_widget(&self) -> gtk::Widget {
        scroll(&self.resources)
    }

    pub fn queue_sync(self: &Rc<Self>) {
        if self.scheduled.replace(true) {
            return;
        }
        let weak = Rc::downgrade(self);
        glib::idle_add_local_once(move || {
            if let Some(library) = weak.upgrade() {
                library.scheduled.set(false);
                library.sync();
            }
        });
    }

    pub fn sync(&self) {
        let Some(studio) = self.studio.upgrade() else {
            return;
        };
        match studio.workspace.visible_child_name().as_deref() {
            Some("data") => self.sync_data(&studio),
            Some("components") => self.sync_components(&studio),
            Some("resources") => self.sync_resources(&studio),
            _ => {}
        }
    }

    fn sync_data(&self, studio: &Ui) {
        clear(&self.data);
        self.data.append(&label(tr("Application data"), "title-1"));
        note(
            &self.data,
            "Define the information your application remembers. Bind these variables to object properties or read and change them through events and logic blocks.",
        );
        let weak = Rc::downgrade(studio);
        button(
            &self.data,
            "list-add-symbolic",
            tr("Add variable"),
            tr("Create a typed application variable"),
            move || {
                if let Some(studio) = weak.upgrade() {
                    studio.variable_editor(None);
                }
            },
        )
        .set_widget_name("data-add-variable");
        let project = studio.p.borrow();
        if project.variables.is_empty() {
            note(
                &self.data,
                "No variables yet. Text, numbers, switches and lists can all be stored here.",
            );
        }
        for (index, variable) in project.variables.iter().enumerate() {
            let row = card(&variable.name);
            let kind = match variable.kind {
                app_data::ValueKind::Text => "Text",
                app_data::ValueKind::Number => "Number",
                app_data::ValueKind::Boolean => "Boolean",
                app_data::ValueKind::List => "List",
                app_data::ValueKind::Object => "Object",
            };
            row.append(&label(
                &format!(
                    "{} · {}",
                    tr(kind),
                    tr(if variable.persistent {
                        "Saved between runs"
                    } else {
                        "Session only"
                    })
                ),
                "dim-label",
            ));
            let initial = app_data::display_value(&variable.initial);
            let initial = label(
                &format!(
                    "{}: {}",
                    tr("Initial value"),
                    initial.chars().take(160).collect::<String>()
                ),
                "body",
            );
            initial.set_wrap(true);
            initial.set_selectable(true);
            row.append(&initial);
            let weak = Rc::downgrade(studio);
            button(
                &row,
                "document-edit-symbolic",
                tr("Edit"),
                tr("Edit this variable"),
                move || {
                    if let Some(studio) = weak.upgrade() {
                        studio.variable_editor(Some(index));
                    }
                },
            );
            let mut uses = 0;
            for (page_index, page) in project.pages.iter().enumerate() {
                for (node_index, node) in page.nodes.iter().enumerate() {
                    let referenced = node.config.variable == variable.name
                        || node
                            .bindings
                            .iter()
                            .any(|binding| binding.variable == variable.name)
                        || node.actions.iter().any(|rule| {
                            matches!(
                                rule.action,
                                ActionKind::WriteVariable | ActionKind::AppendRecord
                            ) && rule.target == variable.name
                                || rule.source == ValueSource::Variable
                                    && rule.value == variable.name
                        });
                    if !referenced {
                        continue;
                    }
                    uses += 1;
                    let weak = Rc::downgrade(studio);
                    button(
                        &row,
                        "go-jump-symbolic",
                        &format!("{} / {}", page.name, studio_inspector::object_name(node)),
                        tr("Select the object using this variable"),
                        move || {
                            if let Some(studio) = weak.upgrade() {
                                studio.focus_node(page_index, Some(node_index));
                                studio.workspace.set_visible_child_name("design");
                            }
                        },
                    );
                    if uses == 12 {
                        break;
                    }
                }
                if uses == 12 {
                    break;
                }
            }
            self.data.append(&row);
        }
        drop(project);
        let weak = Rc::downgrade(studio);
        button(
            &self.data,
            "document-properties-symbolic",
            tr("Manage variables"),
            tr("Edit or remove variable definitions"),
            move || {
                if let Some(studio) = weak.upgrade() {
                    studio.variables();
                }
            },
        );
        note(
            &self.data,
            "Preview data and exported application data are stored separately. Saving a Forma project saves definitions, not runtime records.",
        );
    }

    fn sync_components(&self, studio: &Ui) {
        clear(&self.components);
        self.components
            .append(&label(tr("Component library"), "title-1"));
        note(
            &self.components,
            "Save an element with its nested children, actions and bindings. Insert a fresh copy anywhere in this project. Copies are independent; updating the library does not alter existing copies.",
        );
        let weak = Rc::downgrade(studio);
        button(
            &self.components,
            "folder-new-symbolic",
            tr("Save selected as component"),
            tr("Reuse the selected element and its children"),
            move || {
                if let Some(studio) = weak.upgrade() {
                    studio.save_component_dialog();
                }
            },
        )
        .set_widget_name("component-save-selected");
        let project = studio.p.borrow();
        if project.components.is_empty() {
            note(
                &self.components,
                "Select a container or an element in Design, then save your first component.",
            );
        }
        for (index, component) in project.components.iter().enumerate() {
            let row = card(&component.name);
            row.append(&label(
                &i18n::format("{} objects", &[&component.page.nodes.len().to_string()]),
                "dim-label",
            ));
            let actions = Panel::new(Horizontal, 8);
            row.append(&actions);
            let weak = Rc::downgrade(studio);
            button(
                &actions,
                "list-add-symbolic",
                tr("Insert"),
                tr("Insert into the current screen or selected container"),
                move || {
                    let Some(studio) = weak.upgrade() else {
                        return;
                    };
                    let page = studio.page.get();
                    let parent = studio
                        .sel
                        .get()
                        .and_then(|index| {
                            studio.p.borrow().pages[page]
                                .nodes
                                .get(index)
                                .filter(|n| block_container(n.kind))
                                .map(|n| n.id.clone())
                        })
                        .unwrap_or_default();
                    let mut result = Err(String::new());
                    studio.edit(|project| {
                        result = workflow::insert_component(project, page, index, &parent)
                    });
                    match result {
                        Ok(indices) => {
                            studio.select(indices.first().copied());
                            studio.workspace.set_visible_child_name("design");
                            studio.msg(tr(
                                "Component inserted. This copy can be edited independently.",
                            ));
                        }
                        Err(error) => studio.msg(&error),
                    }
                },
            )
            .set_widget_name(&format!("component-insert-{index}"));
            let weak = Rc::downgrade(studio);
            button(
                &actions,
                "view-refresh-symbolic",
                tr("Update from selection"),
                tr("Replace the library snapshot with the selected subtree"),
                move || {
                    let Some(studio) = weak.upgrade() else {
                        return;
                    };
                    let Some(node) = studio.sel.get() else {
                        studio.msg(tr("Select an element first."));
                        return;
                    };
                    let mut result = Ok(());
                    studio.edit(|project| {
                        result = workflow::update_component(project, index, studio.page.get(), node)
                    });
                    studio.msg(&result.err().unwrap_or_else(|| {
                        tr("Component snapshot updated. Existing copies are unchanged.").into()
                    }));
                },
            );
            let weak = Rc::downgrade(studio);
            button(
                &actions,
                "user-trash-symbolic",
                "",
                tr("Remove component from library"),
                move || {
                    if let Some(studio) = weak.upgrade() {
                        studio.edit(|project| {
                            if index < project.components.len() {
                                project.components.remove(index);
                            }
                        });
                    }
                },
            );
            self.components.append(&row);
        }
    }

    fn sync_resources(&self, studio: &Ui) {
        clear(&self.resources);
        self.resources
            .append(&label(tr("Project resources"), "title-1"));
        note(
            &self.resources,
            "Images are embedded in the project and travel with exported applications. Select an object to change its image or appearance. Python and Rust blocks are optional extensions.",
        );
        let project = studio.p.borrow();
        let mut count = 0;
        let mut total = 0;
        for (page_index, page) in project.pages.iter().enumerate() {
            for (node_index, node) in page.nodes.iter().enumerate() {
                if node.appearance.image.is_empty() && !matches!(node.kind, 10 | 11) {
                    continue;
                }
                count += 1;
                total += node.appearance.image.len();
                let row = card(&format!(
                    "{} / {}",
                    page.name,
                    studio_inspector::object_name(node)
                ));
                if !node.appearance.image.is_empty() {
                    row.append(&label(
                        &format!(
                            "{} · {:.1} KiB",
                            node.appearance.image_name,
                            node.appearance.image.len() as f64 / 1024.
                        ),
                        "dim-label",
                    ));
                }
                if matches!(node.kind, 10 | 11) {
                    row.append(&label(
                        tr(if node.kind == 10 {
                            "Python extension"
                        } else {
                            "Rust extension"
                        }),
                        "dim-label",
                    ));
                }
                let weak = Rc::downgrade(studio);
                button(
                    &row,
                    "go-jump-symbolic",
                    tr("Select object"),
                    tr("Open the object's properties"),
                    move || {
                        if let Some(studio) = weak.upgrade() {
                            studio.focus_node(page_index, Some(node_index));
                            studio.workspace.set_visible_child_name("design");
                        }
                    },
                );
                self.resources.append(&row);
            }
        }
        if count == 0 {
            note(
                &self.resources,
                "No embedded images or code extensions yet. Add an Image element or choose Appearance in an object's properties.",
            );
        }
        self.resources.append(&label(
            &format!("{}: {:.1} KiB", tr("Embedded images"), total as f64 / 1024.),
            "dim-label",
        ));
    }
}

impl Studio {
    pub fn save_component_dialog(self: &Ui) -> Option<gtk::Window> {
        let Some(node) = self.sel.get() else {
            self.msg(tr("Select an element first."));
            return None;
        };
        let page = self.page.get();
        let selected = self.p.borrow().pages[page].nodes[node].clone();
        let window = gtk::Window::builder()
            .title(tr("Save as component"))
            .transient_for(&self.w)
            .modal(true)
            .default_width(480)
            .build();
        let body = Panel::new(Vertical, 12);
        padded(&body, 20);
        body.append(&label(tr("Component name"), "heading"));
        let name = gtk::Entry::new();
        name.set_max_length(120);
        name.set_text(&studio_inspector::object_name(&selected));
        name.set_widget_name("component-name");
        body.append(&name);
        note(
            &body,
            "Saves the selected element and its children as an independent reusable snapshot.",
        );
        let error = label("", "error");
        error.set_wrap(true);
        body.append(&error);
        let weak = Rc::downgrade(self);
        let dialog_weak = window.downgrade();
        button(
            &body,
            "document-save-symbolic",
            tr("Save component"),
            tr("Add to this project's component library"),
            move || {
                let Some(studio) = weak.upgrade() else {
                    return;
                };
                let node = studio
                    .p
                    .borrow()
                    .pages
                    .get(page)
                    .and_then(|page| page.node_index(&selected.id));
                let Some(node) = node else {
                    return;
                };
                let mut result = Err(String::new());
                studio.edit(|project| {
                    result = workflow::save_component(project, page, node, name.text().trim())
                });
                match result {
                    Ok(_) => {
                        if let Some(window) = dialog_weak.upgrade() {
                            window.close();
                        }
                        studio.workspace.set_visible_child_name("components");
                        studio.msg(tr(
                            "Component saved. Insert it from the Components workspace.",
                        ));
                    }
                    Err(problem) => error.set_text(&problem),
                }
            },
        )
        .set_widget_name("component-save");
        window.set_child(Some(&body));
        window.present();
        Some(window)
    }
}
