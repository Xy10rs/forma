mod app_data;
mod appearance;
mod data_runtime_checks;
mod i18n;
mod jobs;
mod record_list;
mod scripting;
mod studio_runtime_checks;
mod toolchain;
// The model is shared with the editor; this runtime uses only part of it.
#[allow(dead_code)]
mod model;
mod runtime;
use gtk::prelude::*;
fn main() {
    let p = model::Project::parse(include_str!("../project.json")).expect("Invalid project");
    i18n::set_language(&p.language);
    let app = adw::Application::builder()
        .application_id("io.forma.Output")
        .flags(gtk::gio::ApplicationFlags::NON_UNIQUE)
        .build();
    app.connect_shutdown(|_| jobs::terminate_all());
    app.connect_activate(move |a| {
        adw::StyleManager::default().set_color_scheme(adw::ColorScheme::ForceDark);
        let w = runtime::preview(a, &p, true);
        if std::env::var_os("FORMA_TEST").is_some() {
            if std::env::var_os("FORMA_EXPECT_STUDIO").is_some() {
                studio_runtime_checks::run(a, true);
            }
            if let Ok(phase) = std::env::var("FORMA_EXPECT_PERSISTENCE") {
                data_runtime_checks::verify_export(&w, &p, &phase);
            }
            if std::env::var_os("FORMA_EXPECT_WORKFLOWS").is_some() {
                let mut pending = vec![w.clone().upcast::<gtk::Widget>()];
                let mut output = false;
                let mut progress = false;
                while let Some(widget) = pending.pop() {
                    if let Some(label) = widget.downcast_ref::<gtk::Label>() {
                        output |= label.text() == "Workflow: 42";
                    }
                    if let Some(bar) = widget.downcast_ref::<gtk::ProgressBar>() {
                        progress |= (bar.fraction() - 0.25).abs() < 0.0001;
                    }
                    let mut child = widget.first_child();
                    while let Some(next) = child {
                        child = next.next_sibling();
                        pending.push(next);
                    }
                }
                assert!(
                    output && progress,
                    "Exported workflow startup did not produce expected math/progress results"
                );
                println!("EXPORTED WORKFLOWS OK");
            }
            if let Ok(expected) = std::env::var("FORMA_EXPECT_TEXT") {
                let mut pending = vec![w.clone().upcast::<gtk::Widget>()];
                let mut labels = vec![];
                while let Some(widget) = pending.pop() {
                    if let Some(entry) = widget.downcast_ref::<gtk::Entry>() {
                        if widget.widget_name().starts_with("forma-node-") {
                            entry.set_text("проверка");
                            entry.emit_activate();
                        }
                    }
                    if let Ok(label) = widget.clone().downcast::<gtk::Label>() {
                        labels.push(label)
                    }
                    let mut child = widget.first_child();
                    while let Some(next) = child {
                        child = next.next_sibling();
                        pending.push(next)
                    }
                }
                let started = std::time::Instant::now();
                gtk::glib::timeout_add_local(std::time::Duration::from_millis(50), move || {
                    if labels
                        .iter()
                        .filter(|label| label.text() == expected)
                        .count()
                        >= 2
                    {
                        println!("EXPORTED PYTHON AND RUST OK");
                        w.close();
                        return gtk::glib::ControlFlow::Break;
                    }
                    assert!(
                        started.elapsed() < std::time::Duration::from_secs(10),
                        "Exported code did not produce expected output"
                    );
                    gtk::glib::ControlFlow::Continue
                });
            } else {
                gtk::glib::timeout_add_local_once(
                    std::time::Duration::from_millis(650),
                    move || w.close(),
                );
            }
        }
    });
    app.run();
}
