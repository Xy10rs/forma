use crate::model::Node;
use gtk::{gdk, glib, prelude::*};

pub fn texture(bytes: &[u8]) -> Result<gdk::Texture, String> {
    gdk::Texture::from_bytes(&glib::Bytes::from(bytes)).map_err(|error| error.to_string())
}

pub fn widget(node: &Node) -> gtk::Widget {
    let widget: gtk::Widget = match node.kind {
        1 => {
            let button = gtk::Button::new();
            if node.appearance.image.is_empty() {
                button.set_label(&node.text);
            } else {
                button.set_tooltip_text(Some(&node.text));
                let content = gtk::Box::new(gtk::Orientation::Horizontal, 8);
                match texture(&node.appearance.image) {
                    Ok(texture) => {
                        let image = gtk::Image::from_paintable(Some(&texture));
                        image.set_pixel_size(node.appearance.image_size);
                        content.append(&image);
                    }
                    Err(error) => {
                        content.append(&gtk::Image::from_icon_name("image-missing-symbolic"));
                        button.set_tooltip_text(Some(&error));
                    }
                }
                if !node.appearance.image_only {
                    content.append(&gtk::Label::new(Some(&node.text)));
                }
                button.set_child(Some(&content));
            }
            button.upcast()
        }
        7 | 34 => gtk::CheckButton::with_label(&node.text).upcast(),
        9 | 36 => {
            let entry = gtk::Entry::new();
            entry.set_placeholder_text(Some(&node.text));
            if node.kind == 36 {
                entry.set_visibility(false);
                entry.set_input_purpose(gtk::InputPurpose::Password);
            }
            entry.upcast()
        }
        18 => {
            let (minimum, maximum) = crate::model::numeric_range(node);
            let step = if node.config.step.is_finite() && node.config.step > 0. {
                node.config.step
            } else {
                1.
            };
            let slider =
                gtk::Scale::with_range(gtk::Orientation::Horizontal, minimum, maximum, step);
            slider.set_digits(2);
            slider.set_value(if node.config.number.is_finite() {
                node.config.number.clamp(minimum, maximum)
            } else {
                minimum
            });
            slider.set_tooltip_text(Some(&node.text));
            slider.set_hexpand(true);
            slider.upcast()
        }
        19 => {
            let options: Vec<_> = node.config.options.iter().map(String::as_str).collect();
            let dropdown = gtk::DropDown::from_strings(&options);
            dropdown.set_tooltip_text(Some(&node.text));
            dropdown.upcast()
        }
        20 => {
            let progress = gtk::ProgressBar::new();
            progress.set_show_text(true);
            progress.set_text(Some(&node.text));
            progress.set_hexpand(true);
            progress.upcast()
        }
        21 => return multiline(node).0.upcast(),
        23 => return list(node).0.upcast(),
        28 => return record_preview(node).upcast(),
        29 | 30 => gtk::Box::new(
            if node.kind == 30 {
                gtk::Orientation::Horizontal
            } else {
                gtk::Orientation::Vertical
            },
            node.layout.spacing,
        )
        .upcast(),
        31 => {
            let grid = gtk::Grid::new();
            grid.set_row_spacing(node.layout.spacing as u32);
            grid.set_column_spacing(node.layout.spacing as u32);
            grid.set_column_homogeneous(true);
            grid.upcast()
        }
        32 => {
            let frame = gtk::Frame::new(Some(&node.text));
            frame.set_child(Some(&gtk::Box::new(
                gtk::Orientation::Vertical,
                node.layout.spacing,
            )));
            frame.upcast()
        }
        33 => {
            let image = if node.appearance.image.is_empty() {
                gtk::Image::from_icon_name("image-x-generic-symbolic")
            } else {
                texture(&node.appearance.image)
                    .map(|texture| gtk::Image::from_paintable(Some(&texture)))
                    .unwrap_or_else(|_| gtk::Image::from_icon_name("image-missing-symbolic"))
            };
            image.set_pixel_size(node.appearance.image_size);
            image.set_tooltip_text(Some(&node.text));
            image.upcast()
        }
        35 => {
            let (minimum, maximum) = crate::model::numeric_range(node);
            let input = gtk::SpinButton::with_range(minimum, maximum, node.config.step);
            input.set_digits(2);
            input.set_value(node.config.number.clamp(minimum, maximum));
            input.set_tooltip_text(Some(&node.text));
            input.upcast()
        }
        37 => gtk::Separator::new(gtk::Orientation::Horizontal).upcast(),
        38 => {
            let label = gtk::Label::new(Some(&node.text));
            label.add_css_class("title-1");
            label.upcast()
        }
        39 => {
            let expander = gtk::Expander::new(Some(&node.text));
            expander.set_expanded(true);
            expander.set_child(Some(&gtk::Box::new(
                gtk::Orientation::Vertical,
                node.layout.spacing,
            )));
            expander.upcast()
        }
        40 => {
            let spinner = gtk::Spinner::new();
            spinner.set_spinning(true);
            spinner.set_tooltip_text(Some(&node.text));
            spinner.upcast()
        }
        41 => gtk::LinkButton::with_label(&node.config.url, &node.text).upcast(),
        42 => return text_area(node).0.upcast(),
        _ => gtk::Label::new(Some(&node.text)).upcast(),
    };
    apply(&widget, node);
    widget
}

/// Populate an already-created container. This is shared by the visual designer
/// and the application runtime; creating a widget never opens application data.
pub fn append_child(
    container: &gtk::Widget,
    node: &Node,
    child: &gtk::Widget,
    ordinal: usize,
) -> bool {
    match node.kind {
        29 | 30 => {
            if let Some(content) = container.downcast_ref::<gtk::Box>() {
                content.append(child);
                return true;
            }
        }
        31 => {
            if let Some(grid) = container.downcast_ref::<gtk::Grid>() {
                let columns = node.layout.columns.max(1) as usize;
                grid.attach(
                    child,
                    (ordinal % columns) as i32,
                    (ordinal / columns) as i32,
                    1,
                    1,
                );
                return true;
            }
        }
        32 | 39 => {
            let content = if let Some(frame) = container.downcast_ref::<gtk::Frame>() {
                frame.child()
            } else if let Some(expander) = container.downcast_ref::<gtk::Expander>() {
                expander.child()
            } else {
                None
            };
            if let Some(content) = content.and_then(|widget| widget.downcast::<gtk::Box>().ok()) {
                content.append(child);
                return true;
            }
        }
        _ => {}
    }
    false
}

pub fn text_area(node: &Node) -> (gtk::Box, gtk::TextBuffer, gtk::TextView) {
    let content = gtk::Box::new(gtk::Orientation::Vertical, 8);
    let caption = gtk::Label::new(Some(&node.text));
    caption.set_xalign(0.);
    content.append(&caption);
    let view = gtk::TextView::new();
    view.set_wrap_mode(gtk::WrapMode::WordChar);
    view.set_top_margin(8);
    view.set_bottom_margin(8);
    view.set_left_margin(8);
    view.set_right_margin(8);
    view.set_tooltip_text(Some(crate::i18n::tr("Press Ctrl+Enter to submit.")));
    let buffer = view.buffer();
    let scroll = gtk::ScrolledWindow::builder()
        .min_content_height(100)
        .hexpand(true)
        .build();
    scroll.set_child(Some(&view));
    content.append(&scroll);
    apply(content.upcast_ref(), node);
    (content, buffer, view)
}

pub fn multiline(node: &Node) -> (gtk::Box, gtk::TextBuffer, gtk::Button) {
    let content = gtk::Box::new(gtk::Orientation::Vertical, 8);
    let caption = gtk::Label::new(Some(&node.text));
    caption.set_xalign(0.);
    content.append(&caption);
    let view = gtk::TextView::new();
    view.set_wrap_mode(gtk::WrapMode::WordChar);
    let buffer = view.buffer();
    let scroll = gtk::ScrolledWindow::builder()
        .min_content_height(100)
        .hexpand(true)
        .build();
    scroll.set_child(Some(&view));
    content.append(&scroll);
    let send = gtk::Button::with_label(crate::i18n::tr("Send"));
    send.set_halign(gtk::Align::End);
    content.append(&send);
    apply(content.upcast_ref(), node);
    (content, buffer, send)
}

pub fn list(node: &Node) -> (gtk::Box, gtk::ListBox, gtk::Button) {
    let content = gtk::Box::new(gtk::Orientation::Vertical, 8);
    let caption = gtk::Label::new(Some(&node.text));
    caption.set_xalign(0.);
    content.append(&caption);
    let rows = gtk::ListBox::new();
    rows.set_selection_mode(gtk::SelectionMode::None);
    rows.add_css_class("boxed-list");
    let scroll = gtk::ScrolledWindow::builder()
        .min_content_height(120)
        .hexpand(true)
        .build();
    scroll.set_child(Some(&rows));
    content.append(&scroll);
    let clear = gtk::Button::with_label(crate::i18n::tr("Clear"));
    clear.set_halign(gtk::Align::End);
    content.append(&clear);
    apply(content.upcast_ref(), node);
    (content, rows, clear)
}

/// Design-time representation only. Opening the layout editor must never read
/// or write the application's saved records.
fn record_preview(node: &Node) -> gtk::Box {
    let content = gtk::Box::new(gtk::Orientation::Vertical, 8);
    let caption = gtk::Label::new(Some(&node.text));
    caption.set_xalign(0.);
    content.append(&caption);
    let row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    let entry = gtk::Entry::new();
    entry.set_placeholder_text(Some(crate::i18n::tr("Add a record")));
    entry.set_hexpand(true);
    row.append(&entry);
    row.append(&gtk::Button::with_label(crate::i18n::tr("Add")));
    content.append(&row);
    content.append(&gtk::DropDown::from_strings(&[
        crate::i18n::tr("All records"),
        crate::i18n::tr("Active records"),
        crate::i18n::tr("Completed records"),
    ]));
    let hint = gtk::Label::new(Some(crate::i18n::tr(
        "Saved records appear when the application runs.",
    )));
    hint.set_wrap(true);
    hint.add_css_class("dim-label");
    content.append(&hint);
    apply(content.upcast_ref(), node);
    content
}

pub fn apply(widget: &gtk::Widget, node: &Node) {
    let style = &node.appearance;
    if node.layout.accent && style.style != 3 {
        widget.add_css_class(if node.kind == 1 {
            "suggested-action"
        } else {
            "title-3"
        });
    }
    if node.kind == 1 {
        match style.style {
            1 => widget.add_css_class("flat"),
            2 => widget.add_css_class("pill"),
            3 => widget.add_css_class("destructive-action"),
            _ => {}
        }
    }
    let default_width = match node.kind {
        28 => 360,
        18..=21 | 23 | 29..=32 | 39 | 42 => 240,
        _ => 0,
    };
    widget.set_size_request(
        if node.layout.width > 0 {
            node.layout.width
        } else {
            default_width
        },
        node.layout.height,
    );
    widget.set_hexpand(node.layout.expand);
    widget.set_vexpand(node.layout.expand);
    let mut pending = vec![widget.clone()];
    while let Some(current) = pending.pop() {
        if let Some(label) = current.downcast_ref::<gtk::Label>() {
            label.set_xalign([0., 0.5, 1.][style.align]);
            label.set_wrap(style.wrap && node.layout.width > 0);
            label.set_wrap_mode(gtk::pango::WrapMode::WordChar);
            if node.layout.width > 0 {
                label.set_width_chars(1);
                label.set_max_width_chars(1);
                if !style.wrap {
                    label.set_ellipsize(gtk::pango::EllipsizeMode::End);
                }
            }
        }
        let mut child = current.first_child();
        while let Some(next) = child {
            child = next.next_sibling();
            pending.push(next);
        }
    }
    let name = format!("forma-style-{}", glib::monotonic_time());
    widget.add_css_class(&name);
    let mut css = format!(
        ".{name} {{ font-size: {}px; font-weight: {}; border-radius: {}px; ",
        if node.kind == 38 && style.font_size == 14 {
            28
        } else {
            style.font_size
        },
        if style.bold { 700 } else { 400 },
        if style.style == 2 { 100 } else { style.radius }
    );
    if crate::model::block_container(node.kind) {
        css.push_str(&format!("padding:{}px;", node.layout.padding));
    }
    if !style.background.is_empty() {
        css.push_str(&format!(
            "background-image:none; background-color:{};",
            style.background
        ));
    }
    if !style.foreground.is_empty() {
        css.push_str(&format!("color:{};", style.foreground));
    }
    if !style.border.is_empty() {
        css.push_str(&format!(
            "border:{}px solid {};",
            style.border_width, style.border
        ));
    }
    css.push_str("}");
    css.push_str(&format!(
        ".{name} label {{font-size:inherit; font-weight:inherit; color:inherit;}}"
    ));
    let provider = gtk::CssProvider::new();
    provider.load_from_data(&css);
    let display = widget.display();
    gtk::style_context_add_provider_for_display(&display, &provider, 900);
    widget.connect_destroy(move |_| {
        gtk::style_context_remove_provider_for_display(&display, &provider)
    });
}
