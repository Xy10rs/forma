//! Edit application data definitions without modifying saved runtime values.
use super::*;
use crate::app_data::{ValueKind, Variable};

const KINDS: [ValueKind; 5] = ValueKind::ALL;
const KIND_LABELS: [&str; 5] = ["Text", "Number", "Boolean", "List", "Object"];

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
    note.set_max_width_chars(74);
    body.append(&note);
}

impl Studio {
    pub fn variables(self: &Ui) -> gtk::Window {
        let (window, body) = dialog(self, "Application variables", 760, 560);
        body.append(&label(tr("Application variables"), "title-1"));
        hint(
            &body,
            "Variables are shared by the application's workflows. Choose which values survive a restart.",
        );
        hint(
            &body,
            "Preview data and exported application data are stored separately. Saving a Forma project saves definitions, not runtime records.",
        );
        let scroll = gtk::ScrolledWindow::new();
        scroll.set_policy(gtk::PolicyType::Never, gtk::PolicyType::Automatic);
        scroll.set_vexpand(true);
        let rows = Panel::new(Vertical, 8);
        scroll.set_child(Some(&rows));
        body.append(&scroll);
        let variables = self.p.borrow().variables.clone();
        if variables.is_empty() {
            hint(
                &rows,
                "No variables yet. Add one, then select it in a Read variable, Write variable, or Record list block.",
            );
        }
        for (index, variable) in variables.iter().enumerate() {
            let row = Panel::new(Horizontal, 8);
            padded(&row, 10);
            row.add_css_class("card");
            let details = Panel::new(Vertical, 4);
            details.set_hexpand(true);
            details.append(&label(&variable.name, "heading"));
            let kind = KINDS.iter().position(|k| *k == variable.kind).unwrap_or(0);
            let summary = format!(
                "{} · {}",
                tr(KIND_LABELS[kind]),
                tr(if variable.persistent {
                    "Saved between runs"
                } else {
                    "Session only"
                })
            );
            details.append(&label(&summary, "dim-label"));
            row.append(&details);
            let studio = self.clone();
            let weak = window.downgrade();
            button(
                &row,
                "document-edit-symbolic",
                tr("Edit"),
                tr("Edit this variable"),
                move || {
                    if let Some(window) = weak.upgrade() {
                        window.close();
                    }
                    studio.variable_editor(Some(index));
                },
            );
            let studio = self.clone();
            let weak = window.downgrade();
            let name = variable.name.clone();
            button(
                &row,
                "user-trash-symbolic",
                "",
                tr("Remove variable definition"),
                move || {
                    let used = studio.p.borrow().pages.iter().any(|p| {
                        p.nodes
                            .iter()
                            .any(|n| matches!(n.kind, 24 | 25 | 28) && n.config.variable == name)
                    });
                    if used {
                        studio.msg(tr("This variable is used by a block. Change its binding before removing the definition."));
                        return;
                    }
                    studio.edit(|p| {
                        p.variables.remove(index);
                    });
                    if let Some(window) = weak.upgrade() {
                        window.close();
                    }
                    studio.inspect();
                    studio.variables();
                },
            );
            rows.append(&row);
        }
        let actions = Panel::new(Horizontal, 8);
        body.append(&actions);
        let studio = self.clone();
        let weak = window.downgrade();
        button(
            &actions,
            "list-add-symbolic",
            tr("Add variable"),
            tr("Create a typed application variable"),
            move || {
                if let Some(window) = weak.upgrade() {
                    window.close();
                }
                studio.variable_editor(None);
            },
        )
        .set_widget_name("variable-new");
        hint(
            &body,
            "Removing a definition keeps its saved application data. Initial values apply when no saved value exists.",
        );
        window.present();
        window
    }

    pub fn variable_editor(self: &Ui, index: Option<usize>) -> gtk::Window {
        let existing = index.and_then(|i| self.p.borrow().variables.get(i).cloned());
        let (window, body) = dialog(
            self,
            if existing.is_some() {
                "Edit variable"
            } else {
                "Add variable"
            },
            640,
            550,
        );
        body.append(&label(tr("Name"), "heading"));
        let name = gtk::Entry::new();
        name.set_widget_name("variable-name");
        name.set_max_length(64);
        name.set_placeholder_text(Some("tasks"));
        name.set_text(existing.as_ref().map(|v| v.name.as_str()).unwrap_or(""));
        name.set_editable(existing.is_none());
        body.append(&name);
        hint(
            &body,
            "Use letters, numbers and underscores. Names stay stable so saved values can be found after an update.",
        );
        body.append(&label(tr("Value type"), "heading"));
        let kind = gtk::DropDown::from_strings(&KIND_LABELS.map(tr));
        kind.set_widget_name("variable-type");
        kind.set_selected(
            existing
                .as_ref()
                .and_then(|v| KINDS.iter().position(|k| *k == v.kind))
                .unwrap_or(0) as u32,
        );
        kind.set_sensitive(existing.is_none());
        body.append(&kind);
        body.append(&label(tr("Initial value"), "heading"));
        let value = gtk::TextView::new();
        value.set_widget_name("variable-initial");
        value.set_wrap_mode(gtk::WrapMode::WordChar);
        let initial = existing
            .as_ref()
            .map(|v| crate::app_data::display_value(&v.initial))
            .unwrap_or_default();
        value.buffer().set_text(&initial);
        let scroll = gtk::ScrolledWindow::new();
        scroll.set_min_content_height(130);
        scroll.set_vexpand(true);
        scroll.set_child(Some(&value));
        body.append(&scroll);
        hint(
            &body,
            "Text is entered directly. Lists and objects use JSON. A Record list starts with an empty list: [].",
        );
        let persistent = gtk::CheckButton::with_label(tr("Save between application runs"));
        persistent.set_widget_name("variable-persistent");
        persistent.set_active(existing.as_ref().is_some_and(|v| v.persistent));
        body.append(&persistent);
        let message = label("", "error");
        message.set_widget_name("variable-error");
        message.set_wrap(true);
        message.set_max_width_chars(65);
        body.append(&message);
        let buffer = value.buffer();
        kind.connect_selected_notify(move |choice| {
            if let Some(kind) = KINDS.get(choice.selected() as usize) {
                buffer.set_text(&crate::app_data::display_value(&kind.default_value()));
            }
        });
        let actions = Panel::new(Horizontal, 8);
        body.append(&actions);
        let weak = window.downgrade();
        button(
            &actions,
            "window-close-symbolic",
            tr("Cancel"),
            tr("Discard this variable edit"),
            move || {
                if let Some(window) = weak.upgrade() {
                    window.close();
                }
            },
        );
        let studio = self.clone();
        let weak = window.downgrade();
        button(
            &actions,
            "document-save-symbolic",
            tr("Save variable"),
            tr("Apply the variable definition"),
            move || {
                let Some(kind) = KINDS.get(kind.selected() as usize).copied() else {
                    return;
                };
                let buffer = value.buffer();
                let text = buffer.text(&buffer.start_iter(), &buffer.end_iter(), false);
                let initial = match crate::app_data::parse_value(kind, &text) {
                    Ok(initial) => initial,
                    Err(error) => {
                        message.set_text(&error);
                        return;
                    }
                };
                let variable = Variable {
                    name: name.text().trim().into(),
                    kind,
                    initial,
                    persistent: persistent.is_active(),
                };
                let mut definitions = studio.p.borrow().variables.clone();
                if let Some(index) = index {
                    if let Some(slot) = definitions.get_mut(index) {
                        *slot = variable;
                    } else {
                        return;
                    }
                } else {
                    definitions.push(variable);
                }
                if let Err(error) = crate::app_data::validate_definitions(&definitions) {
                    message.set_text(&error);
                    return;
                }
                for node in studio.p.borrow().pages.iter().flat_map(|page| &page.nodes) {
                    if node.kind == 28 && definitions.iter().any(|v| v.name == node.config.variable)
                    {
                        if let Some(error) = variable_reference_error(node, &definitions) {
                            message.set_text(tr(error));
                            return;
                        }
                    }
                }
                studio.edit(|p| p.variables = definitions);
                studio.inspect();
                studio.msg(tr("Variable saved"));
                if let Some(window) = weak.upgrade() {
                    window.close();
                }
                studio.variables();
            },
        )
        .set_widget_name("variable-save");
        window.present();
        window
    }
}
