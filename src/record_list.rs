//! A small editable record collection. The caller owns storage and commits an
//! action before refreshing this view, so a failed save never changes the UI's
//! accepted data.
use crate::app_data::{Record, decode_records};
use crate::i18n::tr;
use crate::model::Node;
use gtk::prelude::*;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

#[derive(Clone, Debug)]
pub enum RecordAction {
    Add(String),
    Edit { id: String, text: String },
    Remove { id: String },
    SetDone { id: String, done: bool },
}

pub type ActionCallback = Rc<dyn Fn(RecordAction) -> Result<(), String>>;

pub struct RecordList {
    pub widget: gtk::Box,
    editor: gtk::Box,
    input: gtk::Entry,
    rows: gtk::ListBox,
    filter: gtk::DropDown,
    count: gtk::Label,
    error: gtk::Label,
    records: RefCell<Vec<Record>>,
    action: ActionCallback,
    prefix: String,
    read_only: Cell<bool>,
}

impl RecordList {
    pub fn new(node: &Node, page: usize, index: usize, action: ActionCallback) -> Rc<Self> {
        let widget = gtk::Box::new(gtk::Orientation::Vertical, 10);
        let caption = gtk::Label::new(Some(&node.text));
        caption.set_xalign(0.);
        caption.add_css_class("heading");
        widget.append(&caption);

        let editor = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        let input = gtk::Entry::new();
        input.set_placeholder_text(Some(tr("Add a record")));
        input.set_widget_name(&format!("forma-record-input-{page}-{index}"));
        input.set_hexpand(true);
        input.set_width_chars(12);
        input.set_max_length(4096);
        let add = gtk::Button::with_label(tr("Add"));
        add.set_widget_name(&format!("forma-record-add-{page}-{index}"));
        add.add_css_class("suggested-action");
        editor.append(&input);
        editor.append(&add);
        widget.append(&editor);

        let filter = gtk::DropDown::from_strings(&[
            tr("All records"),
            tr("Active records"),
            tr("Completed records"),
        ]);
        filter.set_widget_name(&format!("forma-record-filter-{page}-{index}"));
        filter.set_tooltip_text(Some(tr("Filter records")));
        widget.append(&filter);

        let count = gtk::Label::new(None);
        count.set_widget_name(&format!("forma-record-count-{page}-{index}"));
        count.set_xalign(0.);
        count.add_css_class("dim-label");
        widget.append(&count);

        let rows = gtk::ListBox::new();
        rows.set_widget_name(&format!("forma-record-rows-{page}-{index}"));
        rows.set_selection_mode(gtk::SelectionMode::None);
        rows.add_css_class("boxed-list");
        let scroll = gtk::ScrolledWindow::builder()
            .min_content_height(180)
            .hexpand(true)
            .vexpand(true)
            .hscrollbar_policy(gtk::PolicyType::Never)
            .build();
        scroll.set_child(Some(&rows));
        widget.append(&scroll);

        let error = gtk::Label::new(None);
        error.set_widget_name(&format!("forma-record-error-{page}-{index}"));
        error.set_wrap(true);
        error.set_xalign(0.);
        error.set_selectable(true);
        error.add_css_class("error");
        error.set_visible(false);
        widget.append(&error);
        crate::appearance::apply(widget.upcast_ref(), node);

        let list = Rc::new(Self {
            widget,
            editor,
            input,
            rows,
            filter,
            count,
            error,
            records: RefCell::new(Vec::new()),
            action,
            prefix: format!("forma-record-{page}-{index}"),
            read_only: Cell::new(false),
        });
        let weak = Rc::downgrade(&list);
        add.connect_clicked(move |_| {
            if let Some(list) = weak.upgrade() {
                list.add();
            }
        });
        let weak = Rc::downgrade(&list);
        list.input.connect_activate(move |_| {
            if let Some(list) = weak.upgrade() {
                list.add();
            }
        });
        let weak = Rc::downgrade(&list);
        list.filter.connect_selected_notify(move |_| {
            if let Some(list) = weak.upgrade() {
                list.render();
            }
        });
        list.render();
        list
    }

    pub fn refresh(self: &Rc<Self>, value: &serde_json::Value) -> Result<(), String> {
        let records = decode_records(value)?;
        if *self.records.borrow() != records {
            *self.records.borrow_mut() = records;
            self.render();
        }
        Ok(())
    }

    pub fn show_error(&self, message: &str) {
        self.error.set_text(message);
        self.error.set_visible(!message.is_empty());
    }

    pub fn set_read_only(self: &Rc<Self>, message: &str) {
        self.read_only.set(true);
        self.editor.set_sensitive(false);
        self.render();
        // Keep filtering and scrolling available.
        self.show_error(message);
    }

    fn run(&self, action: RecordAction) -> bool {
        match (self.action)(action) {
            Ok(()) => {
                self.show_error("");
                true
            }
            Err(error) => {
                self.show_error(&error);
                false
            }
        }
    }

    fn add(&self) {
        if self.run(RecordAction::Add(self.input.text().to_string())) {
            self.input.set_text("");
        }
    }

    fn render(self: &Rc<Self>) {
        while let Some(row) = self.rows.first_child() {
            self.rows.remove(&row);
        }
        let records = self.records.borrow().clone();
        let completed = records.iter().filter(|record| record.done).count();
        self.count.set_text(&crate::i18n::format(
            "{} active · {} completed · {} total",
            &[
                &(records.len() - completed).to_string(),
                &completed.to_string(),
                &records.len().to_string(),
            ],
        ));
        let selected = self.filter.selected();
        let mut visible = 0;
        for record in records.iter().filter(|record| match selected {
            1 => !record.done,
            2 => record.done,
            _ => true,
        }) {
            visible += 1;
            let content = gtk::Box::new(gtk::Orientation::Horizontal, 8);
            content.set_margin_start(8);
            content.set_margin_end(8);
            content.set_margin_top(8);
            content.set_margin_bottom(8);
            let done = gtk::CheckButton::new();
            done.set_widget_name(&format!("{}-{}-done", self.prefix, record.id));
            done.set_tooltip_text(Some(tr("Mark record as completed")));
            done.set_active(record.done);
            content.append(&done);
            let text = gtk::Entry::new();
            text.set_widget_name(&format!("{}-{}-text", self.prefix, record.id));
            text.set_text(&record.text);
            text.set_hexpand(true);
            text.set_width_chars(12);
            text.set_max_length(4096);
            text.set_tooltip_text(Some(tr("Edit record, then press Enter or Save")));
            content.append(&text);
            let save = gtk::Button::from_icon_name("document-save-symbolic");
            save.set_widget_name(&format!("{}-{}-save", self.prefix, record.id));
            save.set_tooltip_text(Some(tr("Save record")));
            content.append(&save);
            let delete = gtk::Button::from_icon_name("edit-delete-symbolic");
            delete.set_widget_name(&format!("{}-{}-delete", self.prefix, record.id));
            delete.set_tooltip_text(Some(tr("Delete record")));
            content.append(&delete);
            content.set_sensitive(!self.read_only.get());
            self.rows.append(&content);

            let weak = Rc::downgrade(self);
            let id = record.id.clone();
            let guard = Cell::new(false);
            done.connect_toggled(move |button| {
                if guard.replace(true) {
                    return;
                }
                if let Some(list) = weak.upgrade() {
                    let state = button.is_active();
                    if !list.run(RecordAction::SetDone {
                        id: id.clone(),
                        done: state,
                    }) {
                        button.set_active(!state);
                    }
                }
                guard.set(false);
            });
            let weak = Rc::downgrade(self);
            let id = record.id.clone();
            let editor = text.clone();
            save.connect_clicked(move |_| {
                if let Some(list) = weak.upgrade() {
                    list.run(RecordAction::Edit {
                        id: id.clone(),
                        text: editor.text().to_string(),
                    });
                }
            });
            let weak = Rc::downgrade(self);
            let id = record.id.clone();
            text.connect_activate(move |entry| {
                if let Some(list) = weak.upgrade() {
                    list.run(RecordAction::Edit {
                        id: id.clone(),
                        text: entry.text().to_string(),
                    });
                }
            });
            let weak = Rc::downgrade(self);
            let id = record.id.clone();
            delete.connect_clicked(move |_| {
                if let Some(list) = weak.upgrade() {
                    list.run(RecordAction::Remove { id: id.clone() });
                }
            });
        }
        if visible == 0 {
            let empty = gtk::Label::new(Some(tr(if records.is_empty() {
                "No records yet. Add one above."
            } else {
                "No records match this filter."
            })));
            empty.set_margin_top(16);
            empty.set_margin_bottom(16);
            empty.add_css_class("dim-label");
            self.rows.append(&empty);
        }
    }
}
