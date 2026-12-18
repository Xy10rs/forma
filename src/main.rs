mod app_data;
mod appearance;
mod build;
mod cli;
mod customize;
mod data_checks;
mod data_runtime_checks;
mod diagnostics;
mod editor_data_checks;
mod feature_checks;
mod i18n;
mod jobs;
mod model;
mod onboarding;
mod onboarding_checks;
mod project_store;
mod record_list;
mod runtime;
mod scripting;
mod studio_data;
mod studio_demo;
mod studio_demo_checks;
mod studio_design;
mod studio_design_checks;
mod studio_inspector;
mod studio_inspector_checks;
mod studio_library;
mod studio_release;
mod studio_runtime_checks;
mod studio_tools;
mod templates;
mod toolchain;
mod workflow;
use crate::i18n::tr;
use gtk::{
    Box as Panel,
    Orientation::{Horizontal, Vertical},
    gio, glib,
    prelude::*,
};
use model::*;
use std::{
    cell::{Cell, RefCell},
    fs,
    path::PathBuf,
    rc::Rc,
    time::Duration,
};
type Ui = Rc<Studio>;
struct Studio {
    app: adw::Application,
    session: studio_release::Session,
    w: gtk::ApplicationWindow,
    editor_root: Panel,
    header: gtk::HeaderBar,
    overlay: gtk::Overlay,
    tour: RefCell<Option<Rc<onboarding::Tour>>>,
    onboarding_offered: Cell<bool>,
    p: RefCell<Project>,
    page: Cell<usize>,
    sel: Cell<Option<usize>>,
    port: Cell<Option<(usize, Outlet)>>,
    past: RefCell<Vec<Project>>,
    future: RefCell<Vec<Project>>,
    saved: RefCell<Option<Project>>,
    path: RefCell<Option<PathBuf>>,
    canvas: gtk::DrawingArea,
    props: Panel,
    pages: Panel,
    status: gtk::Label,
    title: gtk::Label,
    zoom: Cell<f64>,
    scale: gtk::Label,
    grid: Cell<bool>,
    busy: Cell<bool>,
    scroll: gtk::ScrolledWindow,
    drag: RefCell<Option<(Project, usize)>>,
    clipboard: RefCell<Option<Page>>,
    workspace: gtk::Stack,
    design: RefCell<Option<Rc<studio_design::Designer>>>,
    library: RefCell<Option<Rc<studio_library::Library>>>,
    screen: gtk::DropDown,
    syncing_screen: Cell<bool>,
}
fn clear(b: &Panel) {
    while let Some(w) = b.first_child() {
        b.remove(&w)
    }
}
fn label(s: &str, class: &str) -> gtk::Label {
    let l = gtk::Label::new(Some(s));
    l.set_xalign(0.);
    l.add_css_class(class);
    l
}
fn button(b: &Panel, icon: &str, s: &str, tip: &str, f: impl Fn() + 'static) -> gtk::Button {
    let btn = gtk::Button::new();
    let row = Panel::new(Horizontal, 8);
    row.append(&gtk::Image::from_icon_name(icon));
    if !s.is_empty() {
        let t = label(s, "action");
        t.set_ellipsize(gtk::pango::EllipsizeMode::End);
        t.set_max_width_chars(18);
        row.append(&t)
    }
    btn.set_child(Some(&row));
    btn.set_tooltip_text(Some(tip));
    btn.add_css_class("flat");
    btn.connect_clicked(move |_| f());
    b.append(&btn);
    btn
}
fn padded(b: &impl IsA<gtk::Widget>, n: i32) {
    b.set_margin_start(n);
    b.set_margin_end(n);
    b.set_margin_top(n);
    b.set_margin_bottom(n)
}

// Keep legacy Value contacts at y+44 and the 192×88 block footprint. Named
// contacts use separate rows inside that footprint, shared by drawing and hit
// testing so connections always terminate at the handle the user selected.
fn input_port_position(node: &Node, inlet: Inlet) -> (f64, f64) {
    let row = match inlet {
        Inlet::Value | Inlet::A => 44.,
        Inlet::B => 62.,
        Inlet::Run => 80.,
    };
    (node.x, node.y + row)
}

fn output_port_position(node: &Node, outlet: Outlet) -> (f64, f64) {
    let row = match outlet {
        Outlet::Value | Outlet::Yes => 44.,
        Outlet::No => 62.,
        Outlet::Error => 80.,
    };
    (node.x + 192., node.y + row)
}

fn input_at(node: &Node, x: f64, y: f64) -> Option<Inlet> {
    let inputs = block_inlets(node.kind);
    let width = if inputs.len() > 1 { 56. } else { 11. };
    if !(node.x - 11. ..=node.x + width).contains(&x) {
        return None;
    }
    inputs.iter().copied().find(|&input| {
        let (_, port_y) = input_port_position(node, input);
        (y - port_y).abs() <= 8.
    })
}

fn output_at(node: &Node, x: f64, y: f64) -> Option<Outlet> {
    let outputs = block_outlets(node.kind);
    if outputs.len() == 1 && (node.x + 174. ..=node.x + 203.).contains(&x) {
        // Retain the original simple-block right-edge click behavior.
        return outputs.first().copied();
    }
    if !(node.x + 132. ..=node.x + 203.).contains(&x) {
        return None;
    }
    outputs.iter().copied().find(|&output| {
        let (_, port_y) = output_port_position(node, output);
        (y - port_y).abs() <= 8.
    })
}

fn outlet_color(outlet: Outlet) -> u32 {
    match outlet {
        Outlet::Value => 0x9383ff,
        Outlet::Yes => 0x6ee0bf,
        Outlet::No => 0xf7bf74,
        Outlet::Error => 0xff7c91,
    }
}

impl Studio {
    fn msg(&self, s: &str) {
        self.status.set_text(s);
        self.status.set_tooltip_text(Some(s))
    }
    fn remember(&self, old: Project) {
        if old == *self.p.borrow() {
            return;
        }
        let mut h = self.past.borrow_mut();
        if h.len() >= 150 {
            h.remove(0);
        }
        h.push(old);
        self.future.borrow_mut().clear();
        self.update()
    }
    fn edit(&self, f: impl FnOnce(&mut Project)) {
        if let Some((before_drag, _)) = self.drag.take() {
            self.remember(before_drag);
        }
        let old = self.p.borrow().clone();
        f(&mut self.p.borrow_mut());
        self.remember(old)
    }
    fn update(&self) {
        let p = self.p.borrow();
        self.title.set_text(&format!(
            "{}{}  ·  {}",
            if self.saved.borrow().as_ref() == Some(&*p) {
                ""
            } else {
                "● "
            },
            p.name,
            tr(TYPES[p.kind])
        ));
        self.canvas.queue_draw();
        if let Some(design) = self.design.borrow().as_ref() {
            design.queue_sync();
        }
        if let Some(library) = self.library.borrow().as_ref() {
            library.queue_sync();
        }
    }
    fn refresh(self: &Ui) {
        self.update();
        self.sidebar();
        self.inspect()
    }
    fn history(self: &Ui, redo: bool) {
        if let Some((before_drag, _)) = self.drag.take() {
            self.remember(before_drag);
        }
        let (a, b) = if redo {
            (&self.future, &self.past)
        } else {
            (&self.past, &self.future)
        };
        let Some(p) = a.borrow_mut().pop() else {
            self.msg(tr("История пуста"));
            return;
        };
        let old_page = self.p.borrow().pages[self.page.get()].id.clone();
        let selected_id = self.sel.get().and_then(|i| {
            self.p.borrow().pages[self.page.get()]
                .nodes
                .get(i)
                .map(|n| n.id.clone())
        });
        self.page.set(
            p.pages
                .iter()
                .position(|page| page.id == old_page)
                .unwrap_or_else(|| self.page.get().min(p.pages.len() - 1)),
        );
        let selected = selected_id.and_then(|id| p.pages[self.page.get()].node_index(&id));
        b.borrow_mut().push(self.p.replace(p));
        self.select(selected);
        self.refresh();
        self.msg(if redo {
            tr("Изменение повторено")
        } else {
            tr("Изменение отменено")
        })
    }
    fn select(self: &Ui, i: Option<usize>) {
        self.port.set(None);
        self.sel.set(i);
        self.inspect();
        self.canvas.queue_draw();
        if let Some(design) = self.design.borrow().as_ref() {
            design.selection();
            design.queue_sync();
        }
        if let Some(library) = self.library.borrow().as_ref() {
            library.queue_sync();
        }
    }
    fn sidebar(self: &Ui) {
        self.syncing_screen.set(true);
        let names: Vec<_> = self
            .p
            .borrow()
            .pages
            .iter()
            .map(|p| p.name.clone())
            .collect();
        let current_names: Vec<String> = self
            .screen
            .model()
            .map(|model| {
                (0..model.n_items())
                    .filter_map(|i| {
                        model
                            .item(i)
                            .and_then(|item| item.downcast::<gtk::StringObject>().ok())
                            .map(|item| item.string().to_string())
                    })
                    .collect()
            })
            .unwrap_or_default();
        if current_names != names {
            self.screen.set_model(Some(&gtk::StringList::new(
                &names.iter().map(String::as_str).collect::<Vec<_>>(),
            )));
        }
        if self.screen.selected() != self.page.get() as u32 {
            self.screen.set_selected(self.page.get() as u32);
        }
        self.syncing_screen.set(false);
        clear(&self.pages);
        for (i, p) in self.p.borrow().pages.iter().enumerate() {
            let u = self.clone();
            let b = button(
                &self.pages,
                "view-grid-symbolic",
                &p.name,
                &p.name,
                move || {
                    u.page.set(i);
                    u.select(None);
                    u.sidebar();
                    u.home()
                },
            );
            if i == self.page.get() {
                b.add_css_class("active")
            }
        }
    }
    fn home(&self) {
        self.scroll.hadjustment().set_value(0.);
        self.scroll.vadjustment().set_value(0.)
    }
    fn add(self: &Ui, k: usize) {
        if self.p.borrow().pages[self.page.get()].nodes.len() >= 2000
            || self.p.borrow().object_count() >= 10_000
        {
            self.msg(tr("This graph has reached its block limit."));
            return;
        }
        let z = self.zoom.get();
        let parent = if self.workspace.visible_child_name().as_deref() == Some("design")
            && block_visible(k)
        {
            self.sel
                .get()
                .and_then(|i| {
                    self.p.borrow().pages[self.page.get()]
                        .nodes
                        .get(i)
                        .filter(|n| block_container(n.kind))
                        .map(|n| n.id.clone())
                })
                .unwrap_or_default()
        } else {
            String::new()
        };
        let x = (self.scroll.hadjustment().value() / z + 32.).min(3800.);
        let y = (self.scroll.vadjustment().value() / z + 32.).min(2900.);
        self.edit(|p| {
            let page = &mut p.pages[self.page.get()];
            let mut pos = (x, y);
            for row in 0..30 {
                for col in 0..2 {
                    let a = x + col as f64 * 232.;
                    let b = y + row as f64 * 112.;
                    if a <= 3800.
                        && b <= 2900.
                        && page
                            .nodes
                            .iter()
                            .all(|n| (n.x - a).abs() > 200. || (n.y - b).abs() > 98.)
                    {
                        pos = (a, b);
                        break;
                    }
                }
                if pos != (x, y)
                    || page
                        .nodes
                        .iter()
                        .all(|n| (n.x - x).abs() > 200. || (n.y - y).abs() > 98.)
                {
                    break;
                }
            }
            let i = page.add(k, pos.0, pos.1, i18n::in_language(&p.language, DEFAULT[k]));
            if !parent.is_empty() {
                let _ = page.set_parent(i, &parent);
            }
            if k == 19 {
                page.nodes[i].config.options = ["Option 1", "Option 2", "Option 3"]
                    .iter()
                    .map(|s| i18n::in_language(&p.language, s).to_owned())
                    .collect();
            }
            if matches!(k, 24 | 25 | 28) {
                let matching = p
                    .variables
                    .iter()
                    .find(|v| k != 28 || v.kind == app_data::ValueKind::List)
                    .map(|v| v.name.clone());
                if let Some(name) = matching {
                    page.nodes[i].config.variable = name;
                } else if k == 28 {
                    let mut name = "records".to_owned();
                    let mut suffix = 2;
                    while p.variables.iter().any(|v| v.name == name) {
                        name = format!("records_{suffix}");
                        suffix += 1;
                    }
                    p.variables.push(app_data::Variable {
                        name: name.clone(),
                        kind: app_data::ValueKind::List,
                        initial: serde_json::json!([]),
                        persistent: true,
                    });
                    page.nodes[i].config.variable = name;
                }
            }
            self.sel.set(Some(i));
            self.scroll
                .vadjustment()
                .clamp_page(pos.1 * z, (pos.1 + 100.) * z);
            self.scroll
                .hadjustment()
                .clamp_page(pos.0 * z, (pos.0 + 204.) * z)
        });
        self.port.set(None);
        self.inspect();
        self.msg(tr("Блок добавлен • Для связи нажмите правый контакт блока"))
    }
    fn field(self: &Ui, name: &str, value: &str, f: impl Fn(&mut Project, String) + 'static) {
        self.props.append(&label(tr(name), "dim-label"));
        let e = gtk::Entry::new();
        e.set_text(value);
        e.set_max_length(0);
        let u = self.clone();
        e.connect_changed(move |e| {
            u.edit(|p| f(p, e.text().to_string()));
            u.sidebar()
        });
        self.props.append(&e)
    }
    fn inspect(self: &Ui) {
        let panel = &self.props;
        clear(panel);
        let p = self.p.borrow();
        let j = self.page.get();
        let page = &p.pages[j];
        let Some(i) = self.sel.get() else {
            panel.append(&label(tr("Проект"), "title-3"));
            self.field(tr("Название"), &p.name, |p, v| p.name = v);
            self.field(
                tr("Название схемы"),
                &page.name,
                move |p, v| p.pages[j].name = v,
            );
            let studio = self.clone();
            button(
                panel,
                "document-properties-symbolic",
                tr("Application variables"),
                tr("Define data and choose what is saved"),
                move || {
                    studio.variables();
                },
            );
            self.page_configuration(j);
            if p.pages.len() > 1 {
                let u = self.clone();
                button(
                    panel,
                    "user-trash-symbolic",
                    tr("Удалить схему"),
                    tr("Удалить текущую схему"),
                    move || {
                        u.edit(|p| {
                            let _ = p.remove_page(j);
                        });
                        u.page.set(0);
                        u.refresh()
                    },
                );
            }
            let info = label(
                tr(
                    "Выберите блок на холсте для настройки. Нажмите на свободное место, чтобы вернуться к проекту.",
                ),
                "dim-label",
            );
            info.set_wrap(true);
            panel.append(&info);
            return;
        };
        let n = &page.nodes[i];
        panel.append(&label(tr(BLOCKS[n.kind]), "title-3"));
        let h = label(tr(block_help(n.kind)), "dim-label");
        h.set_wrap(true);
        h.set_max_width_chars(23);
        panel.append(&h);
        if n.kind == 5 {
            let options = ["%H:%M", "%H:%M:%S", "%d.%m.%Y"];
            let list =
                gtk::DropDown::from_strings(&[tr("Часы и минуты"), tr("С секундами"), tr("Дата")]);
            list.set_selected(options.iter().position(|&v| v == n.text).unwrap_or(0) as u32);
            let u = self.clone();
            list.connect_selected_notify(move |l| {
                u.edit(|p| p.pages[j].nodes[i].text = options[l.selected() as usize].into())
            });
            panel.append(&list)
        } else if n.kind != 6 {
            self.field(
                if n.kind == 4 {
                    tr("Сравнить с")
                } else {
                    tr("Значение")
                },
                &n.text,
                move |p, v| p.pages[j].nodes[i].text = v,
            )
        }
        if n.kind == 10 || n.kind == 11 {
            let u = self.clone();
            button(
                panel,
                "utilities-terminal-symbolic",
                tr("Редактировать код"),
                tr("Исходный код и пробный запуск"),
                move || u.code_editor(j, i),
            );
        }
        self.block_configuration(j, i, n);
        self.object_configuration(j, i, n);
        self.field(
            tr("Группа перемещения"),
            &n.group,
            move |p, v| p.pages[j].nodes[i].group = v,
        );
        if block_visible(n.kind) {
            panel.append(&label(tr("В окне приложения"), "heading"));
            for (name, value) in [
                ("Слева", n.layout.left),
                ("Сверху", n.layout.top),
                ("Мин. ширина", n.layout.width),
                ("Мин. высота", n.layout.height),
            ] {
                let line = Panel::new(Horizontal, 6);
                let title = label(tr(name), "dim-label");
                title.set_hexpand(true);
                line.append(&title);
                let spin = gtk::SpinButton::with_range(0., 10000., 1.);
                spin.set_value(value.into());
                line.append(&spin);
                panel.append(&line);
                let u = self.clone();
                spin.connect_value_changed(move |s| {
                    u.edit(|p| {
                        let layout = &mut p.pages[j].nodes[i].layout;
                        let field = match name {
                            "Слева" => &mut layout.left,
                            "Сверху" => &mut layout.top,
                            "Мин. ширина" => &mut layout.width,
                            _ => &mut layout.height,
                        };
                        *field = s.value_as_int();
                    })
                });
            }
            let accent = gtk::CheckButton::with_label(tr("Выделить элемент"));
            accent.set_active(n.layout.accent);
            let u = self.clone();
            accent.connect_toggled(move |b| {
                u.edit(|p| p.pages[j].nodes[i].layout.accent = b.is_active())
            });
            panel.append(&accent);
            let u = self.clone();
            button(
                panel,
                "applications-graphics-symbolic",
                tr("Оформление…"),
                tr("Цвета, шрифт и изображение"),
                move || {
                    let node = u.p.borrow().pages[j].nodes[i].clone();
                    let studio = u.clone();
                    customize::open(&u.w, node, move |node| {
                        studio.edit(|p| p.pages[j].nodes[i] = node.clone());
                        studio.inspect();
                    });
                },
            );
        }
        panel.append(&label(tr("На схеме"), "heading"));
        let row = Panel::new(Horizontal, 4);
        panel.append(&row);
        for (axis, v, max) in [("X", n.x, 3800.), ("Y", n.y, 2900.)] {
            row.append(&label(axis, "dim-label"));
            let s = gtk::SpinButton::with_range(0., max, 1.);
            s.set_width_chars(4);
            s.set_value(v);
            let u = self.clone();
            s.connect_value_changed(move |s| {
                u.edit(|p| {
                    let n = &mut p.pages[j].nodes[i];
                    if axis == "X" {
                        n.x = s.value()
                    } else {
                        n.y = s.value()
                    }
                })
            });
            row.append(&s)
        }
        panel.append(&gtk::Separator::new(Horizontal));
        panel.append(&label(tr("СВЯЗИ"), "caption-heading"));
        self.connection_picker(j, i, page);
        for (idx, edge) in page.links.iter().enumerate() {
            let (a, b) = (edge.from, edge.to);
            if a == i || b == i {
                let u = self.clone();
                button(
                    panel,
                    "edit-delete-symbolic",
                    &format!(
                        "{} {} → {} {}",
                        a + 1,
                        tr(edge.outlet.label()),
                        b + 1,
                        tr(edge.inlet.label())
                    ),
                    tr("Разорвать связь"),
                    move || {
                        u.edit(|p| {
                            p.pages[j].links.remove(idx);
                        });
                        u.inspect()
                    },
                );
            }
        }
        let u = self.clone();
        button(
            panel,
            "user-trash-symbolic",
            tr("Удалить блок"),
            tr("Удалить со связями"),
            move || {
                u.edit(|p| {
                    p.pages[j].remove(i);
                    p.prune_references();
                });
                u.select(None)
            },
        )
        .add_css_class("error")
    }
    fn zoom(&self, v: f64) {
        let z = v.clamp(0.05, 2.);
        self.zoom.set(z);
        self.scale.set_text(&format!("{:.0} %", z * 100.));
        self.canvas.set_content_width((4000. * z) as i32);
        self.canvas.set_content_height((3000. * z) as i32);
        self.canvas.queue_draw()
    }
    fn start(self: &Ui, x: f64, y: f64) {
        self.canvas.grab_focus();
        self.drag.replace(None);
        let (x, y) = (x / self.zoom.get(), y / self.zoom.get());
        let j = self.page.get();
        let p = self.p.borrow().clone();
        let page = &p.pages[j];
        let Some((i, n)) = page
            .nodes
            .iter()
            .enumerate()
            .rev()
            .find(|(_, n)| x >= n.x - 11. && x <= n.x + 203. && y >= n.y && y <= n.y + 88.)
        else {
            self.select(None);
            self.msg(tr("Выберите блок в библиотеке слева"));
            return;
        };
        if let Some(output) = output_at(n, x, y) {
            self.select(Some(i));
            self.port.set(Some((i, output)));
            self.canvas.queue_draw();
            self.msg(&i18n::format(
                "Output {} selected. Choose an input port; click the background to cancel.",
                &[tr(output.label())],
            ));
            return;
        }
        if let Some((from, output)) = self.port.take() {
            let input = input_at(n, x, y).unwrap_or_else(|| default_inlet(n.kind));
            let mut result = Ok(());
            self.edit(|p| result = p.pages[j].connect_ports(from, output, i, input));
            self.msg(&result.err().unwrap_or_else(|| tr("Связь добавлена").into()));
            self.select(Some(i));
            return;
        }
        self.select(Some(i));
        if input_at(n, x, y).is_some() {
            self.msg(tr("Choose an output port, then an input port."));
        } else {
            self.drag.replace(Some((p, i)));
        }
    }
    fn motion(&self, x: f64, y: f64) {
        if let Some((p, i)) = &*self.drag.borrow() {
            let d = |v: f64| {
                let a = v / self.zoom.get();
                if self.grid.get() {
                    (a / 8.).round() * 8.
                } else {
                    a.round()
                }
            };
            let j = self.page.get();
            let mut now = self.p.borrow_mut();
            now.pages[j] = p.pages[j].clone();
            now.pages[j].drag(*i, d(x), d(y));
            self.canvas.queue_draw()
        }
    }
    fn end(self: &Ui) {
        if let Some((p, _)) = self.drag.take() {
            if p != *self.p.borrow() {
                self.remember(p);
                self.inspect();
                self.msg(tr("Положение обновлено"))
            }
        }
    }
    fn draw(&self, c: &gtk::cairo::Context) {
        let z = self.zoom.get();
        c.scale(z, z);
        let color = |rgb: u32| {
            c.set_source_rgb(
                (rgb >> 16) as f64 / 255.,
                ((rgb >> 8) & 255) as f64 / 255.,
                (rgb & 255) as f64 / 255.,
            )
        };
        color(0x11141c);
        let _ = c.paint();
        if self.grid.get() {
            color(0x353949);
            let (x, y, r, b) = c.clip_extents().unwrap_or_default();
            for i in (x / 24.) as i32..=(r / 24.) as i32 {
                for j in (y / 24.) as i32..=(b / 24.) as i32 {
                    c.rectangle((i * 24) as f64, (j * 24) as f64, 1.7, 1.7)
                }
            }
            let _ = c.fill();
        }
        let p = self.p.borrow();
        let page = &p.pages[self.page.get()];
        for edge in &page.links {
            let (a, b) = (edge.from, edge.to);
            let (l, r) = (&page.nodes[a], &page.nodes[b]);
            let (x, y) = output_port_position(l, edge.outlet);
            let (u, v) = input_port_position(r, edge.inlet);
            color(outlet_color(edge.outlet));
            c.set_line_width(2.5);
            c.move_to(x, y);
            if x >= u && (y - v).abs() > 110. {
                let mid = (y + v) / 2.;
                c.curve_to(x + 44., y, x + 44., mid, x, mid);
                c.line_to(u, mid);
                c.curve_to(u - 44., mid, u - 44., v, u, v);
            } else {
                c.curve_to(x + 75., y, u - 75., v, u, v);
            }
            let _ = c.stroke();
            c.move_to(u - 6., v);
            c.line_to(u - 16., v - 5.);
            c.line_to(u - 16., v + 5.);
            let _ = c.fill();
        }
        for (i, n) in page.nodes.iter().enumerate() {
            let (x, y) = (n.x, n.y);
            let accent = match n.kind {
                0 => 0x67daca,
                1 | 7 | 9 | 18 | 19 | 21 => 0x74baff,
                2 | 8 | 20 | 23 => 0x6ee0bf,
                4 | 15 => 0xf7bf74,
                5 | 6 | 17 => 0xf5a782,
                10 | 11 => 0xeacb6d,
                _ => 0xc09bff,
            };
            let rect = |x: f64, y: f64, w: f64, h: f64, r: f64| {
                c.new_sub_path();
                for (a, b, t) in [
                    (x + w - r, y + r, -1.),
                    (x + w - r, y + h - r, 0.),
                    (x + r, y + h - r, 1.),
                    (x + r, y + r, 2.),
                ] {
                    let k = std::f64::consts::FRAC_PI_2;
                    c.arc(a, b, r, k * t, k * (t + 1.))
                }
                c.close_path()
            };
            let txt = |x, y, s: &str, size, bold| {
                c.select_font_face(
                    "Sans",
                    gtk::cairo::FontSlant::Normal,
                    if bold {
                        gtk::cairo::FontWeight::Bold
                    } else {
                        gtk::cairo::FontWeight::Normal
                    },
                );
                c.set_font_size(size);
                c.move_to(x, y);
                let _ = c.show_text(&s.replace('\0', ""));
            };
            if !n.group.is_empty() {
                color(0xbaaaff);
                txt(
                    x,
                    y - 6.,
                    &n.group.chars().take(22).collect::<String>(),
                    11.,
                    true,
                )
            }
            rect(x, y, 192., 88., 12.);
            color(0x212534);
            let _ = c.fill_preserve();
            color(if self.sel.get() == Some(i) {
                0xa794ff
            } else {
                0x404657
            });
            c.set_line_width(2.);
            let _ = c.stroke();
            color(accent);
            txt(x + 15., y + 28., tr(BLOCKS[n.kind]), 14., true);
            color(0x939bb1);
            txt(x + 156., y + 28., &format!("#{}", i + 1), 11., false);
            let inputs = block_inlets(n.kind);
            let outputs = block_outlets(n.kind);
            let content_left = if inputs.len() > 1 { 56. } else { 14. };
            let content_right = if outputs.len() > 1 { 60. } else { 14. };
            let content_width = 192. - content_left - content_right;
            color(0x303647);
            rect(x + content_left, y + 42., content_width, 32., 6.);
            let _ = c.fill();
            color(0xe6e9f3);
            let _ = c.save();
            c.rectangle(x + content_left + 2., y + 42., content_width - 7., 32.);
            c.clip();
            txt(x + content_left + 8., y + 63., &n.text, 13., false);
            let _ = c.restore();
            for &input in inputs {
                let (port_x, port_y) = input_port_position(n, input);
                color(accent);
                c.new_sub_path();
                c.arc(port_x, port_y, 6., 0., std::f64::consts::TAU);
                let _ = c.fill();
                if inputs.len() > 1 {
                    color(0xc6cede);
                    txt(x + 11., port_y + 3.5, tr(input.label()), 10., true);
                }
            }
            for &output in outputs {
                let (port_x, port_y) = output_port_position(n, output);
                color(if self.port.get() == Some((i, output)) {
                    0xffffff
                } else {
                    outlet_color(output)
                });
                c.new_sub_path();
                c.arc(port_x, port_y, 6., 0., std::f64::consts::TAU);
                let _ = c.fill();
                if outputs.len() > 1 {
                    color(outlet_color(output));
                    c.select_font_face(
                        "Sans",
                        gtk::cairo::FontSlant::Normal,
                        gtk::cairo::FontWeight::Bold,
                    );
                    c.set_font_size(10.);
                    let text = tr(output.label());
                    let width = c
                        .text_extents(text)
                        .map(|extent| extent.x_advance())
                        .unwrap_or(42.);
                    txt(x + 181. - width, port_y + 3.5, text, 10., true);
                }
            }
        }
    }
    fn reset(self: &Ui, p: Project, path: Option<PathBuf>) {
        self.drag.replace(None);
        self.saved.replace(path.as_ref().map(|_| p.clone()));
        self.path.replace(path);
        self.p.replace(p);
        self.page.set(0);
        self.sel.set(None);
        self.port.set(None);
        self.past.borrow_mut().clear();
        self.future.borrow_mut().clear();
        self.zoom(1.);
        self.home();
        self.refresh();
        self.after_reset();
        self.msg(tr("Проект открыт"))
    }
    fn confirm(self: &Ui, f: impl Fn() + 'static) {
        self.confirm_changes(f);
    }
    fn create(self: &Ui) -> gtk::Window {
        self.gallery(false)
    }
    fn file(self: &Ui, save: bool) {
        self.choose_file(save, None);
    }
    fn write(&self, path: PathBuf) {
        if let Err(error) = self.save_to(path) {
            self.msg(&error);
        }
    }
    fn output(self: &Ui, mode: u8) {
        if !self.valid_snapshot() {
            return;
        }
        if self.busy.get() {
            self.msg(tr("Дождитесь завершения сборки"));
            return;
        }
        let dir = glib::user_data_dir()
            .join("forma")
            .join(format!("project-{}", glib::real_time()));
        if let Err(e) = fs::create_dir_all(dir.parent().unwrap()) {
            self.msg(&e.to_string());
            return;
        }
        self.session.last_export.replace(Some(dir.clone()));
        if let Err(e) = build::export(&self.p.borrow(), &dir) {
            self.msg(&e);
            return;
        }
        if mode == 0 {
            self.msg(&i18n::format("Экспорт • {}", &[&dir.display().to_string()]));
            let _ = gio::AppInfo::launch_default_for_uri(
                &gio::File::for_path(dir).uri(),
                None::<&gio::AppLaunchContext>,
            );
            return;
        }
        self.busy.set(true);
        self.msg(tr(
            "Сборка Cargo… Первая сборка может занять несколько минут",
        ));
        let t = std::thread::spawn(move || build::compile(&dir, mode == 2));
        let mut t = Some(t);
        let u = self.clone();
        glib::timeout_add_local(Duration::from_millis(250), move || {
            if !t.as_ref().unwrap().is_finished() {
                return glib::ControlFlow::Continue;
            }
            u.busy.set(false);
            u.msg(
                &t.take()
                    .unwrap()
                    .join()
                    .unwrap_or_else(|_| Err(tr("Сбой сборки").into()))
                    .unwrap_or_else(|e| e),
            );
            glib::ControlFlow::Break
        });
    }
    fn code_editor(self: &Ui, page: usize, index: usize) {
        let node = self.p.borrow().pages[page].nodes[index].clone();
        let window = gtk::Window::builder()
            .title(&format!("{} · {}", tr(BLOCKS[node.kind]), node.text))
            .transient_for(&self.w)
            .modal(true)
            .default_width(800)
            .default_height(650)
            .build();
        let body = Panel::new(Vertical, 10);
        padded(&body, 16);
        window.set_child(Some(&body));
        let info = label(
            tr(
                "Код получает сигнал через stdin. Вывод stdout передаётся дальше по связям. Выполняется с правами вашего пользователя. Python требует python3, Rust — rustc и стандартную библиотеку.",
            ),
            "dim-label",
        );
        info.set_wrap(true);
        body.append(&info);
        let editor = gtk::TextView::new();
        editor.set_monospace(true);
        editor.set_left_margin(12);
        editor.set_top_margin(12);
        editor.buffer().set_text(&node.code);
        let scroll = gtk::ScrolledWindow::new();
        scroll.set_vexpand(true);
        scroll.set_child(Some(&editor));
        body.append(&scroll);
        let input = gtk::Entry::new();
        input.set_placeholder_text(Some(tr("Входной текст для проверки")));
        body.append(&input);
        let result = gtk::TextView::new();
        result.set_editable(false);
        result.set_monospace(true);
        result.set_wrap_mode(gtk::WrapMode::WordChar);
        let log = gtk::ScrolledWindow::new();
        log.set_height_request(130);
        log.set_child(Some(&result));
        body.append(&log);
        let row = Panel::new(Horizontal, 8);
        body.append(&row);
        let test = gtk::Button::with_label(tr("Проверить код"));
        row.append(&test);
        let source = editor.buffer();
        let output = result.buffer();
        test.connect_clicked(move |button| {
            let code = source
                .text(&source.start_iter(), &source.end_iter(), false)
                .to_string();
            if code.len() > 256 * 1024 {
                output.set_text(tr("Максимальный размер кода — 256 КБ"));
                return;
            }
            let input = input.text().to_string();
            button.set_sensitive(false);
            output.set_text(tr("Выполнение…"));
            let job = std::thread::spawn(move || scripting::execute(node.kind, &code, &input));
            let mut job = Some(job);
            let button = button.downgrade();
            let output = output.clone();
            glib::timeout_add_local(Duration::from_millis(50), move || {
                if !job.as_ref().unwrap().is_finished() {
                    return glib::ControlFlow::Continue;
                }
                let text = match job.take().unwrap().join() {
                    Ok(Ok(value)) => i18n::format("Результат\n{}", &[&value]),
                    Ok(Err(error)) => error,
                    Err(_) => tr("Сбой исполнителя").into(),
                };
                output.set_text(&text);
                if let Some(button) = button.upgrade() {
                    button.set_sensitive(true)
                }
                glib::ControlFlow::Break
            });
        });
        let studio = self.clone();
        let weak = window.downgrade();
        let output = result.buffer();
        button(
            &row,
            "object-select-symbolic",
            tr("Применить"),
            tr("Сохранить код"),
            move || {
                let buffer = editor.buffer();
                let code = buffer
                    .text(&buffer.start_iter(), &buffer.end_iter(), false)
                    .to_string();
                if code.len() > 256 * 1024 {
                    output.set_text(tr("Максимальный размер кода — 256 КБ"));
                    return;
                }
                studio.edit(|p| p.pages[page].nodes[index].code = code);
                if let Some(w) = weak.upgrade() {
                    w.close()
                }
            },
        );
        window.present();
    }
    fn add_scheme(self: &Ui) {
        self.gallery(true);
    }

    fn layout_editor(self: &Ui) -> gtk::Window {
        let page_index = self.page.get();
        let draft = Rc::new(RefCell::new(self.p.borrow().pages[page_index].clone()));
        let dialog = gtk::Window::builder()
            .title(tr("Макет интерфейса"))
            .transient_for(&self.w)
            .modal(true)
            .default_width(720)
            .default_height(500)
            .build();
        let body = Panel::new(Vertical, 6);
        dialog.set_child(Some(&body));
        let bar = Panel::new(Horizontal, 8);
        padded(&bar, 8);
        body.append(&bar);
        let hint = label(tr("Перетащите элементы окна"), "heading");
        hint.set_hexpand(true);
        bar.append(&hint);
        let scroll = gtk::ScrolledWindow::new();
        scroll.set_vexpand(true);
        body.append(&scroll);
        let plane = gtk::Fixed::new();
        plane.set_size_request(1600, 1000);
        scroll.set_child(Some(&plane));
        let horizontal = gtk::SpinButton::with_range(0., 10000., 1.);
        let vertical = gtk::SpinButton::with_range(0., 10000., 1.);
        let selected = Rc::new(Cell::new(None::<usize>));
        let syncing = Rc::new(Cell::new(false));
        let items = Rc::new(RefCell::new(Vec::<(usize, gtk::Widget)>::new()));
        for (axis, spin) in [("X", &horizontal), ("Y", &vertical)] {
            bar.append(&label(axis, "heading"));
            bar.append(spin);
            spin.set_sensitive(false);
            let selected = selected.clone();
            let syncing = syncing.clone();
            let data = draft.clone();
            let surface = plane.downgrade();
            let items = items.clone();
            spin.connect_value_changed(move |spin| {
                if syncing.get() {
                    return;
                }
                if let (Some(index), Some(surface)) = (selected.get(), surface.upgrade()) {
                    let mut data = data.borrow_mut();
                    let layout = &mut data.nodes[index].layout;
                    if axis == "X" {
                        layout.left = spin.value_as_int()
                    } else {
                        layout.top = spin.value_as_int()
                    }
                    if let Some((_, child)) = items.borrow().iter().find(|(id, _)| *id == index) {
                        surface.move_(child, layout.left.into(), layout.top.into());
                    }
                }
            });
        }
        let choose = {
            let selected = selected.clone();
            let syncing = syncing.clone();
            let x = horizontal.clone();
            let y = vertical.clone();
            let hint = hint.clone();
            let data = draft.clone();
            let items = items.clone();
            Rc::new(move |index: usize| {
                selected.set(Some(index));
                syncing.set(true);
                let data = data.borrow();
                let node = &data.nodes[index];
                hint.set_text(&format!("{} · #{}", tr(BLOCKS[node.kind]), index + 1));
                for (id, item) in items.borrow().iter() {
                    if *id == index {
                        item.add_css_class("layout-selected")
                    } else {
                        item.remove_css_class("layout-selected")
                    }
                }
                x.set_sensitive(true);
                y.set_sensitive(true);
                x.set_value(node.layout.left.into());
                y.set_value(node.layout.top.into());
                syncing.set(false);
            })
        };
        for (index, node) in draft.borrow().nodes.iter().enumerate() {
            if !block_visible(node.kind) {
                continue;
            }
            let item = appearance::widget(node);
            items.borrow_mut().push((index, item.clone()));
            let click = gtk::GestureClick::new();
            click.set_propagation_phase(gtk::PropagationPhase::Capture);
            let pick = choose.clone();
            click.connect_pressed(move |_, _, _, _| pick(index));
            item.add_controller(click);
            item.set_tooltip_text(Some(tr(BLOCKS[node.kind])));
            item.set_size_request(node.layout.width, node.layout.height);
            plane.put(&item, node.layout.left.into(), node.layout.top.into());
            let gesture = gtk::GestureDrag::new();
            gesture.set_propagation_phase(gtk::PropagationPhase::Capture);
            let start = Rc::new(Cell::new((0, 0)));
            let origin = start.clone();
            let data = draft.clone();
            let pick = choose.clone();
            let hit_child = item.downgrade();
            gesture.connect_drag_begin(move |g, x, y| {
                let data_ref = data.borrow();
                let bounds = &data_ref.nodes[index].layout;
                let hit = hit_child.upgrade().is_some_and(|child| {
                    x >= bounds.left as f64
                        && y >= bounds.top as f64
                        && x < (bounds.left + child.width().max(32)) as f64
                        && y < (bounds.top + child.height().max(32)) as f64
                });
                drop(data_ref);
                if !hit {
                    g.set_state(gtk::EventSequenceState::Denied);
                    return;
                }
                pick(index);
                let data = data.borrow();
                let layout = &data.nodes[index].layout;
                origin.set((layout.left, layout.top));
                g.set_state(gtk::EventSequenceState::Claimed);
            });
            let surface = plane.downgrade();
            let child = item.downgrade();
            let data = draft.clone();
            let update = choose.clone();
            gesture.connect_drag_update(move |_, dx, dy| {
                if let (Some(surface), Some(child)) = (surface.upgrade(), child.upgrade()) {
                    let mut data = data.borrow_mut();
                    let layout = &mut data.nodes[index].layout;
                    let (x, y) = start.get();
                    layout.left = (x + dx.round() as i32).clamp(0, 10000);
                    layout.top = (y + dy.round() as i32).clamp(0, 10000);
                    surface.move_(&child, layout.left.into(), layout.top.into());
                    drop(data);
                    update(index);
                }
            });
            plane.add_controller(gesture);
        }
        if let Some((index, _)) = items.borrow().first() {
            choose(*index)
        }
        let cleanup = items.clone();
        dialog.connect_destroy(move |_| cleanup.borrow_mut().clear());
        let weak = dialog.downgrade();
        let studio = self.clone();
        button(
            &bar,
            "object-select-symbolic",
            tr("Применить"),
            tr("Сохранить расположение"),
            move || {
                studio.edit(|p| p.pages[page_index] = draft.borrow().clone());
                studio.inspect();
                if let Some(w) = weak.upgrade() {
                    w.close()
                }
            },
        );
        dialog.present();
        dialog
    }
    fn help(&self) {
        let w = gtk::Window::builder()
            .title(tr("Справочник Forma"))
            .transient_for(&self.w)
            .default_width(580)
            .default_height(610)
            .build();
        let s = gtk::ScrolledWindow::new();
        let b = Panel::new(Vertical, 12);
        padded(&b, 24);
        let guide = if i18n::language() == "ru" {
            include_str!("help.txt")
        } else {
            include_str!("help_en.txt")
        };
        for section in guide.trim().split("\n\n") {
            let (title, body) = section.split_once('\n').unwrap();
            b.append(&label(title, "title-2"));
            let l = label(body, "body");
            l.set_wrap(true);
            l.set_selectable(true);
            b.append(&l)
        }
        s.set_child(Some(&b));
        w.set_child(Some(&s));
        w.present()
    }
}
fn read(path: &std::path::Path) -> Result<Project, String> {
    project_store::read_project(path)
}
fn setup(app: &adw::Application, initial_file: Option<PathBuf>, startup: onboarding::Startup) {
    adw::StyleManager::default().set_color_scheme(adw::ColorScheme::ForceDark);
    let css = gtk::CssProvider::new();
    css.load_from_data(include_str!("style.css"));
    gtk::style_context_add_provider_for_display(&gtk::gdk::Display::default().unwrap(), &css, 800);
    let w = gtk::ApplicationWindow::builder()
        .application(app)
        .title("Forma")
        .default_width(1440)
        .default_height(820)
        .build();
    let root = Panel::new(Vertical, 0);
    let overlay = gtk::Overlay::new();
    overlay.set_child(Some(&root));
    w.set_child(Some(&overlay));
    let header = gtk::HeaderBar::new();
    w.set_titlebar(Some(&header));
    let left = Panel::new(Horizontal, 4);
    let right = Panel::new(Horizontal, 4);
    left.set_widget_name("studio-toolbar-left");
    right.set_widget_name("studio-toolbar-right");
    header.pack_start(&left);
    header.pack_end(&right);
    let brand = label("Forma", "brand");
    left.append(&brand);
    let p = studio_demo::create(i18n::language());
    let session = studio_release::Session::new();
    if let Some(preferences) = startup.preferences {
        session.preferences.replace(preferences);
    }
    let u = Rc::new(Studio {
        app: app.clone(),
        session,
        w: w.clone(),
        editor_root: root.clone(),
        header: header.clone(),
        overlay,
        tour: Default::default(),
        onboarding_offered: Cell::new(false),
        saved: RefCell::new(Some(p.clone())),
        p: RefCell::new(p),
        page: Cell::new(0),
        sel: Cell::new(None),
        port: Cell::new(None),
        past: Default::default(),
        future: Default::default(),
        path: Default::default(),
        canvas: gtk::DrawingArea::new(),
        props: Panel::new(Vertical, 12),
        pages: Panel::new(Vertical, 3),
        status: label(
            tr("Ready · Select an object to edit its properties, events and data bindings."),
            "status",
        ),
        title: label("", "heading"),
        zoom: Cell::new(1.),
        scale: label("100 %", "heading"),
        grid: Cell::new(true),
        busy: Cell::new(false),
        scroll: gtk::ScrolledWindow::new(),
        drag: Default::default(),
        clipboard: Default::default(),
        workspace: gtk::Stack::new(),
        design: Default::default(),
        library: Default::default(),
        screen: gtk::DropDown::from_strings(&[]),
        syncing_screen: Cell::new(false),
    });
    u.title.set_ellipsize(gtk::pango::EllipsizeMode::End);
    u.title.set_max_width_chars(28);
    header.set_title_widget(Some(&u.title));
    macro_rules! act {
        ($b:expr,$ic:expr,$s:expr,$tip:expr,$id:ident,$f:expr) => {{
            let $id = u.clone();
            button($b, concat!($ic, "-symbolic"), $s, $tip, move || {
                $f;
            })
        }};
    }
    act!(&left, "document-new", "", tr("Новый проект"), a, a.create());
    act!(
        &left,
        "document-open",
        "",
        tr("Открыть проект"),
        a,
        a.file(false)
    );
    act!(&left, "document-save", "", tr("Сохранить"), a, {
        let path = a.path.borrow().clone();
        if let Some(p) = path {
            a.write(p)
        } else {
            a.file(true)
        }
    });
    act!(
        &left,
        "document-save-as",
        "",
        tr("Сохранить как"),
        a,
        a.file(true)
    );
    left.append(&gtk::Separator::new(Vertical));
    act!(&left, "edit-undo", "", tr("Отменить"), a, a.history(false));
    act!(&left, "edit-redo", "", tr("Повторить"), a, a.history(true));
    act!(
        &right,
        "document-send",
        "",
        tr("Экспорт Rust / GTK4"),
        a,
        a.output(0)
    );
    act!(
        &right,
        "applications-graphics",
        tr("Design"),
        tr("Design the current screen"),
        a,
        a.workspace.set_visible_child_name("design")
    );
    act!(&right, "system-run", "", tr("Собрать"), a, a.output(1));
    act!(
        &right,
        "view-reveal",
        tr("Просмотр"),
        tr("Предпросмотр"),
        a,
        a.preview_checked()
    )
    .set_widget_name("studio-preview");
    act!(
        &right,
        "media-playback-start",
        tr("Запуск"),
        tr("Собрать и запустить"),
        a,
        a.run_checked()
    )
    .add_css_class("primary");
    act!(&right, "help-browser", "", tr("Справочник"), a, a.help());
    let body = Panel::new(Horizontal, 0);
    body.set_vexpand(true);
    root.append(&body);
    let nav = Panel::new(Vertical, 4);
    padded(&nav, 14);
    let ns = gtk::ScrolledWindow::new();
    ns.set_policy(gtk::PolicyType::Never, gtk::PolicyType::Automatic);
    ns.set_hexpand(false);
    ns.set_width_request(210);
    ns.set_child(Some(&nav));
    body.append(&ns);
    let row = Panel::new(Horizontal, 8);
    nav.append(&row);
    let l = label(tr("СХЕМЫ"), "section");
    l.set_hexpand(true);
    row.append(&l);
    act!(
        &row,
        "list-add",
        "",
        tr("Добавить схему"),
        a,
        a.add_scheme()
    );
    nav.append(&u.pages);
    nav.append(&gtk::Separator::new(Horizontal));
    act!(
        &nav,
        "document-properties",
        tr("Variables"),
        tr("Application variables"),
        a,
        {
            a.variables();
        }
    );
    u.block_library(&nav);
    let center = Panel::new(Vertical, 0);
    center.set_hexpand(true);
    center.set_vexpand(true);
    body.append(&center);
    let workspace_bar = Panel::new(Horizontal, 8);
    padded(&workspace_bar, 8);
    workspace_bar.append(&label(tr("Screen"), "dim-label"));
    u.screen.set_widget_name("studio-screen");
    u.screen.set_tooltip_text(Some(tr("Choose a screen")));
    workspace_bar.append(&u.screen);
    act!(
        &workspace_bar,
        "list-add",
        "",
        tr("Add screen"),
        a,
        a.add_scheme()
    );
    let weak = Rc::downgrade(&u);
    u.screen.connect_selected_notify(move |choice| {
        if let Some(studio) = weak.upgrade() {
            if studio.syncing_screen.get() {
                return;
            }
            let page = choice.selected() as usize;
            if page >= studio.p.borrow().pages.len() || page == studio.page.get() {
                return;
            }
            studio.page.set(page);
            studio.select(None);
            studio.sidebar();
            studio.home();
        }
    });
    let workspaces = gtk::StackSwitcher::new();
    workspaces.set_stack(Some(&u.workspace));
    workspaces.set_halign(gtk::Align::End);
    workspaces.set_hexpand(true);
    workspace_bar.append(&workspaces);
    center.append(&workspace_bar);
    u.workspace.set_hexpand(true);
    u.workspace.set_vexpand(true);
    u.workspace.set_widget_name("studio-workspace");
    u.workspace
        .set_transition_type(gtk::StackTransitionType::None);
    center.append(&u.workspace);
    let design = studio_design::Designer::new(&u);
    u.workspace
        .add_titled(&design.widget(), Some("design"), tr("Design"));
    u.design.replace(Some(design.clone()));
    let mid = Panel::new(Vertical, 0);
    mid.set_hexpand(true);
    u.workspace.add_titled(&mid, Some("logic"), tr("Logic"));
    let tools = Panel::new(Horizontal, 5);
    tools.add_css_class("tools");
    mid.append(&tools);
    let name = label(tr("Редактор схем"), "heading");
    name.set_hexpand(true);
    tools.append(&name);
    act!(
        &tools,
        "edit-find",
        "",
        tr("Find in project"),
        a,
        a.find_blocks()
    );
    act!(
        &tools,
        "view-list",
        "",
        tr("Workflow outline"),
        a,
        a.outline()
    );
    act!(
        &tools,
        "object-flip-horizontal",
        "",
        tr("Arrange graph"),
        a,
        a.arrange_graph()
    );
    act!(
        &tools,
        "emblem-ok",
        "",
        tr("Check project"),
        a,
        a.validate_project()
    );
    act!(
        &tools,
        "utilities-terminal",
        "",
        tr("Debug preview"),
        a,
        a.debug_checked()
    );
    let grid = gtk::ToggleButton::new();
    grid.set_icon_name("view-grid-symbolic");
    grid.set_tooltip_text(Some(tr("Сетка и привязка")));
    grid.set_active(true);
    let a = u.clone();
    grid.connect_toggled(move |b| {
        a.grid.set(b.is_active());
        a.canvas.queue_draw()
    });
    tools.append(&grid);
    act!(
        &tools,
        "zoom-out",
        "",
        tr("Уменьшить"),
        a,
        a.zoom(a.zoom.get() - 0.1)
    );
    tools.append(&u.scale);
    act!(
        &tools,
        "zoom-in",
        "",
        tr("Увеличить"),
        a,
        a.zoom(a.zoom.get() + 0.1)
    );
    act!(
        &tools,
        "zoom-fit-best",
        "",
        tr("Fit graph"),
        a,
        a.fit_graph()
    );
    u.scroll.set_vexpand(true);
    mid.append(&u.scroll);
    u.scroll.set_child(Some(&u.canvas));
    u.zoom(1.);
    let a = u.clone();
    u.canvas.set_draw_func(move |_, c, _, _| a.draw(c));
    let drag = gtk::GestureDrag::new();
    let a = u.clone();
    drag.connect_drag_begin(move |_, x, y| a.start(x, y));
    let a = u.clone();
    drag.connect_drag_update(move |_, x, y| a.motion(x, y));
    let a = u.clone();
    drag.connect_drag_end(move |_, _, _| a.end());
    u.canvas.add_controller(drag.clone());
    let library = studio_library::Library::new(&u);
    u.workspace
        .add_titled(&library.data_widget(), Some("data"), tr("Data"));
    u.workspace.add_titled(
        &library.components_widget(),
        Some("components"),
        tr("Components"),
    );
    u.workspace.add_titled(
        &library.resources_widget(),
        Some("resources"),
        tr("Resources"),
    );
    u.library.replace(Some(library.clone()));
    let weak = Rc::downgrade(&u);
    let navigation = ns.downgrade();
    u.workspace.connect_visible_child_name_notify(move |stack| {
        if let Some(nav) = navigation.upgrade() {
            nav.set_visible(stack.visible_child_name().as_deref() == Some("logic"));
        }
        if let Some(studio) = weak.upgrade() {
            let active = stack
                .visible_child_name()
                .is_some_and(|name| name == "design");
            if let Some(design) = studio.design.borrow().as_ref() {
                design.set_active(active);
            }
            if let Some(library) = studio.library.borrow().as_ref() {
                library.queue_sync();
            }
        }
    });
    u.workspace.set_visible_child_name("design");
    ns.set_visible(false);
    design.set_active(true);
    let inspector = Panel::new(Vertical, 20);
    padded(&inspector, 18);
    inspector.append(&label(tr("ИНСПЕКТОР"), "section"));
    inspector.append(&u.props);
    let ps = gtk::ScrolledWindow::new();
    ps.set_widget_name("studio-inspector");
    ps.set_hexpand(false);
    ps.set_width_request(290);
    ps.set_policy(gtk::PolicyType::Never, gtk::PolicyType::Automatic);
    ps.set_child(Some(&inspector));
    body.append(&ps);
    u.status.set_ellipsize(gtk::pango::EllipsizeMode::Middle);
    u.status.set_selectable(true);
    root.append(&u.status);
    let a = u.clone();
    w.connect_close_request(move |_| {
        onboarding::cancel(&a);
        if a.saved.borrow().as_ref() == Some(&*a.p.borrow()) {
            let _ = project_store::remove_recovery(&a.session.recovery_path);
            return glib::Propagation::Proceed;
        }
        let app = a.app.clone();
        let recovery = a.session.recovery_path.clone();
        a.confirm(move || {
            let _ = project_store::remove_recovery(&recovery);
            app.quit();
        });
        glib::Propagation::Stop
    });
    studio_release::install(&u, &header);
    u.refresh();
    w.present();
    studio_release::startup_with_onboarding(&u, initial_file, startup.tour);
    if let Some(notice) = startup.notice {
        u.msg(&notice);
    }
    let initial = u.clone();
    glib::idle_add_local_once(move || initial.fit_graph());
    if std::env::var_os("FORMA_TEST").is_some() {
        if let Ok(mode) = std::env::var("FORMA_CAPTURE") {
            glib::timeout_add_local_once(Duration::from_millis(300), move || {
                if mode.starts_with("onboarding-") {
                    onboarding_checks::capture(&u, &mode);
                } else {
                    feature_checks::capture(&u, &mode);
                }
            });
            return;
        }
        glib::timeout_add_local_once(Duration::from_millis(550), move || smoke(u, drag));
    }
}
fn smoke(u: Ui, drag: gtk::GestureDrag) {
    onboarding_checks::run(&u);
    let dialog = u.create();
    let controls = descendants(dialog.upcast_ref());
    let kind = controls
        .iter()
        .find(|w| w.widget_name() == "create-kind")
        .unwrap()
        .clone()
        .downcast::<gtk::DropDown>()
        .unwrap();
    kind.set_selected(2);
    controls
        .iter()
        .find(|w| w.widget_name() == "template-0")
        .unwrap()
        .clone()
        .downcast::<gtk::Button>()
        .unwrap()
        .emit_clicked();
    controls
        .iter()
        .find(|w| w.widget_name() == "create-template")
        .unwrap()
        .clone()
        .downcast::<gtk::Button>()
        .unwrap()
        .emit_clicked();
    assert_eq!(u.p.borrow().kind, 2);
    assert_eq!(
        u.p.borrow().pages[0].name,
        templates::catalog(i18n::language())[0].title
    );
    assert_eq!(
        u.p.borrow().pages[0].nodes.len(),
        templates::create(0, i18n::language()).nodes.len()
    );
    assert!(u.valid_snapshot());
    for k in [0, 2, 3] {
        let preview = runtime::preview(&u.app, &Project::new(k, true), false);
        glib::timeout_add_local_once(Duration::from_millis(400), move || preview.close());
    }
    u.reset(Project::new(1, false), None);
    u.zoom(1.);
    u.add(1);
    u.add(2);
    drag.emit_by_name::<()>("drag-begin", &[&70f64, &60f64]);
    drag.emit_by_name::<()>("drag-update", &[&16f64, &112f64]);
    drag.emit_by_name::<()>("drag-end", &[&16f64, &112f64]);
    assert_eq!(u.p.borrow().pages[0].nodes[0].x, 48.);
    assert_eq!(u.p.borrow().pages[0].nodes[0].layout.left, 24);
    let layout = u.layout_editor();
    let body = layout.child().unwrap();
    let scroll = body
        .last_child()
        .unwrap()
        .downcast::<gtk::ScrolledWindow>()
        .unwrap();
    let mut plane = scroll.child().unwrap();
    while !plane.is::<gtk::Fixed>() {
        plane = plane.first_child().unwrap();
    }
    while glib::MainContext::default().pending() {
        glib::MainContext::default().iteration(false);
    }
    plane.allocate(1600, 1000, -1, None);

    let controllers = plane.observe_controllers();
    let drag = (0..controllers.n_items())
        .rev()
        .find_map(|k| controllers.item(k)?.downcast::<gtk::GestureDrag>().ok())
        .unwrap();
    drag.emit_by_name::<()>("drag-begin", &[&25f64, &25f64]);
    drag.emit_by_name::<()>("drag-update", &[&42f64, &18f64]);
    let x = body
        .first_child()
        .unwrap()
        .first_child()
        .unwrap()
        .next_sibling()
        .unwrap()
        .next_sibling()
        .unwrap()
        .downcast::<gtk::SpinButton>()
        .unwrap();
    assert_eq!(x.value_as_int(), 66);
    drag.emit_by_name::<()>("drag-update", &[&52f64, &28f64]);
    assert_eq!(x.value_as_int(), 76);
    drag.emit_by_name::<()>("drag-update", &[&52f64, &28f64]);
    assert_eq!(x.value_as_int(), 76);
    x.set_value(92.);
    body.first_child()
        .unwrap()
        .last_child()
        .unwrap()
        .downcast::<gtk::Button>()
        .unwrap()
        .emit_clicked();
    assert_eq!(u.p.borrow().pages[0].nodes[0].layout.left, 92);
    assert_eq!(u.p.borrow().pages[0].nodes[0].x, 48.);
    u.props
        .first_child()
        .unwrap()
        .next_sibling()
        .unwrap()
        .next_sibling()
        .unwrap()
        .next_sibling()
        .unwrap()
        .downcast::<gtk::Entry>()
        .unwrap()
        .set_text("Проверка");
    assert_eq!(u.p.borrow().pages[0].nodes[0].text, "Проверка");
    u.start(240., 188.);
    u.start(280., 60.);
    assert_eq!(u.p.borrow().pages[0].links, [Connection::new(0, 1)]);
    u.history(false);
    assert!(u.p.borrow().pages[0].links.is_empty());
    u.history(true);
    let path = std::env::temp_dir().join(format!("forma-{}.json", glib::real_time()));
    u.write(path.clone());
    let p = read(&path).unwrap();
    assert_eq!(*u.p.borrow(), p);
    fs::remove_file(path).unwrap();
    u.reset(p, None);
    let w = runtime::preview(&u.app, &u.p.borrow(), false);
    let mut nodes = vec![w.clone().upcast::<gtk::Widget>()];
    let mut btn = None;
    let mut labels = vec![];
    while let Some(n) = nodes.pop() {
        if let Ok(b) = n.clone().downcast::<gtk::Button>() {
            btn = Some(b);
            continue;
        }
        if let Ok(l) = n.clone().downcast::<gtk::Label>() {
            labels.push(l)
        }
        let mut child = n.first_child();
        while let Some(c) = child {
            child = c.next_sibling();
            nodes.push(c)
        }
    }
    btn.unwrap().emit_clicked();
    assert!(labels.iter().any(|l| l.text() == "Проверка"));
    studio_release::verify_release(&u);
    feature_checks::run(&u);
    data_checks::run(&u);
    editor_data_checks::run(&u);
    studio_design_checks::run(&u);
    studio_inspector_checks::run(&u);
    studio_runtime_checks::run(&u.app, false);
    studio_demo_checks::run(&u);
    verify_customization(&u);
    u.reset(Project::new(1, true), None);
    u.edit(|p| {
        p.name = if p.language == "ru" {
            "Forma · оформление и код"
        } else {
            "Forma · appearance and code"
        }
        .into();
        p.pages[0].nodes[0].appearance.background = "#6956dc".into();
        p.pages[0].nodes[0].appearance.foreground = "#ffffff".into();
        p.pages[0].nodes[0].appearance.radius = 18;
        p.pages[0].nodes[0].appearance.image = include_bytes!("../tests/image.png").to_vec();
        for kind in 2..SCHEME_NAMES.len() {
            p.pages.push(Page::template(kind))
        }
        p.pages.push(feature_checks::export_page());
        let mut tasks = templates::create(10, &p.language);
        templates::attach_variables(10, p, &mut tasks);
        p.pages.push(tasks);
    });
    u.select(Some(0));
    let dir = std::env::current_dir()
        .unwrap()
        .join(format!("sample-{}", glib::real_time()));
    build::export(&u.p.borrow(), &dir).unwrap();
    let path = dir.clone();
    let job = std::thread::spawn(move || build::compile(&path, false));
    glib::timeout_add_local_once(Duration::from_millis(900), move || {
        println!("{}", job.join().unwrap().unwrap());
        println!("SMOKE OK");
        u.app.quit()
    });
    println!("EXPORT {}", dir.display());
}
fn descendants(root: &gtk::Widget) -> Vec<gtk::Widget> {
    let mut all = vec![];
    let mut pending = vec![root.clone()];
    while let Some(widget) = pending.pop() {
        let mut child = widget.first_child();
        while let Some(next) = child {
            child = next.next_sibling();
            pending.push(next)
        }
        all.push(widget);
    }
    all
}
fn verify_customization(studio: &Ui) {
    let mut node = studio.p.borrow().pages[0].nodes[0].clone();
    node.appearance.image = include_bytes!("../tests/image.png").to_vec();
    appearance::texture(&node.appearance.image).expect("Embedded PNG must decode");
    node.appearance.image_only = true;
    node.appearance.background = "#6956dc".into();
    node.appearance.foreground = "#ffffff".into();
    node.appearance.border = "#9b8cff".into();
    node.layout.width = 200;
    node.layout.height = 72;
    let saved = Rc::new(RefCell::new(None));
    let target = saved.clone();
    let dialog = customize::open(&studio.w, node, move |node| {
        target.replace(Some(node));
    });
    let widgets = descendants(dialog.upcast_ref());
    let font = widgets
        .iter()
        .filter_map(|w| w.clone().downcast::<gtk::SpinButton>().ok())
        .find(|s| s.adjustment().upper() == 160.)
        .unwrap();
    font.set_value(26.);
    let apply = widgets
        .iter()
        .filter_map(|w| w.clone().downcast::<gtk::Button>().ok())
        .find(|b| b.label().as_deref() == Some(tr("Применить")))
        .unwrap();
    apply.emit_clicked();
    let node = saved.borrow().clone().unwrap();
    assert_eq!(node.appearance.font_size, 26);
    let rendered = appearance::widget(&node);
    assert!(descendants(&rendered).iter().any(|w| w.is::<gtk::Image>()));
    assert_eq!(rendered.width_request(), 200);
    let p = Project {
        version: PROJECT_VERSION,
        data_id: app_data::new_data_id(),
        variables: vec![],
        language: i18n::language().into(),
        name: "Проверка кода".into(),
        kind: 1,
        pages: vec![Page::template(5), Page::template(6)],
        components: vec![],
    };
    let window = runtime::preview(&studio.app, &p, false);
    let widgets = descendants(window.upcast_ref());
    let entries: Vec<_> = widgets
        .iter()
        .filter_map(|w| w.clone().downcast::<gtk::Entry>().ok())
        .collect();
    assert_eq!(entries.len(), 2);
    for entry in entries {
        entry.set_text("сквозная проверка");
        entry.emit_activate();
    }
    let started = std::time::Instant::now();
    loop {
        while glib::MainContext::default().pending() {
            glib::MainContext::default().iteration(false);
        }
        let count = widgets
            .iter()
            .filter_map(|w| w.downcast_ref::<gtk::Label>())
            .filter(|l| l.text() == "СКВОЗНАЯ ПРОВЕРКА")
            .count();
        if count == 2 {
            break;
        }
        assert!(
            started.elapsed() < Duration::from_secs(8),
            "Python/Rust did not reach output labels"
        );
        std::thread::sleep(Duration::from_millis(20));
    }
    window.close();
    // Keep the customization window visible long enough for the test display to capture it.
    customize::open(&studio.w, node, |_| {});
    println!("CUSTOMIZATION AND CODE OK");
}
fn main() {
    let options = match cli::parse(std::env::args_os().skip(1)) {
        Ok(options) => options,
        Err(error) => {
            eprintln!("Forma: {error}");
            std::process::exit(2);
        }
    };
    match options.mode {
        cli::Mode::Help => {
            println!("{}", cli::HELP);
            return;
        }
        cli::Mode::Version => {
            println!("Forma {}", env!("CARGO_PKG_VERSION"));
            return;
        }
        cli::Mode::Doctor => {
            println!("{}", diagnostics::report());
            if diagnostics::check_build().is_err() {
                std::process::exit(1);
            }
            return;
        }
        cli::Mode::Gui => {}
    }
    studio_release::initialize_language(options.language.as_deref());
    let app = adw::Application::builder()
        .application_id("io.forma.Studio")
        .flags(gio::ApplicationFlags::NON_UNIQUE)
        .build();
    app.connect_activate(move |app| onboarding::launch(app, options.project.clone()));
    app.connect_shutdown(|_| jobs::terminate_all());
    app.run_with_args(&["forma"]);
}
