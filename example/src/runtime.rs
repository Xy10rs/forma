use crate::i18n::{in_language, tr};
use crate::model::*;
use gtk::{gio, glib, prelude::*};
use std::rc::Rc;
pub fn preview(app: &adw::Application, p: &Project, live: bool) -> gtk::Window {
    let w = gtk::Window::builder()
        .application(app)
        .title(&p.name)
        .default_width([960, 520, 320, 360][p.kind])
        .default_height([600, 360, 220, 200][p.kind])
        .build();
    let outer = gtk::Box::new(gtk::Orientation::Vertical, 12);
    if p.kind == 0 {
        outer.append(&desktop_bar(&w))
    }
    let tabs = gtk::Stack::new();
    if p.pages.len() > 1 {
        let s = gtk::StackSwitcher::new();
        s.set_stack(Some(&tabs));
        s.set_halign(gtk::Align::Center);
        outer.append(&s)
    }
    outer.append(&tabs);
    w.set_child(Some(&outer));
    for (idx, page) in p.pages.iter().enumerate() {
        let project_language = if p.language == "ru" { "ru" } else { "en" };
        let page = Rc::new(page.clone());
        let area = gtk::Fixed::new();
        let scroll = gtk::ScrolledWindow::new();
        scroll.set_vexpand(true);
        scroll.set_child(Some(&area));
        tabs.add_titled(&scroll, Some(&idx.to_string()), &page.name);
        let labels: Vec<_> = page
            .nodes
            .iter()
            .map(|n| {
                let label = gtk::Label::new(Some(&n.text));
                crate::appearance::apply(label.upcast_ref(), n);
                label
            })
            .collect();
        let display = labels.clone();
        let status = gtk::Label::new(None);
        status.set_wrap(true);
        status.set_selectable(true);
        status.set_visible(false);
        outer.append(&status);
        let (jobs, receiver) = std::sync::mpsc::sync_channel::<(usize, usize, String, String)>(32);
        let (results, completed) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            while let Ok((index, kind, source, value)) = receiver.recv() {
                let result = crate::scripting::execute(kind, &source, &value);
                if results.send((index, result)).is_err() {
                    break;
                }
            }
        });
        let weak = w.downgrade();
        let graph = page.clone();
        let fire = Rc::new(move |i: usize, v: String| {
            if let Some(win) = weak.upgrade() {
                for (j, value) in graph.propagate(i, v) {
                    let node = &graph.nodes[j];
                    match node.kind {
                        10 | 11 => {
                            if jobs
                                .try_send((j, node.kind, node.code.clone(), value))
                                .is_err()
                            {
                                status.set_text(tr("Очередь кода заполнена. Дождитесь обработки."));
                                status.set_visible(true);
                            }
                        }
                        8 if live => {
                            let note = gio::Notification::new(&node.text);
                            note.set_body(Some(&value));
                            win.application().unwrap().send_notification(None, &note);
                        }
                        8 => labels[j].set_text(&format!("{} • {}", node.text, value)),
                        _ => labels[j].set_text(&value),
                    }
                }
            }
        });
        let process = fire.clone();
        let weak = w.downgrade();
        let errors = gtk::Label::new(None);
        errors.set_wrap(true);
        errors.set_selectable(true);
        errors.set_visible(false);
        outer.append(&errors);
        glib::timeout_add_local(std::time::Duration::from_millis(30), move || {
            if weak.upgrade().is_none() {
                return glib::ControlFlow::Break;
            }
            for (index, result) in completed.try_iter() {
                match result {
                    Ok(value) => {
                        errors.set_visible(false);
                        process(index, value)
                    }
                    Err(error) => {
                        errors.set_text(&crate::i18n::format(
                            "Блок #{} • {}",
                            &[
                                &(index + 1).to_string(),
                                &error.chars().take(4000).collect::<String>(),
                            ],
                        ));
                        errors.set_visible(true)
                    }
                }
            }
            glib::ControlFlow::Continue
        });
        let mut visible = 0;
        for (i, n) in page.nodes.iter().enumerate() {
            let emit = fire.clone();
            let text = n.text.clone();
            let widget: gtk::Widget = match n.kind {
                0 => {
                    emit(i, text);
                    continue;
                }
                1 => {
                    let b = crate::appearance::widget(n)
                        .downcast::<gtk::Button>()
                        .unwrap();

                    b.connect_clicked(move |_| emit(i, text.clone()));
                    b.upcast()
                }
                2 | 8 => {
                    if live && n.kind == 8 {
                        continue;
                    }

                    display[i].clone().upcast()
                }
                5 | 6 => {
                    let clock = n.kind == 5;
                    let update = move || {
                        let val = if clock {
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
                        };
                        val
                    };
                    let mut last = update();
                    emit(i, last.clone());
                    let weak = w.downgrade();
                    glib::timeout_add_seconds_local(1, move || {
                        if weak.upgrade().is_none() {
                            return glib::ControlFlow::Break;
                        }
                        let v = update();
                        if v != last {
                            emit(i, v.clone());
                            last = v
                        }
                        glib::ControlFlow::Continue
                    });
                    continue;
                }
                7 => {
                    let b = crate::appearance::widget(n)
                        .downcast::<gtk::CheckButton>()
                        .unwrap();
                    b.connect_toggled(move |b| {
                        emit(i, switch_value(project_language, b.is_active()).into())
                    });
                    b.upcast()
                }
                9 => {
                    let entry = crate::appearance::widget(n)
                        .downcast::<gtk::Entry>()
                        .unwrap();
                    entry.set_placeholder_text(Some(&text));
                    entry.connect_activate(move |e| emit(i, e.text().to_string()));
                    entry.upcast()
                }
                _ => continue,
            };
            visible += 1;
            area.put(&widget, n.layout.left.into(), n.layout.top.into())
        }
        if visible == 0 {
            area.put(
                &gtk::Label::new(Some(in_language(
                    project_language,
                    if p.kind == 3 {
                        "Расширение активно"
                    } else {
                        "Нет видимых элементов"
                    },
                ))),
                20.,
                20.,
            )
        }
    }
    if live && p.kind == 0 {
        w.fullscreen();
        let key = gtk::EventControllerKey::new();
        let weak = w.downgrade();
        key.connect_key_pressed(move |_, k, _, _| {
            if k == gtk::gdk::Key::Escape {
                if let Some(w) = weak.upgrade() {
                    w.close()
                }
            }
            glib::Propagation::Proceed
        });
        w.add_controller(key)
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
