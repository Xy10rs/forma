//! The guided workflow around the graph: start, find, inspect, and test.
use super::*;
use std::collections::VecDeque;

fn window(studio: &Studio, title: &str, width: i32, height: i32) -> (gtk::Window, Panel) {
    let window = gtk::Window::builder()
        .title(tr(title))
        .transient_for(&studio.w)
        .default_width(width)
        .default_height(height)
        .build();
    let body = Panel::new(Vertical, 12);
    padded(&body, 20);
    window.set_child(Some(&body));
    (window, body)
}

fn result_button(panel: &Panel, icon: &str, text: &str, action: impl Fn() + 'static) {
    let button = gtk::Button::new();
    let row = Panel::new(Horizontal, 10);
    padded(&row, 8);
    row.append(&gtk::Image::from_icon_name(icon));
    let caption = label(text, "body");
    caption.set_wrap(true);
    caption.set_max_width_chars(70);
    caption.set_hexpand(true);
    row.append(&caption);
    button.set_child(Some(&row));
    button.connect_clicked(move |_| action());
    panel.append(&button);
}

impl Studio {
    pub fn valid_snapshot(&self) -> bool {
        let result = serde_json::to_string(&*self.p.borrow())
            .map_err(|e| e.to_string())
            .and_then(|json| Project::parse(&json));
        match result {
            Ok(_) => true,
            Err(error) => {
                let (dialog, body) = window(self, "Fix project settings", 520, 180);
                let message = label(&error, "body");
                message.set_wrap(true);
                message.set_selectable(true);
                body.append(&message);
                body.append(&label(
                    tr("Review the block settings, then try again."),
                    "dim-label",
                ));
                dialog.present();
                false
            }
        }
    }
    pub fn block_library(self: &Ui, panel: &Panel) {
        let search = gtk::SearchEntry::new();
        search.set_placeholder_text(Some(tr("Find a block…")));
        search.set_tooltip_text(Some(tr("Search blocks by name or purpose")));
        panel.append(&search);
        let mut rows = Vec::new();
        let mut sections = Vec::new();
        for (title, kinds) in [
            ("Containers", vec![29, 30, 31, 32, 39]),
            (
                "Interface",
                vec![
                    1, 2, 7, 9, 18, 19, 20, 21, 23, 28, 33, 34, 35, 36, 37, 38, 40, 41, 42,
                ],
            ),
            ("Text and data", vec![12, 13, 14, 22, 24, 25, 27]),
            ("Logic and events", vec![0, 3, 4, 15, 16, 17, 26]),
            ("System and code", vec![5, 6, 8, 10, 11]),
        ] {
            let title = label(tr(title), "section");
            title.set_margin_top(16);
            panel.append(&title);
            let mut buttons = Vec::new();
            for kind in kinds {
                let weak = Rc::downgrade(self);
                let b = button(
                    panel,
                    block_icon(kind),
                    tr(BLOCKS[kind]),
                    tr(block_help(kind)),
                    move || {
                        if let Some(studio) = weak.upgrade() {
                            studio.add(kind);
                        }
                    },
                );
                let text = format!(
                    "{} {} {}",
                    BLOCKS[kind],
                    tr(BLOCKS[kind]),
                    tr(block_help(kind))
                )
                .to_lowercase();
                rows.push((b.clone(), text));
                buttons.push(b);
            }
            sections.push((title, buttons));
        }
        search.connect_search_changed(move |entry| {
            let query = entry.text().trim().to_lowercase();
            for (button, text) in &rows {
                button.set_visible(query.is_empty() || text.contains(&query));
            }
            for (heading, buttons) in &sections {
                heading.set_visible(buttons.iter().any(|b| b.is_visible()));
            }
        });
    }

    pub fn gallery(self: &Ui, add_page: bool) -> gtk::Window {
        let (dialog, body) = window(
            self,
            if add_page {
                "Add a workflow"
            } else {
                "Start with a useful tool"
            },
            820,
            640,
        );
        dialog.set_modal(true);
        body.append(&label(
            tr(if add_page {
                "Add a workflow"
            } else {
                "What would you like to build?"
            }),
            "title-1",
        ));
        let intro = label(
            tr(
                "Choose a working example, change its blocks, and preview the result. Each workflow becomes a tab in your application.",
            ),
            "dim-label",
        );
        intro.set_wrap(true);
        body.append(&intro);
        let search = gtk::SearchEntry::new();
        search.set_placeholder_text(Some(tr("Search templates…")));
        body.append(&search);
        let scroll = gtk::ScrolledWindow::new();
        scroll.set_vexpand(true);
        scroll.set_policy(gtk::PolicyType::Never, gtk::PolicyType::Automatic);
        let cards = Panel::new(Vertical, 6);
        scroll.set_child(Some(&cards));
        body.append(&scroll);
        let studio_template = templates::CATALOG.len() + SCHEME_NAMES.len();
        let default_template = if add_page { 10 } else { studio_template };
        let selected = Rc::new(Cell::new(Some(default_template)));
        let mut choices = Vec::new();
        let language = i18n::language().to_owned();
        let catalog = templates::catalog(&language);
        let mut descriptions: Vec<(String, String)> = catalog
            .iter()
            .map(|t| {
                (
                    t.title.into(),
                    format!("{} · {}", t.category, t.description),
                )
            })
            .collect();
        for i in 0..SCHEME_NAMES.len() {
            descriptions.push((
                i18n::in_language(&language, SCHEME_NAMES[i]).into(),
                i18n::in_language(&language, SCHEME_HELP[i]).into(),
            ));
        }
        if !add_page {
            descriptions.push((tr("Studio project").into(), tr("A complete two-screen workspace: nested interface, saved data, visual actions, property bindings and a reusable component.").into()));
        }
        let mut previous_new: Option<gtk::Button> = None;
        for (index, (title, description)) in descriptions.into_iter().enumerate() {
            let card = gtk::Button::new();
            card.add_css_class("template-card");
            let content = Panel::new(Vertical, 4);
            padded(&content, 10);
            content.append(&label(&title, "heading"));
            let description_label = label(&description, "dim-label");
            description_label.set_wrap(true);
            description_label.set_max_width_chars(70);
            content.append(&description_label);
            card.set_child(Some(&content));
            card.set_widget_name(&format!("template-{index}"));
            if index == default_template {
                card.add_css_class("suggested-action");
            }
            if index == studio_template {
                cards.prepend(&card);
            } else if (10..templates::CATALOG.len()).contains(&index) {
                cards.insert_child_after(&card, previous_new.as_ref());
                previous_new = Some(card.clone());
            } else {
                cards.append(&card);
            }
            choices.push((card, format!("{title} {description}").to_lowercase()));
        }
        for (index, (card, _)) in choices.iter().enumerate() {
            let siblings: Vec<_> = choices.iter().map(|(c, _)| c.downgrade()).collect();
            let selected = selected.clone();
            card.connect_clicked(move |_| {
                selected.set(Some(index));
                for (i, card) in siblings.iter().enumerate() {
                    if let Some(card) = card.upgrade() {
                        if i == index {
                            card.add_css_class("suggested-action");
                        } else {
                            card.remove_css_class("suggested-action");
                        }
                    }
                }
            });
        }
        let row = Panel::new(Horizontal, 8);
        body.append(&row);
        let kind = gtk::DropDown::from_strings(&TYPES.map(tr));
        kind.set_widget_name("create-kind");
        kind.set_selected(1);
        if !add_page {
            row.append(&kind);
        }
        let name = gtk::Entry::new();
        name.set_placeholder_text(Some(tr("Name (optional)")));
        name.set_max_length(120);
        name.set_hexpand(true);
        row.append(&name);
        let weak = dialog.downgrade();
        let studio = self.clone();
        let selected_for_create = selected.clone();
        let create = button(
            &row,
            "list-add-symbolic",
            tr(if add_page {
                "Add workflow"
            } else {
                "Create project"
            }),
            tr("Open the selected template"),
            move || {
                let Some(index) = selected_for_create.get() else {
                    return;
                };
                let language = if add_page {
                    studio.p.borrow().language.clone()
                } else {
                    i18n::language().into()
                };
                if !add_page && index == studio_template {
                    let mut project = studio_demo::create(&language);
                    project.kind = kind.selected() as usize;
                    let custom_name = name.text().trim().to_owned();
                    if !custom_name.is_empty() {
                        project.name = custom_name;
                    }
                    let next = studio.clone();
                    studio.confirm(move || {
                        next.reset(project.clone(), None);
                        next.workspace.set_visible_child_name("design");
                    });
                    if let Some(dialog) = weak.upgrade() {
                        dialog.close();
                    }
                    return;
                }
                let mut page = if index < templates::CATALOG.len() {
                    templates::create(index, &language)
                } else {
                    Page::template_in(index - templates::CATALOG.len(), &language)
                };
                let custom_name = name.text().trim().to_owned();
                if !custom_name.is_empty() {
                    page.name = custom_name;
                }
                if add_page {
                    let project = studio.p.borrow();
                    if project.pages.len() >= 128
                        || project.object_count() + page.nodes.len() > 10_000
                    {
                        studio.msg(tr("The project has reached its graph or block limit."));
                        return;
                    }
                    let mut staged = project.clone();
                    drop(project);
                    templates::attach_variables(index, &mut staged, &mut page);
                    let next_page = staged.pages.len();
                    staged.pages.push(page);
                    if let Err(error) = serde_json::to_string(&staged)
                        .map_err(|error| error.to_string())
                        .and_then(|json| Project::parse(&json))
                    {
                        studio.msg(&error);
                        return;
                    }
                    studio.edit(|project| *project = staged);
                    studio.page.set(next_page);
                    studio.select(None);
                    studio.refresh();
                    studio.fit_graph();
                } else {
                    let mut project = Project::new_in(kind.selected() as usize, false, &language);
                    templates::attach_variables(index, &mut project, &mut page);
                    project.name = page.name.clone();
                    project.pages = vec![page];
                    let next = studio.clone();
                    studio.confirm(move || {
                        next.reset(project.clone(), None);
                        next.fit_graph();
                    });
                }
                if let Some(dialog) = weak.upgrade() {
                    dialog.close();
                }
            },
        );
        create.set_widget_name("create-template");
        create.add_css_class("primary");
        let create_weak = create.downgrade();
        search.connect_search_changed(move |search| {
            let query = search.text().to_lowercase();
            for (card, text) in &choices {
                card.set_visible(text.contains(query.trim()));
            }
            let visible_selection = selected.get().filter(|&i| choices[i].0.is_visible());
            let next = visible_selection
                .or_else(|| choices.iter().position(|(card, _)| card.is_visible()));
            selected.set(next);
            for (i, (card, _)) in choices.iter().enumerate() {
                if next == Some(i) {
                    card.add_css_class("suggested-action");
                } else {
                    card.remove_css_class("suggested-action");
                }
            }
            if let Some(create) = create_weak.upgrade() {
                create.set_sensitive(next.is_some());
            }
        });
        dialog.present();
        dialog
    }

    pub fn page_configuration(self: &Ui, page: usize) {
        self.props
            .append(&label(tr("Application layout"), "heading"));
        let choices = gtk::DropDown::from_strings(&[
            tr("Free placement"),
            tr("Vertical flow"),
            tr("Horizontal flow"),
        ]);
        choices.set_selected(self.p.borrow().pages[page].layout_mode as u32);
        let weak = Rc::downgrade(self);
        choices.connect_selected_notify(move |choice| {
            if let Some(studio) = weak.upgrade() {
                studio.edit(|p| p.pages[page].layout_mode = choice.selected() as usize);
            }
        });
        self.props.append(&choices);
        let hint = label(
            tr(
                "Flow layouts adapt to the window. Vertical flow follows top-to-bottom positions; horizontal flow follows left-to-right positions. Use Layout to change the order.",
            ),
            "dim-label",
        );
        hint.set_wrap(true);
        hint.set_max_width_chars(28);
        self.props.append(&hint);
        let weak = Rc::downgrade(self);
        button(
            &self.props,
            "edit-copy-symbolic",
            tr("Duplicate workflow"),
            tr("Copy this graph and its connections"),
            move || {
                if let Some(studio) = weak.upgrade() {
                    studio.duplicate_page();
                }
            },
        );
    }

    pub fn block_configuration(self: &Ui, page: usize, index: usize, node: &Node) {
        let kind = node.kind;
        if kind >= 12 {
            self.props.append(&label(tr("Behavior"), "heading"));
        }
        if matches!(kind, 12 | 14 | 15 | 26 | 27) {
            let operations: &[&str] = match kind {
                12 => &[
                    "trim",
                    "uppercase",
                    "lowercase",
                    "reverse",
                    "length",
                    "words",
                ],
                14 => &["add", "subtract", "multiply", "divide", "round", "abs"],
                26 => &[
                    "equals",
                    "not_equals",
                    "contains",
                    "not_contains",
                    "greater",
                    "less",
                    "is_empty",
                    "is_not_empty",
                ],
                27 => &["add", "subtract", "multiply", "divide"],
                _ => &["contains", "not_contains"],
            };
            let choice =
                gtk::DropDown::from_strings(&operations.iter().map(|s| tr(s)).collect::<Vec<_>>());
            choice.set_selected(
                operations
                    .iter()
                    .position(|s| *s == node.config.operation)
                    .unwrap_or(0) as u32,
            );
            let operations: Vec<String> = operations.iter().map(|s| (*s).into()).collect();
            let weak = Rc::downgrade(self);
            choice.connect_selected_notify(move |choice| {
                if let Some(studio) = weak.upgrade() {
                    studio.edit(|p| {
                        p.pages[page].nodes[index].config.operation =
                            operations[choice.selected() as usize].clone()
                    });
                }
            });
            self.props.append(&choice);
        }
        let fields: Vec<(&str, &str, f64, f64, f64, f64)> = match kind {
            14 => vec![("Operand", "number", node.config.number, -1e9, 1e9, 0.1)],
            26 => vec![(
                "Numeric comparison",
                "number",
                node.config.number,
                -1e9,
                1e9,
                0.1,
            )],
            16 => vec![
                ("Start value", "minimum", node.config.minimum, -1e9, 1e9, 1.),
                ("Increment", "step", node.config.step, 0.001, 1e6, 1.),
            ],
            17 => vec![(
                "Delay (milliseconds)",
                "delay_ms",
                f64::from(node.config.delay_ms),
                0.,
                60000.,
                100.,
            )],
            18 | 20 | 35 => vec![
                ("Minimum", "minimum", node.config.minimum, -1e9, 1e9, 1.),
                ("Maximum", "maximum", node.config.maximum, -1e9, 1e9, 1.),
            ],
            23 | 28 => vec![(
                "Maximum list items",
                "max_items",
                node.config.max_items as f64,
                1.,
                1000.,
                1.,
            )],
            _ => vec![],
        };
        let mut fields = fields;
        if matches!(kind, 18 | 35) {
            fields.push(("Step", "step", node.config.step, 0.001, 1e6, 0.1));
            fields.push(("Initial value", "number", node.config.number, -1e9, 1e9, 1.));
        }
        for (title, field, value, minimum, maximum, step) in fields {
            self.props.append(&label(tr(title), "dim-label"));
            let spin = gtk::SpinButton::with_range(minimum, maximum, step);
            spin.set_digits(if matches!(field, "delay_ms" | "max_items") {
                0
            } else {
                3
            });
            spin.set_value(value);
            let weak = Rc::downgrade(self);
            spin.connect_value_changed(move |spin| {
                if let Some(studio) = weak.upgrade() {
                    studio.edit(|p| {
                        let c = &mut p.pages[page].nodes[index].config;
                        match field {
                            "number" => c.number = spin.value(),
                            "minimum" => c.minimum = spin.value(),
                            "maximum" => c.maximum = spin.value(),
                            "step" => c.step = spin.value(),
                            "delay_ms" => c.delay_ms = spin.value_as_int() as u32,
                            "max_items" => c.max_items = spin.value_as_int() as usize,
                            _ => {}
                        }
                    });
                }
            });
            self.props.append(&spin);
        }
        if kind == 41 {
            self.field("Link URL", &node.config.url, move |project, value| {
                project.pages[page].nodes[index].config.url = value
            });
        }
        if matches!(kind, 24 | 25 | 28) {
            self.props.append(&label(tr("Variable"), "dim-label"));
            let definitions = self.p.borrow().variables.clone();
            let names: Vec<_> = definitions
                .iter()
                .filter(|v| kind != 28 || v.kind == crate::app_data::ValueKind::List)
                .map(|v| v.name.clone())
                .collect();
            let mut titles = vec![tr("Select a variable").to_owned()];
            titles.extend(names.iter().cloned());
            let choices =
                gtk::DropDown::from_strings(&titles.iter().map(String::as_str).collect::<Vec<_>>());
            choices.set_widget_name("block-variable");
            choices.set_selected(
                names
                    .iter()
                    .position(|name| *name == node.config.variable)
                    .map(|i| i as u32 + 1)
                    .unwrap_or(0),
            );
            let weak = Rc::downgrade(self);
            choices.connect_selected_notify(move |choice| {
                if let Some(studio) = weak.upgrade() {
                    let value = choice
                        .selected()
                        .checked_sub(1)
                        .and_then(|i| names.get(i as usize))
                        .cloned()
                        .unwrap_or_default();
                    studio.edit(|p| p.pages[page].nodes[index].config.variable = value);
                }
            });
            self.props.append(&choices);
            let studio = self.clone();
            button(
                &self.props,
                "document-properties-symbolic",
                tr("Application variables"),
                tr("Define data and choose what is saved"),
                move || {
                    studio.variables();
                },
            );
            let hint = label(
                tr(if kind == 28 {
                    "Choose a List variable with an empty initial list []. Entries can be edited, completed, filtered and removed. The variable controls whether they are saved."
                } else if kind == 24 {
                    "Emits the current value when the window opens, when the variable changes, and when a signal reaches this block."
                } else {
                    "Converts input to the variable type and saves it. The output emits the accepted value; failures use the Error output."
                }),
                "dim-label",
            );
            hint.set_wrap(true);
            hint.set_max_width_chars(27);
            self.props.append(&hint);
        }
        if matches!(kind, 26 | 27) {
            let hint = label(
                tr(if kind == 26 {
                    "Matching values follow Yes; other values follow No. Text comparisons use the value above, numeric comparisons use Numeric comparison."
                } else {
                    "Connect numbers to A and B, then a button to Run. A and B remember their latest values; Run performs the calculation."
                }),
                "dim-label",
            );
            hint.set_wrap(true);
            hint.set_max_width_chars(27);
            self.props.append(&hint);
        }
        if kind == 19 {
            self.props
                .append(&label(tr("Options (one per line)"), "dim-label"));
            let text = gtk::TextView::new();
            text.set_wrap_mode(gtk::WrapMode::WordChar);
            text.buffer().set_text(&node.config.options.join("\n"));
            let scroll = gtk::ScrolledWindow::new();
            scroll.set_min_content_height(110);
            scroll.set_child(Some(&text));
            self.props.append(&scroll);
            let weak = Rc::downgrade(self);
            text.buffer().connect_changed(move |buffer| {
                let value = buffer.text(&buffer.start_iter(), &buffer.end_iter(), false);
                if let Some(studio) = weak.upgrade() {
                    studio.edit(|p| {
                        p.pages[page].nodes[index].config.options =
                            value.lines().map(str::to_owned).collect()
                    });
                }
            });
        }
        if matches!(kind, 13 | 15 | 16 | 17 | 22 | 23) {
            let hint = label(
                tr(match kind {
                    13 => "Use {value} wherever the incoming text should appear.",
                    15 => {
                        "Choose whether to keep values that contain or do not contain the text above. Matching is case-sensitive."
                    }
                    16 => {
                        "Each signal increments the counter. Send reset to return to the start value."
                    }
                    17 => {
                        "Delays signals without freezing the interface. Pending events are limited."
                    }
                    22 => {
                        "Use a JSON Pointer such as /user/name or /items/0. Leave empty for the whole value."
                    }
                    _ => {
                        "Each signal appends an item. Send clear to empty the list. Items last for this session."
                    }
                }),
                "dim-label",
            );
            hint.set_wrap(true);
            hint.set_max_width_chars(27);
            self.props.append(&hint);
        }
    }

    pub fn connection_picker(self: &Ui, page_index: usize, node_index: usize, page: &Page) {
        let source_kind = page.nodes[node_index].kind;
        let outlets = block_outlets(source_kind);
        if outlets.is_empty() {
            return;
        }
        let mut candidates = Vec::new();
        for (index, node) in page.nodes.iter().enumerate() {
            if index == node_index {
                continue;
            }
            for &inlet in block_inlets(node.kind) {
                candidates.push((
                    index,
                    inlet,
                    format!(
                        "#{} · {} · {} · {}",
                        index + 1,
                        tr(BLOCKS[node.kind]),
                        tr(inlet.label()),
                        node.text.chars().take(20).collect::<String>()
                    ),
                ));
            }
        }
        if candidates.is_empty() {
            return;
        }
        self.props.append(&label(tr("Output"), "dim-label"));
        let output =
            gtk::DropDown::from_strings(&outlets.iter().map(|o| tr(o.label())).collect::<Vec<_>>());
        output.set_widget_name("connection-output");
        self.props.append(&output);
        self.props
            .append(&label(tr("Destination and input"), "dim-label"));
        let choice = gtk::DropDown::from_strings(
            &candidates
                .iter()
                .map(|(_, _, text)| text.as_str())
                .collect::<Vec<_>>(),
        );
        choice.set_widget_name("connection-input");
        self.props.append(&choice);
        let weak = Rc::downgrade(self);
        button(
            &self.props,
            "insert-link-symbolic",
            tr("Connect to selected block"),
            tr("Create a connection without dragging"),
            move || {
                if let Some(studio) = weak.upgrade() {
                    let Some(&(target, inlet, _)) = candidates.get(choice.selected() as usize)
                    else {
                        return;
                    };
                    let Some(&outlet) = outlets.get(output.selected() as usize) else {
                        return;
                    };
                    let mut result = Ok(());
                    studio.edit(|p| {
                        result =
                            p.pages[page_index].connect_ports(node_index, outlet, target, inlet)
                    });
                    studio.msg(
                        &result
                            .err()
                            .unwrap_or_else(|| tr("Connection added").into()),
                    );
                    studio.inspect();
                }
            },
        )
        .set_widget_name("connection-add");
    }

    pub fn focus_node(self: &Ui, page: usize, node: Option<usize>) {
        if page >= self.p.borrow().pages.len() {
            return;
        }
        self.page.set(page);
        let node = node.filter(|i| *i < self.p.borrow().pages[page].nodes.len());
        self.select(node);
        self.sidebar();
        if let Some(i) = node {
            let p = self.p.borrow();
            let n = &p.pages[page].nodes[i];
            let z = self.zoom.get();
            self.scroll
                .hadjustment()
                .clamp_page(n.x * z, (n.x + 210.) * z);
            self.scroll
                .vadjustment()
                .clamp_page(n.y * z, (n.y + 104.) * z);
        }
    }

    pub fn find_blocks(self: &Ui) {
        let (dialog, body) = window(self, "Find in project", 650, 540);
        let query = gtk::SearchEntry::new();
        query.set_placeholder_text(Some(tr("Find a workflow, block, value, group, or code…")));
        body.append(&query);
        let scroll = gtk::ScrolledWindow::new();
        scroll.set_vexpand(true);
        let results = Panel::new(Vertical, 5);
        scroll.set_child(Some(&results));
        body.append(&scroll);
        let weak = Rc::downgrade(self);
        let populate = Rc::new(move |text: &str| {
            clear(&results);
            let Some(studio) = weak.upgrade() else {
                return;
            };
            let project = studio.p.borrow();
            let hits = workflow::search(&project, text);
            results.append(&label(
                &i18n::format("{} matches", &[&hits.len().to_string()]),
                "dim-label",
            ));
            for hit in hits.into_iter().take(250) {
                let page = &project.pages[hit.page];
                let title = match hit.node {
                    Some(i) => format!(
                        "{} / #{} · {} · {}",
                        page.name,
                        i + 1,
                        tr(BLOCKS[page.nodes[i].kind]),
                        page.nodes[i].text.chars().take(60).collect::<String>()
                    ),
                    None => page.name.clone(),
                };
                let weak = Rc::downgrade(&studio);
                result_button(&results, "edit-find-symbolic", &title, move || {
                    if let Some(studio) = weak.upgrade() {
                        studio.focus_node(hit.page, hit.node);
                    }
                });
            }
        });
        populate("");
        query.connect_search_changed(move |query| populate(&query.text()));
        dialog.present();
        query.grab_focus();
    }

    pub fn validate_project(self: &Ui) {
        let (dialog, body) = window(self, "Project check", 720, 560);
        body.append(&label(tr("Check before you build"), "title-2"));
        let scroll = gtk::ScrolledWindow::new();
        scroll.set_vexpand(true);
        let results = Panel::new(Vertical, 8);
        scroll.set_child(Some(&results));
        body.append(&scroll);
        let weak = Rc::downgrade(self);
        let refresh = Rc::new(move || {
            clear(&results);
            let Some(studio) = weak.upgrade() else {
                return;
            };
            let project = studio.p.borrow();
            let issues = workflow::inspect(&project);
            let errors = issues
                .iter()
                .filter(|i| matches!(i.severity, workflow::Severity::Error))
                .count();
            let warnings = issues
                .iter()
                .filter(|i| matches!(i.severity, workflow::Severity::Warning))
                .count();
            results.append(&label(
                &i18n::format(
                    "{} errors · {} suggestions",
                    &[&errors.to_string(), &warnings.to_string()],
                ),
                "heading",
            ));
            if issues.is_empty() {
                results.append(&label(
                    tr("Ready to preview. No graph problems found."),
                    "success",
                ));
            }
            for issue in issues.into_iter().take(300) {
                let icon = match issue.severity {
                    workflow::Severity::Error => "dialog-error-symbolic",
                    workflow::Severity::Warning => "dialog-warning-symbolic",
                    workflow::Severity::Info => "dialog-information-symbolic",
                };
                let location = project
                    .pages
                    .get(issue.page)
                    .map(|p| p.name.as_str())
                    .unwrap_or("");
                let title = format!(
                    "{}{}\n{}",
                    location,
                    issue
                        .node
                        .map(|i| format!(" · #{}", i + 1))
                        .unwrap_or_default(),
                    issue.message
                );
                let b = gtk::Button::new();
                let row = Panel::new(Horizontal, 10);
                row.append(&gtk::Image::from_icon_name(icon));
                let text = label(&title, "body");
                text.set_wrap(true);
                text.set_hexpand(true);
                row.append(&text);
                padded(&row, 8);
                b.set_child(Some(&row));
                let weak = Rc::downgrade(&studio);
                b.connect_clicked(move |_| {
                    if let Some(studio) = weak.upgrade() {
                        studio.focus_node(issue.page, issue.node);
                    }
                });
                results.append(&b);
            }
        });
        refresh();
        button(
            &body,
            "view-refresh-symbolic",
            tr("Check again"),
            tr("Refresh checks after editing"),
            move || refresh(),
        );
        dialog.present();
    }

    pub fn outline(self: &Ui) {
        let (dialog, body) = window(self, "Workflow outline", 600, 560);
        let scroll = gtk::ScrolledWindow::new();
        scroll.set_vexpand(true);
        let rows = Panel::new(Vertical, 4);
        scroll.set_child(Some(&rows));
        body.append(&scroll);
        let page_index = self.page.get();
        let project = self.p.borrow();
        let page = &project.pages[page_index];
        for item in workflow::outline(page) {
            let node = &page.nodes[item.node];
            let text = format!(
                "#{} · {} · {}\n{}{}",
                item.node + 1,
                tr(BLOCKS[node.kind]),
                node.text.chars().take(45).collect::<String>(),
                i18n::format(
                    "{} in · {} out",
                    &[&item.incoming.to_string(), &item.outgoing.to_string()]
                ),
                if item.reachable {
                    ""
                } else {
                    tr(" · no event path")
                }
            );
            let weak = Rc::downgrade(self);
            result_button(&rows, block_icon(node.kind), &text, move || {
                if let Some(studio) = weak.upgrade() {
                    studio.focus_node(page_index, Some(item.node));
                }
            });
        }
        drop(project);
        dialog.present();
    }

    pub fn arrange_graph(self: &Ui) {
        let page = self.page.get();
        let mut result = Ok(());
        self.edit(|p| result = workflow::auto_arrange(&mut p.pages[page]));
        match result {
            Ok(()) => {
                self.refresh();
                self.fit_graph();
                self.msg(tr("Graph arranged. Application positions are unchanged."));
            }
            Err(error) => self.msg(&error),
        }
    }

    pub fn fit_graph(&self) {
        let project = self.p.borrow();
        let nodes = &project.pages[self.page.get()].nodes;
        if nodes.is_empty() {
            self.zoom(1.);
            self.home();
            return;
        }
        let left = nodes.iter().map(|n| n.x).fold(f64::INFINITY, f64::min);
        let top = nodes.iter().map(|n| n.y).fold(f64::INFINITY, f64::min);
        let right = nodes.iter().map(|n| n.x + 210.).fold(0., f64::max);
        let bottom = nodes.iter().map(|n| n.y + 104.).fold(0., f64::max);
        let width = self.scroll.width().max(100) as f64;
        let height = self.scroll.height().max(100) as f64;
        let zoom = ((width - 48.) / (right - left + 32.))
            .min((height - 48.) / (bottom - top + 32.))
            .min(1.5);
        self.zoom(zoom);
        self.scroll
            .hadjustment()
            .set_value((left - 16.).max(0.) * self.zoom.get());
        self.scroll
            .vadjustment()
            .set_value((top - 16.).max(0.) * self.zoom.get());
    }

    pub fn duplicate_page(self: &Ui) {
        let mut result = Err(String::new());
        self.edit(|p| {
            result = p.duplicate_page(self.page.get());
        });
        match result {
            Ok(page) => self.page.set(page),
            Err(error) => {
                self.msg(&error);
                return;
            }
        }
        self.select(None);
        self.refresh();
    }

    pub fn copy_blocks(self: &Ui, cut: bool) {
        let Some(index) = self.sel.get() else {
            self.msg(tr("Select a block or a grouped block first."));
            return;
        };
        let page = self.page.get();
        let fragment = workflow::copy_selection(&self.p.borrow().pages[page], index);
        let copied: Vec<_> = fragment.nodes.iter().map(|node| node.id.clone()).collect();
        self.clipboard.replace(Some(fragment));
        if cut {
            self.edit(|p| {
                for id in &copied {
                    if let Some(index) = p.pages[page].node_index(id) {
                        p.pages[page].remove(index);
                    }
                }
                p.prune_references();
            });
            self.select(None);
        }
        self.msg(tr(
            "Copied the block or group with its internal connections.",
        ));
    }

    pub fn paste_blocks(self: &Ui) {
        let Some(fragment) = self.clipboard.borrow().clone() else {
            self.msg(tr("Copy a block or group first."));
            return;
        };
        if self.p.borrow().object_count() + fragment.nodes.len() > 10_000 {
            self.msg(tr("This graph has reached its block limit."));
            return;
        }
        let page = self.page.get();
        let mut staged = self.p.borrow().clone();
        let result = workflow::paste(&mut staged.pages[page], &fragment).and_then(|nodes| {
            let json = serde_json::to_string(&staged).map_err(|error| error.to_string())?;
            Project::parse(&json).map(|_| nodes)
        });
        match result {
            Ok(nodes) => {
                self.edit(|project| *project = staged);
                self.select(nodes.first().copied());
                self.msg(tr("Blocks pasted. Undo is available."));
            }
            Err(error) => self.msg(&error),
        }
    }

    pub fn debug_preview(self: &Ui) {
        let (dialog, body) = window(self, "Signal monitor", 760, 500);
        body.append(&label(tr("See how your application behaves"), "title-2"));
        let intro = label(
            tr(
                "Interact with the preview. This log shows block inputs, outputs, filtered values, and errors for that snapshot.",
            ),
            "dim-label",
        );
        intro.set_wrap(true);
        body.append(&intro);
        let row = Panel::new(Horizontal, 8);
        body.append(&row);
        let paused = gtk::ToggleButton::with_label(tr("Pause log"));
        row.append(&paused);
        let lines = Rc::new(RefCell::new(VecDeque::<String>::new()));
        let count = Rc::new(Cell::new(0usize));
        let view = gtk::TextView::new();
        view.set_editable(false);
        view.set_cursor_visible(false);
        view.set_monospace(true);
        view.set_wrap_mode(gtk::WrapMode::WordChar);
        let buffer = view.buffer();
        let scroll = gtk::ScrolledWindow::new();
        scroll.set_vexpand(true);
        scroll.set_child(Some(&view));
        body.append(&scroll);
        let status = label(tr("Waiting for events…"), "dim-label");
        body.append(&status);
        let data = lines.clone();
        let total = count.clone();
        let clear_buffer = buffer.clone();
        button(
            &row,
            "edit-clear-all-symbolic",
            tr("Clear"),
            tr("Clear the signal log"),
            move || {
                data.borrow_mut().clear();
                total.set(0);
                clear_buffer.set_text("");
            },
        );
        let project = self.p.borrow().clone();
        let names: Vec<_> = project.pages.iter().map(|p| p.name.clone()).collect();
        let log = lines.clone();
        let total = count.clone();
        let started = std::time::Instant::now();
        let trace = Rc::new(move |page: usize, node: usize, stage: &str, value: &str| {
            if paused.is_active() {
                return;
            }
            total.set(total.get().saturating_add(1));
            let value = value
                .chars()
                .filter(|c| !c.is_control() || *c == '\n')
                .take(400)
                .collect::<String>()
                .replace('\n', " ↵ ");
            let text = format!(
                "{:>7.2}s  {} / #{}  [{}] {}",
                started.elapsed().as_secs_f64(),
                names.get(page).map(String::as_str).unwrap_or(""),
                node + 1,
                stage,
                value
            );
            let mut log = log.borrow_mut();
            if log.len() >= 500 {
                log.pop_front();
            }
            log.push_back(text);
        });
        let preview = runtime::preview_with_trace(&self.app, &project, false, Some(trace));
        let weak = dialog.downgrade();
        let mut previous = usize::MAX;
        glib::timeout_add_local(Duration::from_millis(100), move || {
            if weak.upgrade().is_none() {
                return glib::ControlFlow::Break;
            }
            if previous != count.get() {
                previous = count.get();
                buffer.set_text(
                    &lines
                        .borrow()
                        .iter()
                        .cloned()
                        .collect::<Vec<_>>()
                        .join("\n"),
                );
                status.set_text(&i18n::format(
                    "{} events · showing the latest 500",
                    &[&previous.to_string()],
                ));
                let mut end = buffer.end_iter();
                view.scroll_to_iter(&mut end, 0., false, 0., 1.);
            }
            glib::ControlFlow::Continue
        });
        dialog.connect_close_request(move |_| {
            preview.close();
            glib::Propagation::Proceed
        });
        dialog.present();
    }
}
