//! Object properties, visual event rules, and typed data bindings.
use super::*;
use crate::model::EventKind;

fn dialog(studio: &Studio, title: &str, width: i32, height: i32) -> (gtk::Window, Panel) {
    let window = gtk::Window::builder()
        .title(tr(title))
        .transient_for(&studio.w)
        .modal(true)
        .default_width(width)
        .default_height(height)
        .build();
    let body = Panel::new(Vertical, 12);
    padded(&body, 20);
    window.set_child(Some(&body));
    (window, body)
}

fn hint(body: &Panel, text: &str) {
    let note = label(tr(text), "dim-label");
    note.set_wrap(true);
    note.set_max_width_chars(75);
    body.append(&note);
}

pub fn object_name(node: &Node) -> String {
    if node.name.trim().is_empty() {
        format!(
            "{} · {}",
            tr(BLOCKS[node.kind]),
            node.text.chars().take(32).collect::<String>()
        )
    } else {
        node.name.clone()
    }
}

fn choices(values: &[(String, String)]) -> gtk::DropDown {
    let titles: Vec<_> = values.iter().map(|(_, title)| title.as_str()).collect();
    gtk::DropDown::from_strings(&titles)
}

fn selected(choice: &gtk::DropDown, values: &[(String, String)]) -> String {
    values
        .get(choice.selected() as usize)
        .map(|(id, _)| id.clone())
        .unwrap_or_default()
}

fn choose(choice: &gtk::DropDown, values: &[(String, String)], id: &str) {
    choice.set_selected(
        values
            .iter()
            .position(|(candidate, _)| candidate == id)
            .unwrap_or(0) as u32,
    );
}

fn object_choices(project: &Project) -> Vec<(String, String)> {
    project
        .pages
        .iter()
        .flat_map(|page| {
            page.nodes
                .iter()
                .filter(|node| {
                    property_supported(node.kind, PropertyKind::Value)
                        || property_supported(node.kind, PropertyKind::Text)
                        || node.kind == 28
                })
                .map(|node| {
                    (
                        node.id.clone(),
                        format!("{} / {}", page.name, object_name(node)),
                    )
                })
        })
        .collect()
}

fn target_choices(project: &Project, action: ActionKind) -> Vec<(String, String)> {
    match action {
        ActionKind::Navigate => project
            .pages
            .iter()
            .map(|page| (page.id.clone(), page.name.clone()))
            .collect(),
        ActionKind::WriteVariable | ActionKind::AppendRecord => project
            .variables
            .iter()
            .filter(|variable| {
                action != ActionKind::AppendRecord || variable.kind == app_data::ValueKind::List
            })
            .map(|variable| (variable.name.clone(), variable.name.clone()))
            .collect(),
        ActionKind::Notify | ActionKind::CopyText => Vec::new(),
        _ => project
            .pages
            .iter()
            .flat_map(|page| {
                page.nodes
                    .iter()
                    .filter(move |node| match action {
                        ActionKind::SetText => property_supported(node.kind, PropertyKind::Text),
                        ActionKind::SetValue => property_supported(node.kind, PropertyKind::Value),
                        ActionKind::SetVisible
                        | ActionKind::ToggleVisible
                        | ActionKind::SetEnabled => block_visible(node.kind),
                        _ => action_target_supported(node.kind, action),
                    })
                    .map(|node| {
                        (
                            node.id.clone(),
                            format!("{} / {}", page.name, object_name(node)),
                        )
                    })
            })
            .collect(),
    }
}

impl Studio {
    pub fn object_configuration(self: &Ui, page: usize, index: usize, node: &Node) {
        self.props.append(&gtk::Separator::new(Horizontal));
        self.props.append(&label(tr("Object"), "heading"));
        self.field("Object name", &node.name, move |project, name| {
            project.pages[page].nodes[index].name = name
        });
        if block_visible(node.kind) {
            let row = Panel::new(Horizontal, 12);
            let visible = gtk::CheckButton::with_label(tr("Visible"));
            visible.set_active(node.visible);
            let enabled = gtk::CheckButton::with_label(tr("Enabled"));
            enabled.set_active(node.enabled);
            row.append(&visible);
            row.append(&enabled);
            self.props.append(&row);
            let weak = Rc::downgrade(self);
            visible.connect_toggled(move |check| {
                if let Some(studio) = weak.upgrade() {
                    studio.edit(|p| p.pages[page].nodes[index].visible = check.is_active());
                }
            });
            let weak = Rc::downgrade(self);
            enabled.connect_toggled(move |check| {
                if let Some(studio) = weak.upgrade() {
                    studio.edit(|p| p.pages[page].nodes[index].enabled = check.is_active());
                }
            });
            if matches!(node.kind, 29..=32 | 39) {
                for (title, field, value, minimum, maximum) in [
                    ("Spacing", "spacing", node.layout.spacing, 0., 200.),
                    ("Padding", "padding", node.layout.padding, 0., 200.),
                    (
                        "Grid columns",
                        "columns",
                        node.layout.columns as i32,
                        1.,
                        12.,
                    ),
                ] {
                    if field == "columns" && node.kind != 31 {
                        continue;
                    }
                    let row = Panel::new(Horizontal, 6);
                    let caption = label(tr(title), "dim-label");
                    caption.set_hexpand(true);
                    row.append(&caption);
                    let spin = gtk::SpinButton::with_range(minimum, maximum, 1.);
                    spin.set_value(value.into());
                    row.append(&spin);
                    self.props.append(&row);
                    let weak = Rc::downgrade(self);
                    spin.connect_value_changed(move |spin| {
                        if let Some(studio) = weak.upgrade() {
                            studio.edit(|p| {
                                let layout = &mut p.pages[page].nodes[index].layout;
                                match field {
                                    "spacing" => layout.spacing = spin.value_as_int(),
                                    "padding" => layout.padding = spin.value_as_int(),
                                    _ => layout.columns = spin.value_as_int() as u32,
                                }
                            });
                        }
                    });
                }
            }
            let expand = gtk::CheckButton::with_label(tr("Expand to available space"));
            expand.set_active(node.layout.expand);
            let weak = Rc::downgrade(self);
            expand.connect_toggled(move |check| {
                if let Some(studio) = weak.upgrade() {
                    studio.edit(|p| p.pages[page].nodes[index].layout.expand = check.is_active());
                }
            });
            self.props.append(&expand);
        }
        let weak = Rc::downgrade(self);
        button(
            &self.props,
            "system-run-symbolic",
            &format!("{} ({})", tr("Events and actions"), node.actions.len()),
            tr("Configure behavior without writing code"),
            move || {
                if let Some(studio) = weak.upgrade() {
                    studio.events_editor(page, index);
                }
            },
        )
        .set_widget_name("object-events");
        if block_visible(node.kind) {
            let weak = Rc::downgrade(self);
            button(
                &self.props,
                "insert-link-symbolic",
                &format!("{} ({})", tr("Data bindings"), node.bindings.len()),
                tr("Connect properties to application variables"),
                move || {
                    if let Some(studio) = weak.upgrade() {
                        studio.bindings_editor(page, index);
                    }
                },
            )
            .set_widget_name("object-bindings");
            let weak = Rc::downgrade(self);
            button(
                &self.props,
                "folder-new-symbolic",
                tr("Save as component"),
                tr("Reuse this element and its children"),
                move || {
                    if let Some(studio) = weak.upgrade() {
                        studio.save_component_dialog();
                    }
                },
            );
        }
    }

    pub fn events_editor(self: &Ui, page: usize, index: usize) -> gtk::Window {
        let node = self.p.borrow().pages[page].nodes[index].clone();
        let (window, body) = dialog(self, "Events and actions", 760, 580);
        body.append(&label(&object_name(&node), "title-2"));
        hint(
            &body,
            "Choose what happens when this object is used. Actions run in the order shown, and share the graph's execution limits.",
        );
        let scroll = gtk::ScrolledWindow::new();
        scroll.set_policy(gtk::PolicyType::Never, gtk::PolicyType::Automatic);
        scroll.set_vexpand(true);
        let rows = Panel::new(Vertical, 8);
        scroll.set_child(Some(&rows));
        body.append(&scroll);
        if node.actions.is_empty() {
            hint(
                &rows,
                "No actions yet. Add an action to connect this object to your application.",
            );
        }
        for (rule_index, rule) in node.actions.iter().enumerate() {
            let card = Panel::new(Vertical, 6);
            card.add_css_class("card");
            padded(&card, 12);
            card.append(&label(
                &format!("{} → {}", tr(rule.event.label()), tr(rule.action.label())),
                "heading",
            ));
            let project = self.p.borrow();
            let target = target_choices(&project, rule.action)
                .into_iter()
                .find(|(id, _)| *id == rule.target)
                .map(|(_, title)| title)
                .unwrap_or_default();
            let source = match rule.source {
                ValueSource::Widget => object_choices(&project)
                    .into_iter()
                    .find(|(id, _)| *id == rule.value)
                    .map(|(_, title)| title)
                    .unwrap_or_default(),
                _ => rule.value.clone(),
            };
            drop(project);
            let detail = label(
                &format!(
                    "{}{}{} · {}: {}",
                    tr("Target"),
                    if target.is_empty() { "" } else { ": " },
                    target,
                    tr(rule.source.label()),
                    source.chars().take(100).collect::<String>()
                ),
                "dim-label",
            );
            detail.set_wrap(true);
            detail.set_max_width_chars(70);
            card.append(&detail);
            let controls = Panel::new(Horizontal, 6);
            card.append(&controls);
            let weak = Rc::downgrade(self);
            let dialog_weak = window.downgrade();
            button(
                &controls,
                "document-edit-symbolic",
                tr("Edit"),
                tr("Edit action"),
                move || {
                    if let Some(studio) = weak.upgrade() {
                        if let Some(window) = dialog_weak.upgrade() {
                            window.close();
                        }
                        studio.action_editor(page, index, Some(rule_index));
                    }
                },
            );
            for (up, icon) in [(true, "go-up-symbolic"), (false, "go-down-symbolic")] {
                let weak = Rc::downgrade(self);
                let dialog_weak = window.downgrade();
                let node_id = node.id.clone();
                let b = button(
                    &controls,
                    icon,
                    "",
                    tr(if up { "Move up" } else { "Move down" }),
                    move || {
                        if let Some(studio) = weak.upgrade() {
                            studio.edit(|project| {
                                if let Some(n) = project
                                    .pages
                                    .get_mut(page)
                                    .and_then(|p| p.nodes.iter_mut().find(|n| n.id == node_id))
                                {
                                    let destination = if up {
                                        rule_index.saturating_sub(1)
                                    } else {
                                        rule_index + 1
                                    };
                                    if destination < n.actions.len() && rule_index < n.actions.len()
                                    {
                                        n.actions.swap(rule_index, destination);
                                    }
                                }
                            });
                            if let Some(window) = dialog_weak.upgrade() {
                                window.close();
                            }
                            studio.inspect();
                            studio.events_editor(page, index);
                        }
                    },
                );
                b.set_sensitive(if up {
                    rule_index > 0
                } else {
                    rule_index + 1 < node.actions.len()
                });
            }
            let weak = Rc::downgrade(self);
            let dialog_weak = window.downgrade();
            let node_id = node.id.clone();
            button(
                &controls,
                "user-trash-symbolic",
                "",
                tr("Remove action"),
                move || {
                    if let Some(studio) = weak.upgrade() {
                        studio.edit(|project| {
                            if let Some(n) = project
                                .pages
                                .get_mut(page)
                                .and_then(|p| p.nodes.iter_mut().find(|n| n.id == node_id))
                            {
                                if rule_index < n.actions.len() {
                                    n.actions.remove(rule_index);
                                }
                            }
                        });
                        if let Some(window) = dialog_weak.upgrade() {
                            window.close();
                        }
                        studio.inspect();
                        studio.events_editor(page, index);
                    }
                },
            );
            rows.append(&card);
        }
        let weak = Rc::downgrade(self);
        let dialog_weak = window.downgrade();
        button(
            &body,
            "list-add-symbolic",
            tr("Add action"),
            tr("Choose an event and its effect"),
            move || {
                if let Some(studio) = weak.upgrade() {
                    if let Some(window) = dialog_weak.upgrade() {
                        window.close();
                    }
                    studio.action_editor(page, index, None);
                }
            },
        )
        .set_widget_name("action-new");
        window.present();
        window
    }

    pub fn action_editor(
        self: &Ui,
        page: usize,
        index: usize,
        rule_index: Option<usize>,
    ) -> gtk::Window {
        let project = self.p.borrow().clone();
        let node = &project.pages[page].nodes[index];
        let events = block_events(node.kind);
        let rule = rule_index
            .and_then(|i| node.actions.get(i).cloned())
            .unwrap_or(ActionRule {
                event: events.first().copied().unwrap_or(EventKind::Open),
                action: ActionKind::Notify,
                target: String::new(),
                source: ValueSource::Literal,
                value: tr("Hello!").into(),
            });
        let (window, body) = dialog(self, "Edit action", 700, 660);
        body.append(&label(&object_name(node), "title-2"));
        body.append(&label(tr("When"), "heading"));
        let event =
            gtk::DropDown::from_strings(&events.iter().map(|v| tr(v.label())).collect::<Vec<_>>());
        event.set_selected(events.iter().position(|v| *v == rule.event).unwrap_or(0) as u32);
        event.set_widget_name("action-event");
        body.append(&event);
        body.append(&label(tr("Do"), "heading"));
        let action = gtk::DropDown::from_strings(&ActionKind::ALL.map(|v| tr(v.label())));
        action.set_selected(
            ActionKind::ALL
                .iter()
                .position(|v| *v == rule.action)
                .unwrap_or(0) as u32,
        );
        action.set_widget_name("action-kind");
        body.append(&action);
        let target_title = label(tr("Target"), "heading");
        body.append(&target_title);
        let targets = Rc::new(RefCell::new(target_choices(&project, rule.action)));
        let target = choices(&targets.borrow());
        choose(&target, &targets.borrow(), &rule.target);
        target.set_widget_name("action-target");
        body.append(&target);
        target.set_visible(!targets.borrow().is_empty());
        target_title.set_visible(!matches!(
            rule.action,
            ActionKind::Notify | ActionKind::CopyText
        ));
        let project_for_targets = project.clone();
        let target_for_action = target.clone();
        let targets_for_action = targets.clone();
        action.connect_selected_notify(move |choice| {
            let previous = selected(&target_for_action, &targets_for_action.borrow());
            let Some(kind) = ActionKind::ALL.get(choice.selected() as usize).copied() else {
                return;
            };
            let next = target_choices(&project_for_targets, kind);
            target_for_action.set_model(Some(&gtk::StringList::new(
                &next
                    .iter()
                    .map(|(_, title)| title.as_str())
                    .collect::<Vec<_>>(),
            )));
            choose(&target_for_action, &next, &previous);
            target_for_action
                .set_visible(!matches!(kind, ActionKind::Notify | ActionKind::CopyText));
            target_title.set_visible(!matches!(kind, ActionKind::Notify | ActionKind::CopyText));
            targets_for_action.replace(next);
        });
        body.append(&label(tr("Value from"), "heading"));
        let source = gtk::DropDown::from_strings(&ValueSource::ALL.map(|v| tr(v.label())));
        source.set_selected(
            ValueSource::ALL
                .iter()
                .position(|v| *v == rule.source)
                .unwrap_or(0) as u32,
        );
        source.set_widget_name("action-source");
        body.append(&source);
        let values = gtk::Stack::new();
        values.set_vhomogeneous(false);
        let literal = gtk::Entry::new();
        literal.set_max_length(65_536);
        literal.set_text(if rule.source == ValueSource::Literal {
            &rule.value
        } else {
            ""
        });
        literal.set_widget_name("action-literal");
        values.add_named(&literal, Some("literal"));
        let objects = object_choices(&project);
        let widget = choices(&objects);
        choose(&widget, &objects, &rule.value);
        widget.set_widget_name("action-widget");
        values.add_named(&widget, Some("widget"));
        let variables: Vec<_> = project
            .variables
            .iter()
            .map(|v| (v.name.clone(), v.name.clone()))
            .collect();
        let variable = choices(&variables);
        choose(&variable, &variables, &rule.value);
        variable.set_widget_name("action-variable");
        values.add_named(&variable, Some("variable"));
        let incoming = label(tr("Uses the value carried by the event."), "dim-label");
        incoming.set_wrap(true);
        values.add_named(&incoming, Some("event"));
        let source_name = |s: ValueSource| match s {
            ValueSource::Literal => "literal",
            ValueSource::Widget => "widget",
            ValueSource::Variable => "variable",
            ValueSource::Event => "event",
        };
        values.set_visible_child_name(source_name(rule.source));
        body.append(&values);
        let stack = values.clone();
        source.connect_selected_notify(move |choice| {
            if let Some(source) = ValueSource::ALL.get(choice.selected() as usize) {
                stack.set_visible_child_name(source_name(*source));
            }
        });
        hint(
            &body,
            "For visibility and enabled state use true or false. Toggle, clear and navigation actions do not need a value.",
        );
        let error = label("", "error");
        error.set_wrap(true);
        error.set_max_width_chars(70);
        error.set_widget_name("action-error");
        body.append(&error);
        let actions = Panel::new(Horizontal, 8);
        body.append(&actions);
        let weak = Rc::downgrade(self);
        let dialog_weak = window.downgrade();
        button(
            &actions,
            "go-previous-symbolic",
            tr("Cancel"),
            tr("Discard this action edit"),
            move || {
                if let Some(window) = dialog_weak.upgrade() {
                    window.close();
                }
                if let Some(studio) = weak.upgrade() {
                    studio.events_editor(page, index);
                }
            },
        );
        let weak = Rc::downgrade(self);
        let dialog_weak = window.downgrade();
        let node_id = node.id.clone();
        button(
            &actions,
            "document-save-symbolic",
            tr("Save action"),
            tr("Apply this event rule"),
            move || {
                let Some(studio) = weak.upgrade() else {
                    return;
                };
                let Some(event) = events.get(event.selected() as usize).copied() else {
                    return;
                };
                let Some(action) = ActionKind::ALL.get(action.selected() as usize).copied() else {
                    return;
                };
                let Some(source) = ValueSource::ALL.get(source.selected() as usize).copied() else {
                    return;
                };
                let value = match source {
                    ValueSource::Event => String::new(),
                    ValueSource::Literal => literal.text().to_string(),
                    ValueSource::Widget => selected(&widget, &objects),
                    ValueSource::Variable => selected(&variable, &variables),
                };
                let rule = ActionRule {
                    event,
                    action,
                    target: selected(&target, &targets.borrow()),
                    source,
                    value,
                };
                let project = studio.p.borrow();
                let Some(node) = project
                    .pages
                    .get(page)
                    .and_then(|p| p.nodes.iter().find(|n| n.id == node_id))
                else {
                    return;
                };
                if let Some(problem) = project.action_error(node, &rule) {
                    error.set_text(&problem);
                    return;
                }
                if rule_index.is_none() && node.actions.len() >= 64 {
                    error.set_text(tr("This object has reached its action limit."));
                    return;
                }
                let mut staged = project.clone();
                drop(project);
                if let Some(node) = staged
                    .pages
                    .get_mut(page)
                    .and_then(|p| p.nodes.iter_mut().find(|n| n.id == node_id))
                {
                    if let Some(rule_index) = rule_index {
                        node.actions[rule_index] = rule;
                    } else {
                        node.actions.push(rule);
                    }
                }
                if let Err(problem) = serde_json::to_string(&staged)
                    .map_err(|error| error.to_string())
                    .and_then(|json| Project::parse(&json))
                {
                    error.set_text(&problem);
                    return;
                }
                studio.edit(|project| *project = staged);
                studio.inspect();
                if let Some(window) = dialog_weak.upgrade() {
                    window.close();
                }
                studio.events_editor(page, index);
            },
        )
        .set_widget_name("action-save");
        window.present();
        window
    }

    pub fn bindings_editor(self: &Ui, page: usize, index: usize) -> gtk::Window {
        let project = self.p.borrow().clone();
        let node = &project.pages[page].nodes[index];
        let (window, body) = dialog(self, "Data bindings", 720, 580);
        body.append(&label(&object_name(node), "title-2"));
        hint(
            &body,
            "A binding keeps an object property synchronized with a variable. Two-way Value bindings also save user changes back to the variable.",
        );
        let scroll = gtk::ScrolledWindow::new();
        scroll.set_vexpand(true);
        let rows = Panel::new(Vertical, 8);
        scroll.set_child(Some(&rows));
        body.append(&scroll);
        let mut controls = Vec::new();
        for property in PropertyKind::ALL {
            if !property_supported(node.kind, property) {
                continue;
            }
            let card = Panel::new(Vertical, 6);
            padded(&card, 12);
            card.add_css_class("card");
            card.append(&label(tr(property.label()), "heading"));
            let mut variables = vec![(String::new(), tr("Not bound").to_owned())];
            variables.extend(
                project
                    .variables
                    .iter()
                    .filter(|variable| {
                        let binding = PropertyBinding {
                            property,
                            variable: variable.name.clone(),
                            two_way: false,
                        };
                        project.binding_error(node, &binding).is_none()
                    })
                    .map(|v| (v.name.clone(), v.name.clone())),
            );
            let choice = choices(&variables);
            choice.set_widget_name(&format!("binding-{}", property.label().to_lowercase()));
            let current = node.bindings.iter().find(|b| b.property == property);
            choose(
                &choice,
                &variables,
                current.map(|b| b.variable.as_str()).unwrap_or(""),
            );
            card.append(&choice);
            let two_way = gtk::CheckButton::with_label(tr("Two-way: save user changes"));
            two_way.set_active(current.is_some_and(|b| b.two_way));
            two_way.set_visible(property == PropertyKind::Value && input_kind(node.kind));
            card.append(&two_way);
            rows.append(&card);
            controls.push((property, choice, variables, two_way));
        }
        if project.variables.is_empty() {
            hint(
                &body,
                "Create variables in the Data workspace, then return here to connect properties.",
            );
        }
        let error = label("", "error");
        error.set_wrap(true);
        error.set_widget_name("binding-error");
        body.append(&error);
        let row = Panel::new(Horizontal, 8);
        body.append(&row);
        let dialog_weak = window.downgrade();
        button(
            &row,
            "window-close-symbolic",
            tr("Cancel"),
            tr("Discard binding edits"),
            move || {
                if let Some(window) = dialog_weak.upgrade() {
                    window.close();
                }
            },
        );
        let weak = Rc::downgrade(self);
        let dialog_weak = window.downgrade();
        let node_id = node.id.clone();
        button(
            &row,
            "document-save-symbolic",
            tr("Save bindings"),
            tr("Apply property bindings"),
            move || {
                let Some(studio) = weak.upgrade() else {
                    return;
                };
                let bindings: Vec<_> = controls
                    .iter()
                    .filter_map(|(property, choice, variables, two_way)| {
                        let variable = selected(choice, variables);
                        (!variable.is_empty()).then(|| PropertyBinding {
                            property: *property,
                            variable,
                            two_way: two_way.is_visible() && two_way.is_active(),
                        })
                    })
                    .collect();
                let project = studio.p.borrow();
                let Some(node) = project
                    .pages
                    .get(page)
                    .and_then(|p| p.nodes.iter().find(|n| n.id == node_id))
                else {
                    return;
                };
                for binding in &bindings {
                    if let Some(problem) = project.binding_error(node, binding) {
                        error.set_text(&problem);
                        return;
                    }
                }
                drop(project);
                studio.edit(|project| {
                    if let Some(node) = project
                        .pages
                        .get_mut(page)
                        .and_then(|p| p.nodes.iter_mut().find(|n| n.id == node_id))
                    {
                        node.bindings = bindings.clone();
                    }
                });
                studio.inspect();
                if let Some(window) = dialog_weak.upgrade() {
                    window.close();
                }
            },
        )
        .set_widget_name("binding-save");
        window.present();
        window
    }
}
