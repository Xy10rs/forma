use crate::{appearance, i18n::tr, model::Node};
use gtk::{
    Orientation::{Horizontal, Vertical},
    prelude::*,
};
use std::{cell::RefCell, rc::Rc};

type Draft = Rc<RefCell<Node>>;
type Refresh = Rc<dyn Fn()>;

fn number(
    panel: &gtk::Box,
    title: &str,
    value: i32,
    range: (i32, i32),
    draft: &Draft,
    refresh: &Refresh,
    edit: impl Fn(&mut Node, i32) + 'static,
) {
    let row = gtk::Box::new(Horizontal, 8);
    let label = gtk::Label::new(Some(title));
    label.set_xalign(0.);
    label.set_hexpand(true);
    row.append(&label);
    let spin = gtk::SpinButton::with_range(range.0.into(), range.1.into(), 1.);
    spin.set_value(value.into());
    row.append(&spin);
    panel.append(&row);
    let draft = draft.clone();
    let refresh = refresh.clone();
    spin.connect_value_changed(move |spin| {
        edit(&mut draft.borrow_mut(), spin.value_as_int());
        refresh()
    });
}
fn toggle(
    panel: &gtk::Box,
    title: &str,
    value: bool,
    draft: &Draft,
    refresh: &Refresh,
    edit: impl Fn(&mut Node, bool) + 'static,
) {
    let button = gtk::CheckButton::with_label(title);
    button.set_active(value);
    panel.append(&button);
    let draft = draft.clone();
    let refresh = refresh.clone();
    button.connect_toggled(move |button| {
        edit(&mut draft.borrow_mut(), button.is_active());
        refresh()
    });
}
fn choice(
    panel: &gtk::Box,
    values: &[&str],
    value: usize,
    draft: &Draft,
    refresh: &Refresh,
    edit: impl Fn(&mut Node, usize) + 'static,
) {
    let dropdown = gtk::DropDown::from_strings(values);
    dropdown.set_selected(value as u32);
    panel.append(&dropdown);
    let draft = draft.clone();
    let refresh = refresh.clone();
    dropdown.connect_selected_notify(move |dropdown| {
        edit(&mut draft.borrow_mut(), dropdown.selected() as usize);
        refresh()
    });
}
pub fn open(
    parent: &gtk::ApplicationWindow,
    node: Node,
    apply: impl Fn(Node) + 'static,
) -> gtk::Window {
    let window = gtk::Window::builder()
        .title(tr("Оформление элемента"))
        .transient_for(parent)
        .modal(true)
        .default_width(760)
        .default_height(650)
        .build();
    let root = gtk::Box::new(Vertical, 12);
    {
        root.set_margin_start(16);
        root.set_margin_end(16);
        root.set_margin_top(16);
        root.set_margin_bottom(16);
    }
    window.set_child(Some(&root));
    let body = gtk::Box::new(Horizontal, 20);
    body.set_vexpand(true);
    root.append(&body);
    let controls = gtk::Box::new(Vertical, 10);
    let scroll = gtk::ScrolledWindow::new();
    scroll.set_width_request(310);
    scroll.set_hexpand(false);
    scroll.set_child(Some(&controls));
    body.append(&scroll);
    let preview = gtk::Box::new(Vertical, 12);
    preview.set_hexpand(true);
    preview.set_halign(gtk::Align::Start);
    preview.set_valign(gtk::Align::Start);
    let preview_scroll = gtk::ScrolledWindow::new();
    preview_scroll.set_hexpand(true);
    preview_scroll.set_child(Some(&preview));
    body.append(&preview_scroll);
    let draft = Rc::new(RefCell::new(node.clone()));
    let refresh: Refresh = {
        let draft = draft.clone();
        let preview = preview.clone();
        Rc::new(move || {
            while let Some(child) = preview.first_child() {
                preview.remove(&child)
            }
            let caption = gtk::Label::new(Some(tr("Предпросмотр")));
            caption.add_css_class("heading");
            preview.append(&caption);
            preview.append(&appearance::widget(&draft.borrow()));
        })
    };
    let a = &node.appearance;
    if node.kind == 1 {
        choice(
            &controls,
            &[
                tr("Обычная кнопка"),
                tr("Плоская кнопка"),
                tr("Кнопка-капсула"),
                tr("Деструктивная кнопка"),
            ],
            a.style,
            &draft,
            &refresh,
            |n, v| n.appearance.style = v,
        );
    }
    for (title, value, field) in [
        (tr("Фон"), &a.background, 0),
        (tr("Текст"), &a.foreground, 1),
        (tr("Рамка"), &a.border, 2),
    ] {
        let row = gtk::Box::new(Horizontal, 8);
        row.append(&gtk::Label::new(Some(title)));
        let color = gtk::ColorButton::new();
        if let Ok(rgba) = gtk::gdk::RGBA::parse(if value.is_empty() { "#808080" } else { value }) {
            color.set_rgba(&rgba)
        }
        row.append(&color);
        let reset = gtk::Button::with_label(tr("Тема"));
        reset.set_tooltip_text(Some(tr("Вернуть цвет темы")));
        row.append(&reset);
        controls.append(&row);
        let set = {
            let draft = draft.clone();
            let refresh = refresh.clone();
            Rc::new(move |value: String| {
                {
                    let mut draft = draft.borrow_mut();
                    let a = &mut draft.appearance;
                    *match field {
                        0 => &mut a.background,
                        1 => &mut a.foreground,
                        _ => &mut a.border,
                    } = value;
                }
                refresh();
            })
        };
        let update = set.clone();
        color.connect_color_set(move |button| {
            let c = button.rgba();
            update(format!(
                "#{:02x}{:02x}{:02x}",
                (c.red() * 255.).round() as u8,
                (c.green() * 255.).round() as u8,
                (c.blue() * 255.).round() as u8
            ));
        });
        reset.connect_clicked(move |_| set(String::new()));
    }
    number(
        &controls,
        tr("Скругление"),
        a.radius,
        (0, 100),
        &draft,
        &refresh,
        |n, v| n.appearance.radius = v,
    );
    number(
        &controls,
        tr("Толщина рамки"),
        a.border_width,
        (0, 20),
        &draft,
        &refresh,
        |n, v| n.appearance.border_width = v,
    );
    number(
        &controls,
        tr("Размер шрифта"),
        a.font_size,
        (6, 160),
        &draft,
        &refresh,
        |n, v| n.appearance.font_size = v,
    );
    toggle(
        &controls,
        tr("Жирный текст"),
        a.bold,
        &draft,
        &refresh,
        |n, v| n.appearance.bold = v,
    );
    toggle(
        &controls,
        tr("Переносить текст"),
        a.wrap,
        &draft,
        &refresh,
        |n, v| n.appearance.wrap = v,
    );
    choice(
        &controls,
        &[tr("По левому краю"), tr("По центру"), tr("По правому краю")],
        a.align,
        &draft,
        &refresh,
        |n, v| n.appearance.align = v,
    );
    number(
        &controls,
        tr("Ширина области"),
        node.layout.width,
        (0, 10000),
        &draft,
        &refresh,
        |n, v| n.layout.width = v,
    );
    number(
        &controls,
        tr("Высота области"),
        node.layout.height,
        (0, 10000),
        &draft,
        &refresh,
        |n, v| n.layout.height = v,
    );
    let help = gtk::Label::new(Some(tr(
        "0 — естественный размер. Высота задаёт минимум, длинный текст увеличивает область при переносе.",
    )));
    help.set_wrap(true);
    help.set_max_width_chars(32);
    controls.append(&help);
    let error = gtk::Label::new(None);
    error.set_wrap(true);
    error.set_max_width_chars(32);
    controls.append(&error);
    if node.kind == 1 {
        let image = gtk::Button::with_label(tr("Выбрать изображение…"));
        controls.append(&image);
        let draft_image = draft.clone();
        let refresh_image = refresh.clone();
        let weak = window.downgrade();
        image.connect_clicked(move |_| {
            let Some(parent) = weak.upgrade() else { return };
            let dialog = gtk::FileChooserNative::new(
                Some(tr("Изображение кнопки")),
                Some(&parent),
                gtk::FileChooserAction::Open,
                Some(tr("Добавить")),
                Some(tr("Отмена")),
            );
            let filter = gtk::FileFilter::new();
            filter.set_name(Some("PNG, JPEG, WebP"));
            for mime in ["image/png", "image/jpeg", "image/webp"] {
                filter.add_mime_type(mime)
            }
            dialog.add_filter(&filter);
            let draft = draft_image.clone();
            let refresh = refresh_image.clone();
            let error = error.clone();
            let hold = RefCell::new(Some(dialog.clone()));
            dialog.connect_response(move |dialog, response| {
                hold.take();
                if response != gtk::ResponseType::Accept {
                    return;
                }
                let result = (|| -> Result<(Vec<u8>, String), String> {
                    let path = dialog
                        .file()
                        .and_then(|f| f.path())
                        .ok_or(tr("Выберите локальное изображение"))?;
                    if std::fs::metadata(&path).map_err(|e| e.to_string())?.len() > 5 * 1024 * 1024
                    {
                        return Err(tr("Максимальный размер изображения — 5 МБ").into());
                    }
                    let bytes = std::fs::read(&path).map_err(|e| e.to_string())?;
                    appearance::texture(&bytes)?;
                    Ok((
                        bytes,
                        path.file_name()
                            .unwrap_or_default()
                            .to_string_lossy()
                            .into(),
                    ))
                })();
                match result {
                    Ok((bytes, name)) => {
                        let mut n = draft.borrow_mut();
                        n.appearance.image = bytes;
                        n.appearance.image_name = name;
                        drop(n);
                        error.set_text("");
                        refresh()
                    }
                    Err(message) => error.set_text(&message),
                }
            });
            dialog.show();
        });
        let remove = gtk::Button::with_label(tr("Убрать изображение"));
        controls.append(&remove);
        let data = draft.clone();
        let update = refresh.clone();
        remove.connect_clicked(move |_| {
            let mut n = data.borrow_mut();
            n.appearance.image.clear();
            n.appearance.image_name.clear();
            drop(n);
            update()
        });
        number(
            &controls,
            tr("Размер изображения"),
            a.image_size,
            (8, 512),
            &draft,
            &refresh,
            |n, v| n.appearance.image_size = v,
        );
        toggle(
            &controls,
            tr("Только изображение"),
            a.image_only,
            &draft,
            &refresh,
            |n, v| n.appearance.image_only = v,
        );
    }
    let save = gtk::Button::with_label(tr("Применить"));
    save.add_css_class("suggested-action");
    root.append(&save);
    let weak = window.downgrade();
    save.connect_clicked(move |_| {
        apply(draft.borrow().clone());
        if let Some(w) = weak.upgrade() {
            w.close()
        }
    });
    refresh();
    window.present();
    window
}
