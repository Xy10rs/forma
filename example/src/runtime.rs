use crate::i18n::{in_language, tr};
use crate::model::*;
use gtk::{gio, glib, prelude::*};
use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, VecDeque};
use std::rc::Rc;
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

pub type TraceCallback = Rc<dyn Fn(usize, usize, &str, &str)>;

fn trace(callback: &Option<TraceCallback>, page: usize, node: usize, stage: &str, value: &str) {
    if let Some(callback) = callback {
        let mut short: String = value.chars().take(512).collect();
        if short.len() < value.len() {
            short.push('…');
        }
        callback(page, node, stage, &short);
    }
}

pub fn preview(app: &adw::Application, p: &Project, live: bool) -> gtk::Window {
    preview_with_trace(app, p, live, None)
}

pub fn preview_with_trace(
    app: &adw::Application,
    p: &Project,
    live: bool,
    tracing: Option<TraceCallback>,
) -> gtk::Window {
    let w = gtk::Window::builder()
        .application(app)
        .title(&p.name)
        .default_width(
            if p.kind == 1 && p.pages.iter().any(|page| page.layout_mode != 0) {
                640
            } else {
                [960, 520, 320, 360][p.kind]
            },
        )
        .default_height(
            if p.kind == 1 && p.pages.iter().any(|page| page.layout_mode != 0) {
                560
            } else {
                [600, 360, 220, 200][p.kind]
            },
        )
        .build();
    let outer = gtk::Box::new(gtk::Orientation::Vertical, 12);
    if p.kind == 0 {
        outer.append(&desktop_bar(&w));
    }
    let tabs = gtk::Stack::new();
    tabs.set_vexpand(true);
    tabs.set_hexpand(true);
    if p.pages.len() > 1 {
        let switcher = gtk::StackSwitcher::new();
        switcher.set_stack(Some(&tabs));
        switcher.set_halign(gtk::Align::Center);
        outer.append(&switcher);
    }
    outer.append(&tabs);
    w.set_child(Some(&outer));
    for (idx, page) in p.pages.iter().enumerate() {
        let project_language = if p.language == "ru" { "ru" } else { "en" };
        let page = Rc::new(page.clone());
        let area = gtk::Fixed::new();
        let flow = gtk::Box::new(
            if page.layout_mode == 2 {
                gtk::Orientation::Horizontal
            } else {
                gtk::Orientation::Vertical
            },
            12,
        );
        flow.set_margin_top(24);
        flow.set_margin_bottom(24);
        flow.set_margin_start(24);
        flow.set_margin_end(24);
        flow.set_valign(gtk::Align::Start);
        let scroll = gtk::ScrolledWindow::new();
        scroll.set_vexpand(true);
        scroll.set_hexpand(true);
        if page.layout_mode == 0 {
            scroll.set_child(Some(&area));
        } else {
            scroll.set_child(Some(&flow));
        }
        tabs.add_titled(&scroll, Some(&idx.to_string()), &page.name);

        // Construct every destination before starting event sources, so startup
        // values are delivered to actual widgets even when sources appear first.
        let mut widgets = vec![None::<gtk::Widget>; page.nodes.len()];
        let mut multiline = vec![None; page.nodes.len()];
        let mut lists =
            vec![None::<(gtk::ListBox, Rc<RefCell<VecDeque<usize>>>)>; page.nodes.len()];
        for (i, node) in page.nodes.iter().enumerate() {
            if !block_visible(node.kind) || live && node.kind == 8 {
                continue;
            }
            let widget = match node.kind {
                21 => {
                    let (content, buffer, send) = crate::appearance::multiline(node);
                    multiline[i] = Some((buffer, send));
                    content.upcast()
                }
                23 => {
                    let (content, rows, clear) = crate::appearance::list(node);
                    let sizes = Rc::new(RefCell::new(VecDeque::new()));
                    let target = rows.clone();
                    let lengths = sizes.clone();
                    let callback = tracing.clone();
                    clear.connect_clicked(move |_| {
                        while let Some(row) = target.first_child() {
                            target.remove(&row);
                        }
                        lengths.borrow_mut().clear();
                        trace(&callback, idx, i, "result", tr("List cleared"));
                    });
                    lists[i] = Some((rows, sizes));
                    content.upcast()
                }
                _ => crate::appearance::widget(node),
            };
            if page.layout_mode != 0 {
                widget.set_size_request(-1, -1);
                widget.set_hexpand(true);
                widget.set_halign(gtk::Align::Fill);
                if let Some(label) = widget.downcast_ref::<gtk::Label>() {
                    label.set_width_chars(-1);
                    label.set_max_width_chars(60);
                    label.set_wrap(true);
                }
            }
            widget.set_widget_name(&format!("forma-node-{i}"));
            widgets[i] = Some(widget);
        }
        let status = gtk::Label::new(None);
        status.set_wrap(true);
        status.set_selectable(true);
        status.set_visible(false);
        outer.append(&status);
        let (jobs, receiver) = std::sync::mpsc::sync_channel::<(usize, usize, String, String)>(32);
        let (results, completed) = std::sync::mpsc::channel();
        let cancelled = Arc::new(AtomicBool::new(false));
        if page.nodes.iter().any(|node| matches!(node.kind, 10 | 11)) {
            let worker_cancelled = cancelled.clone();
            std::thread::spawn(move || {
                while !worker_cancelled.load(Ordering::Relaxed) {
                    match receiver.recv_timeout(std::time::Duration::from_millis(200)) {
                        Ok((index, kind, source, value)) => {
                            if worker_cancelled.load(Ordering::Relaxed) {
                                break;
                            }
                            let result = crate::scripting::execute(kind, &source, &value);
                            if results.send((index, result)).is_err() {
                                break;
                            }
                        }
                        Err(std::sync::mpsc::RecvTimeoutError::Timeout) => continue,
                        Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => break,
                    }
                }
            });
        }
        let deferred = Rc::new(RefCell::new(VecDeque::<(usize, String)>::new()));
        let delayed_count = Rc::new(Cell::new(0_usize));
        let pending_delays = Rc::new(RefCell::new(BTreeMap::<u64, glib::SourceId>::new()));
        let next_delay = Cell::new(0_u64);
        for destroying in [false, true] {
            let cancelled = cancelled.clone();
            let pending = pending_delays.clone();
            let queue = deferred.clone();
            let count = delayed_count.clone();
            let cleanup = move || {
                cancelled.store(true, Ordering::Relaxed);
                for (_, source) in std::mem::take(&mut *pending.borrow_mut()) {
                    source.remove();
                }
                queue.borrow_mut().clear();
                count.set(0);
            };
            if destroying {
                w.connect_destroy(move |_| cleanup());
            } else {
                w.connect_close_request(move |_| {
                    cleanup();
                    glib::Propagation::Proceed
                });
            }
        }
        let weak = w.downgrade();
        let graph = page.clone();
        let destinations: Vec<_> = widgets
            .iter()
            .enumerate()
            .map(|(i, widget)| {
                if matches!(page.nodes[i].kind, 2 | 8 | 20) {
                    widget.clone()
                } else {
                    None
                }
            })
            .collect();
        let graph_state = RefCell::new(GraphState::default());
        let events = deferred.clone();
        let callback = tracing.clone();
        let report = status.clone();
        let fire_cancelled = cancelled.clone();
        let completed_delays = delayed_count.clone();
        let fire: Rc<dyn Fn(usize, String)> = Rc::new(move |i, value| {
            if fire_cancelled.load(Ordering::Relaxed) {
                return;
            }
            let Some(win) = weak.upgrade() else {
                return;
            };
            report.set_visible(false);
            trace(&callback, idx, i, "input", &value);
            let graph_events = graph.dispatch(i, value, &mut graph_state.borrow_mut());
            for event in graph_events {
                match event {
                    FlowEvent::Processed(j, value) => trace(&callback, idx, j, "result", &value),
                    FlowEvent::Filtered(j) => {
                        trace(&callback, idx, j, "filtered", "Condition did not match")
                    }
                    FlowEvent::Error(j, error) => {
                        trace(&callback, idx, j, "error", &error);
                        report.set_text(&format!(
                            "{} #{} • {}",
                            tr("Block"),
                            j + 1,
                            error.chars().take(4000).collect::<String>()
                        ));
                        report.set_visible(true);
                    }
                    FlowEvent::Delay(j, value, delay_ms) => {
                        if delayed_count.get() >= 32 {
                            let error = tr("The delay queue is full. Wait for pending events.");
                            report.set_text(error);
                            report.set_visible(true);
                            trace(&callback, idx, j, "dropped", error);
                            continue;
                        }
                        delayed_count.set(delayed_count.get() + 1);
                        trace(&callback, idx, j, "waiting", &value);
                        let queue = events.clone();
                        let weak = win.downgrade();
                        let cancelled = fire_cancelled.clone();
                        let token = next_delay.get();
                        next_delay.set(token.wrapping_add(1));
                        let registry = Rc::downgrade(&pending_delays);
                        let source = glib::timeout_add_local_once(
                            std::time::Duration::from_millis(delay_ms.into()),
                            move || {
                                if let Some(registry) = registry.upgrade() {
                                    registry.borrow_mut().remove(&token);
                                }
                                if !cancelled.load(Ordering::Relaxed) && weak.upgrade().is_some() {
                                    queue.borrow_mut().push_back((j, value));
                                }
                            },
                        );
                        pending_delays.borrow_mut().insert(token, source);
                    }
                    FlowEvent::Value(j, value) => {
                        let node = &graph.nodes[j];
                        trace(&callback, idx, j, "received", &value);
                        match node.kind {
                            10 | 11 => {
                                if jobs
                                    .try_send((j, node.kind, node.code.clone(), value))
                                    .is_err()
                                {
                                    let error = tr("Очередь кода заполнена. Дождитесь обработки.");
                                    report.set_text(error);
                                    report.set_visible(true);
                                    trace(&callback, idx, j, "dropped", error);
                                }
                            }
                            8 if live => {
                                let note = gio::Notification::new(&node.text);
                                note.set_body(Some(&value));
                                if let Some(application) = win.application() {
                                    application.send_notification(None, &note);
                                }
                            }
                            2 | 8 => {
                                if let Some(label) = destinations[j]
                                    .as_ref()
                                    .and_then(|w| w.downcast_ref::<gtk::Label>())
                                {
                                    label.set_text(&if node.kind == 8 {
                                        format!("{} • {}", node.text, value)
                                    } else {
                                        value
                                    });
                                }
                            }
                            20 => {
                                let number =
                                    value.trim().parse::<f64>().ok().filter(|v| v.is_finite());
                                if let Some(number) = number {
                                    if let Some(progress) = destinations[j]
                                        .as_ref()
                                        .and_then(|w| w.downcast_ref::<gtk::ProgressBar>())
                                    {
                                        let (minimum, maximum) = numeric_range(node);
                                        progress.set_fraction(
                                            ((number - minimum) / (maximum - minimum))
                                                .clamp(0., 1.),
                                        );
                                        progress.set_text(Some(&format!(
                                            "{}: {}",
                                            node.text,
                                            number_text(number)
                                        )));
                                    }
                                } else {
                                    let error = tr("Progress expects a finite number.");
                                    report.set_text(error);
                                    report.set_visible(true);
                                    trace(&callback, idx, j, "error", error);
                                }
                            }
                            23 => {
                                if let Some((rows, sizes)) = &lists[j] {
                                    if value.trim().eq_ignore_ascii_case("clear") {
                                        while let Some(row) = rows.first_child() {
                                            rows.remove(&row);
                                        }
                                        sizes.borrow_mut().clear();
                                        trace(&callback, idx, j, "result", tr("List cleared"));
                                        continue;
                                    }
                                    let mut text: String = value.chars().take(4000).collect();
                                    if text.len() < value.len() {
                                        text.push('…');
                                    }
                                    let label = gtk::Label::new(Some(&text));
                                    label.set_xalign(0.);
                                    label.set_wrap(true);
                                    label.set_selectable(true);
                                    label.set_margin_start(8);
                                    label.set_margin_end(8);
                                    label.set_margin_top(6);
                                    label.set_margin_bottom(6);
                                    rows.append(&label);
                                    let mut sizes = sizes.borrow_mut();
                                    sizes.push_back(text.len());
                                    while sizes.len() > node.config.max_items
                                        || sizes.iter().sum::<usize>() > MAX_SIGNAL_BYTES
                                    {
                                        if let Some(row) = rows.first_child() {
                                            rows.remove(&row);
                                        }
                                        sizes.pop_front();
                                    }
                                }
                            }
                            _ => {}
                        }
                    }
                }
            }
        });
        let process = fire.clone();
        let weak = w.downgrade();
        let callback = tracing.clone();
        let poll_cancelled = cancelled.clone();
        glib::timeout_add_local(std::time::Duration::from_millis(30), move || {
            if poll_cancelled.load(Ordering::Relaxed) || weak.upgrade().is_none() {
                return glib::ControlFlow::Break;
            }
            for (index, result) in completed.try_iter().take(32) {
                match result {
                    Ok(value) => {
                        status.set_visible(false);
                        trace(&callback, idx, index, "result", &value);
                        process(index, value);
                    }
                    Err(error) => {
                        trace(&callback, idx, index, "error", &error);
                        status.set_text(&crate::i18n::format(
                            "Блок #{} • {}",
                            &[
                                &(index + 1).to_string(),
                                &error.chars().take(4000).collect::<String>(),
                            ],
                        ));
                        status.set_visible(true);
                    }
                }
            }
            let ready: Vec<_> = deferred.borrow_mut().drain(..).collect();
            completed_delays.set(completed_delays.get().saturating_sub(ready.len()));
            for (index, value) in ready {
                trace(&callback, idx, index, "result", &value);
                process(index, value);
            }
            glib::ControlFlow::Continue
        });
        let mut initial = vec![];
        for (i, node) in page.nodes.iter().enumerate() {
            let emit = fire.clone();
            let text = node.text.clone();
            match node.kind {
                0 => initial.push((i, text)),
                1 => {
                    if let Some(button) = widgets[i]
                        .as_ref()
                        .and_then(|w| w.downcast_ref::<gtk::Button>())
                    {
                        button.connect_clicked(move |_| emit(i, text.clone()));
                    }
                }
                5 | 6 => {
                    let clock = node.kind == 5;
                    let update = move || {
                        if clock {
                            glib::DateTime::now_local()
                                .and_then(|t| t.format(&text))
                                .map(|s| s.to_string())
                                .unwrap_or_else(|_| {
                                    in_language(project_language, "Ошибка формата времени").into()
                                })
                        } else if gio::NetworkMonitor::default().is_network_available() {
                            in_language(project_language, "В сети").into()
                        } else {
                            in_language(project_language, "Нет сети").into()
                        }
                    };
                    let mut last = update();
                    initial.push((i, last.clone()));
                    let weak = w.downgrade();
                    let cancelled = cancelled.clone();
                    glib::timeout_add_seconds_local(1, move || {
                        if cancelled.load(Ordering::Relaxed) || weak.upgrade().is_none() {
                            return glib::ControlFlow::Break;
                        }
                        let value = update();
                        if value != last {
                            emit(i, value.clone());
                            last = value;
                        }
                        glib::ControlFlow::Continue
                    });
                }
                7 => {
                    if let Some(button) = widgets[i]
                        .as_ref()
                        .and_then(|w| w.downcast_ref::<gtk::CheckButton>())
                    {
                        button.connect_toggled(move |b| {
                            emit(i, switch_value(project_language, b.is_active()).into())
                        });
                    }
                }
                9 => {
                    if let Some(entry) = widgets[i]
                        .as_ref()
                        .and_then(|w| w.downcast_ref::<gtk::Entry>())
                    {
                        entry.connect_activate(move |e| emit(i, e.text().to_string()));
                    }
                }
                18 => {
                    if let Some(slider) = widgets[i]
                        .as_ref()
                        .and_then(|w| w.downcast_ref::<gtk::Scale>())
                    {
                        initial.push((i, number_text(slider.value())));
                        slider.connect_value_changed(move |s| emit(i, number_text(s.value())));
                    }
                }
                19 => {
                    if let Some(dropdown) = widgets[i]
                        .as_ref()
                        .and_then(|w| w.downcast_ref::<gtk::DropDown>())
                    {
                        if let Some(option) = node.config.options.first() {
                            initial.push((i, option.clone()));
                        }
                        let options = node.config.options.clone();
                        dropdown.connect_selected_notify(move |d| {
                            if let Some(option) = options.get(d.selected() as usize) {
                                emit(i, option.clone());
                            }
                        });
                    }
                }
                21 => {
                    if let Some((buffer, send)) = &multiline[i] {
                        let buffer = buffer.clone();
                        send.connect_clicked(move |_| {
                            emit(
                                i,
                                buffer
                                    .text(&buffer.start_iter(), &buffer.end_iter(), false)
                                    .to_string(),
                            )
                        });
                    }
                }
                _ => {}
            }
        }
        let mut order: Vec<_> = widgets
            .iter()
            .enumerate()
            .filter(|(_, w)| w.is_some())
            .map(|(i, _)| i)
            .collect();
        if page.layout_mode != 0 {
            order.sort_by_key(|&i| {
                let layout = &page.nodes[i].layout;
                if page.layout_mode == 2 {
                    (layout.left, layout.top, i)
                } else {
                    (layout.top, layout.left, i)
                }
            });
        }
        let visible = order.len();
        for i in order {
            if let Some(widget) = &widgets[i] {
                if page.layout_mode == 0 {
                    area.put(
                        widget,
                        page.nodes[i].layout.left.into(),
                        page.nodes[i].layout.top.into(),
                    );
                } else {
                    flow.append(widget);
                }
            }
        }
        if visible == 0 {
            let empty = gtk::Label::new(Some(in_language(
                project_language,
                if p.kind == 3 {
                    "Расширение активно"
                } else {
                    "Нет видимых элементов"
                },
            )));
            if page.layout_mode == 0 {
                area.put(&empty, 20., 20.);
            } else {
                flow.append(&empty);
            }
        }
        for (index, value) in initial {
            fire(index, value);
        }
    }
    if live && p.kind == 0 {
        w.fullscreen();
        let key = gtk::EventControllerKey::new();
        let weak = w.downgrade();
        key.connect_key_pressed(move |_, k, _, _| {
            if k == gtk::gdk::Key::Escape {
                if let Some(w) = weak.upgrade() {
                    w.close();
                }
            }
            glib::Propagation::Proceed
        });
        w.add_controller(key);
    }
    w.present();
    w
}
fn desktop_bar(window: &gtk::Window) -> gtk::Box {
    let bar = gtk::Box::new(gtk::Orientation::Horizontal, 12);
    bar.set_valign(gtk::Align::Start);
    bar.set_margin_top(10);
    bar.set_margin_start(14);
    bar.set_margin_end(14);
    let menu = gtk::MenuButton::builder().label(tr("Приложения")).build();
    let pop = gtk::Popover::new();
    let content = gtk::Box::new(gtk::Orientation::Vertical, 8);
    let search = gtk::SearchEntry::new();
    search.set_placeholder_text(Some(tr("Поиск по названию")));
    content.append(&search);
    let scroll = gtk::ScrolledWindow::builder()
        .min_content_width(310)
        .min_content_height(330)
        .build();
    let list = gtk::Box::new(gtk::Orientation::Vertical, 3);
    let status = gtk::Label::new(None);
    status.set_wrap(true);
    status.set_max_width_chars(35);
    let mut apps = gio::AppInfo::all();
    apps.retain(|app| app.should_show());
    apps.sort_by_key(|app| app.display_name().to_lowercase());
    let mut rows = vec![];
    for info in apps {
        let name = info.display_name();
        let b = gtk::Button::new();
        b.add_css_class("flat");
        let row = gtk::Box::new(gtk::Orientation::Horizontal, 10);
        if let Some(icon) = info.icon() {
            row.append(&gtk::Image::from_gicon(&icon))
        }
        row.append(&gtk::Label::new(Some(&name)));
        b.set_child(Some(&row));
        let weak = pop.downgrade();
        let error = status.clone();
        b.connect_clicked(
            move |_| match info.launch(&[], None::<&gio::AppLaunchContext>) {
                Ok(()) => {
                    if let Some(pop) = weak.upgrade() {
                        pop.popdown()
                    }
                }
                Err(e) => error.set_text(&crate::i18n::format(
                    "Ошибка запуска • {}",
                    &[&e.to_string()],
                )),
            },
        );
        list.append(&b);
        rows.push((name.to_lowercase(), b))
    }
    if rows.is_empty() {
        status.set_text(tr("Приложения не найдены"))
    }
    search.connect_search_changed(move |s| {
        let q = s.text().to_lowercase();
        for (name, b) in &rows {
            b.set_visible(name.contains(&q))
        }
    });
    scroll.set_child(Some(&list));
    content.append(&scroll);
    content.append(&status);
    pop.set_child(Some(&content));
    menu.set_popover(Some(&pop));
    bar.append(&menu);
    let title = gtk::Label::new(window.title().as_deref());
    title.set_hexpand(true);
    bar.append(&title);
    let exit = gtk::Button::from_icon_name("window-close-symbolic");
    exit.set_tooltip_text(Some(tr("Закрыть оболочку")));
    let weak = window.downgrade();
    exit.connect_clicked(move |_| {
        if let Some(w) = weak.upgrade() {
            w.close()
        }
    });
    bar.append(&exit);
    bar
}
