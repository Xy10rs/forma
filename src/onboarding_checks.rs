//! GTK regression checks for the actual welcome and guided-tour controls.
use crate::i18n;
use crate::onboarding::{self, Startup};
use crate::project_store;
use crate::{Ui, studio_release};
use gtk::{glib, prelude::*};
use std::{cell::RefCell, fs, rc::Rc};

fn widget(root: &impl IsA<gtk::Widget>, name: &str) -> gtk::Widget {
    crate::descendants(root.upcast_ref())
        .into_iter()
        .find(|widget| widget.widget_name() == name)
        .unwrap_or_else(|| panic!("Missing onboarding widget: {name}"))
}

fn click(root: &impl IsA<gtk::Widget>, name: &str) {
    widget(root, name)
        .downcast::<gtk::Button>()
        .unwrap()
        .emit_clicked();
}

fn settle() {
    let context = glib::MainContext::default();
    for _ in 0..200 {
        if !context.pending() {
            break;
        }
        context.iteration(false);
    }
}

fn window(name: &str) -> gtk::Window {
    gtk::Window::list_toplevels()
        .into_iter()
        .filter_map(|widget| widget.downcast::<gtk::Window>().ok())
        .find(|window| window.is_visible() && window.widget_name() == name)
        .unwrap_or_else(|| panic!("Missing onboarding window: {name}"))
}

pub fn run(studio: &Ui) {
    let original_language = i18n::language();
    let original_project = studio.p.borrow().clone();
    let original_saved = studio.saved.borrow().clone();
    let original_path = studio.path.borrow().clone();
    let original_preferences = studio.session.preferences.borrow().clone();
    let original_workspace = studio.workspace.visible_child_name().unwrap().to_string();
    let preferences_path = studio_release::preferences_path();
    let original_settings_file = fs::read(&preferences_path).ok();
    let directory = std::env::temp_dir().join(format!(
        "forma-onboarding-check-{}-{}",
        std::process::id(),
        glib::real_time()
    ));
    fs::create_dir_all(&directory).unwrap();

    // Consume before opening the welcome. Closing it without choosing anything
    // must leave this profile ineligible on every subsequent launch.
    let closed_path = directory.join("closed/preferences.json");
    let consumed = onboarding::consume_first_launch(&closed_path)
        .unwrap()
        .unwrap();
    assert!(consumed.onboarding_first_launch_seen);
    let closed = onboarding::welcome_window(&studio.app, consumed, closed_path.clone(), |_| {
        panic!("Closing the welcome must not accept a language or create an editor");
    });
    closed.close();
    assert!(
        onboarding::consume_first_launch(&closed_path)
            .unwrap()
            .is_none()
    );
    let closed_preferences = project_store::read_preferences(&closed_path);
    assert!(!closed_preferences.onboarding_language_chosen);
    assert!(!closed_preferences.onboarding_tour_seen);

    // Exercise the real language selection and Skip button. The callback sees
    // the selected language before any starter project or editor is created.
    let welcome_path = directory.join("selected/preferences.json");
    let consumed = onboarding::consume_first_launch(&welcome_path)
        .unwrap()
        .unwrap();
    let outcome = Rc::new(RefCell::new(None::<Startup>));
    let accepted = outcome.clone();
    let selected_language = if original_language == "en" {
        "ru"
    } else {
        "en"
    };
    let welcome = onboarding::welcome_window(
        &studio.app,
        consumed,
        welcome_path.clone(),
        move |startup| {
            assert_eq!(i18n::language(), selected_language);
            assert_eq!(
                crate::studio_demo::create(i18n::language()).language,
                selected_language
            );
            assert!(accepted.borrow().is_none(), "The welcome accepted twice");
            accepted.replace(Some(startup));
        },
    );
    widget(&welcome, "welcome-language")
        .downcast::<gtk::DropDown>()
        .unwrap()
        .set_selected(u32::from(selected_language == "ru"));
    assert_eq!(
        welcome.title().as_deref(),
        Some(i18n::tr("Welcome to Forma"))
    );
    let skip = widget(&welcome, "welcome-skip")
        .downcast::<gtk::Button>()
        .unwrap();
    skip.emit_clicked();
    skip.emit_clicked();
    let accepted = outcome.take().unwrap();
    assert!(!accepted.tour);
    assert!(accepted.notice.is_none());
    let chosen = accepted.preferences.unwrap();
    assert_eq!(chosen.language, selected_language);
    assert!(
        chosen.onboarding_first_launch_seen
            && chosen.onboarding_language_chosen
            && chosen.onboarding_tour_seen
    );
    assert_eq!(project_store::read_preferences(&welcome_path), chosen);
    assert!(
        onboarding::consume_first_launch(&welcome_path)
            .unwrap()
            .is_none()
    );
    assert_eq!(*studio.p.borrow(), original_project);

    // Language storage failure after successful consumption does not block the
    // editor. The selected language remains active and the caller gets a notice.
    let failed_path = directory.join("failure/preferences.json");
    let consumed = onboarding::consume_first_launch(&failed_path)
        .unwrap()
        .unwrap();
    let bytes = fs::read(&failed_path).unwrap();
    let protected_path = directory.join("preserved-preferences.json");
    fs::rename(&failed_path, &protected_path).unwrap();
    std::os::unix::fs::symlink(&protected_path, &failed_path).unwrap();
    let outcome = Rc::new(RefCell::new(None::<Startup>));
    let accepted = outcome.clone();
    let welcome =
        onboarding::welcome_window(&studio.app, consumed, failed_path.clone(), move |startup| {
            accepted.replace(Some(startup));
        });
    click(&welcome, "welcome-start");
    let accepted = outcome.take().unwrap();
    assert!(accepted.tour && accepted.notice.is_some());
    assert_eq!(accepted.preferences.unwrap().language, selected_language);
    assert_eq!(fs::read(&protected_path).unwrap(), bytes);
    assert!(
        onboarding::consume_first_launch(&failed_path)
            .unwrap()
            .is_none()
    );
    i18n::set_language(original_language);

    // A supplied project is opened in its own language after the picker. It is
    // not converted or replaced by a starter in the selected interface language.
    let supplied_path = directory.join("supplied-project.json");
    project_store::save_project(&original_project, &supplied_path, false).unwrap();
    i18n::set_language(selected_language);
    studio.onboarding_offered.set(false);
    studio_release::startup_with_onboarding(studio, Some(supplied_path.clone()), true);
    assert_eq!(*studio.p.borrow(), original_project);
    assert_eq!(studio.path.borrow().as_ref(), Some(&supplied_path));
    settle();
    assert!(studio.tour.borrow().is_some());
    assert_eq!(*studio.p.borrow(), original_project);
    click(&studio.w, "tour-skip");
    i18n::set_language(original_language);
    studio.reset(original_project.clone(), None);

    // Actual tour navigation, actual highlighted areas, and Settings replay.
    // Use a selection and an unfinished connection to catch accidental resets.
    studio.workspace.set_visible_child_name("logic");
    studio.select(Some(0));
    studio.port.set(Some((0, crate::model::Outlet::Value)));
    let project = studio.p.borrow().clone();
    let past = studio.past.borrow().clone();
    let future = studio.future.borrow().clone();
    let saved = studio.saved.borrow().clone();
    let path = studio.path.borrow().clone();
    let selection = studio.sel.get();
    let port = studio.port.get();
    let page = studio.page.get();
    let trusted = studio.session.trusted_code.get();
    studio.settings_dialog();
    let settings = window("forma-settings");
    click(&settings, "settings-start-tour");
    assert!(!settings.is_visible());
    assert!(studio.tour.borrow().is_some());
    assert_eq!(
        studio.workspace.visible_child_name().as_deref(),
        Some("design")
    );
    assert!(widget(&studio.w, "design-surface").has_css_class("tour-highlight"));
    assert!(!widget(&studio.w, "tour-back").is_sensitive());
    assert!(!studio.w.lookup_action("run").unwrap().is_enabled());
    assert!(!studio.editor_root.is_sensitive());
    assert!(
        studio.header.is_sensitive(),
        "Window close/minimize controls must stay usable"
    );
    assert!(!widget(&studio.w, "studio-preview").is_sensitive());
    assert!(!widget(&studio.w, "studio-main-menu").is_sensitive());
    onboarding::start(studio);
    assert_eq!(
        crate::descendants(studio.w.upcast_ref())
            .iter()
            .filter(|widget| widget.widget_name() == "onboarding-tour")
            .count(),
        1
    );
    click(&studio.w, "tour-next");
    assert!(widget(&studio.w, "design-tree").has_css_class("tour-highlight"));
    assert!(!widget(&studio.w, "design-surface").has_css_class("tour-highlight"));
    click(&studio.w, "tour-next");
    assert!(widget(&studio.w, "studio-inspector").has_css_class("tour-highlight"));
    click(&studio.w, "tour-back");
    assert!(widget(&studio.w, "design-tree").has_css_class("tour-highlight"));
    click(&studio.w, "tour-skip");
    assert!(studio.tour.borrow().is_none());
    assert_eq!(
        studio.workspace.visible_child_name().as_deref(),
        Some("logic")
    );
    assert!(studio.editor_root.is_sensitive() && studio.header.is_sensitive());
    assert!(studio.w.lookup_action("run").unwrap().is_enabled());
    assert!(studio.session.preferences.borrow().onboarding_tour_seen);
    assert!(
        crate::descendants(studio.w.upcast_ref())
            .iter()
            .all(|widget| !widget.has_css_class("tour-highlight"))
    );

    studio.settings_dialog();
    click(&window("forma-settings"), "settings-start-tour");
    for (index, workspace) in [
        "design",
        "design",
        "design",
        "logic",
        "data",
        "components",
        "resources",
        "design",
    ]
    .iter()
    .enumerate()
    {
        assert_eq!(
            studio.workspace.visible_child_name().as_deref(),
            Some(*workspace)
        );
        assert_eq!(
            widget(&studio.w, "tour-progress")
                .downcast::<gtk::Label>()
                .unwrap()
                .text(),
            i18n::format("{} of {}", &[&(index + 1).to_string(), "8"])
        );
        if index == 7 {
            assert!(widget(&studio.w, "studio-preview").has_css_class("tour-highlight"));
            assert_eq!(
                widget(&studio.w, "tour-next")
                    .downcast::<gtk::Button>()
                    .unwrap()
                    .label()
                    .as_deref(),
                Some(i18n::tr("Finish"))
            );
        }
        click(&studio.w, "tour-next");
    }
    assert!(studio.tour.borrow().is_none());
    assert_eq!(
        studio.workspace.visible_child_name().as_deref(),
        Some("logic")
    );
    assert_eq!(*studio.p.borrow(), project);
    assert_eq!(*studio.past.borrow(), past);
    assert_eq!(*studio.future.borrow(), future);
    assert_eq!(*studio.saved.borrow(), saved);
    assert_eq!(*studio.path.borrow(), path);
    assert_eq!(studio.sel.get(), selection);
    assert_eq!(studio.port.get(), port);
    assert_eq!(studio.page.get(), page);
    assert_eq!(studio.session.trusted_code.get(), trusted);
    assert!(!studio.busy.get());

    // A recovery prompt owns startup until the user responds. Only then may a
    // first-launch tour appear; later launches pass false and never offer it.
    let recovery = studio
        .session
        .recovery_path
        .parent()
        .unwrap()
        .join("recovery-onboarding-check.json");
    project_store::write_recovery(&recovery, &project, None).unwrap();
    studio.onboarding_offered.set(false);
    studio_release::startup_with_onboarding(studio, None, true);
    let recovery_dialog = window("startup-recovery")
        .downcast::<gtk::MessageDialog>()
        .unwrap();
    settle();
    assert!(studio.tour.borrow().is_none());
    assert!(recovery_dialog.is_visible());
    recovery_dialog.response(gtk::ResponseType::Cancel);
    drop(recovery_dialog);
    settle();
    assert!(studio.tour.borrow().is_some());
    click(&studio.w, "tour-skip");
    project_store::remove_recovery(&recovery).unwrap();
    let _ = fs::remove_file(recovery.with_extension("lock"));
    studio.onboarding_offered.set(false);
    studio_release::startup_with_onboarding(studio, None, false);
    settle();
    assert!(studio.tour.borrow().is_none());

    // Closing the editor while a tour is active must remove the overlay before
    // normal unsaved-work handling. It does not clear the consumed marker.
    studio.edit(|project| project.name.push_str(" · close check"));
    let dirty = studio.p.borrow().clone();
    onboarding::start(studio);
    studio.w.close();
    assert!(studio.tour.borrow().is_none());
    assert!(studio.editor_root.is_sensitive() && studio.header.is_sensitive());
    let confirmation = gtk::Window::list_toplevels()
        .into_iter()
        .filter_map(|widget| widget.downcast::<gtk::MessageDialog>().ok())
        .find(|dialog| {
            dialog.is_visible()
                && dialog.text().as_deref() == Some(i18n::tr("Save changes before continuing?"))
        })
        .expect("Closing a tour must reach normal unsaved-work handling");
    confirmation.response(gtk::ResponseType::Cancel);
    assert!(studio.w.is_visible());
    assert_eq!(*studio.p.borrow(), dirty);

    studio.reset(original_project, original_path);
    studio.saved.replace(original_saved);
    studio.update();
    studio.workspace.set_visible_child_name(&original_workspace);
    studio.session.preferences.replace(original_preferences);
    studio.onboarding_offered.set(false);
    match original_settings_file {
        Some(bytes) => fs::write(&preferences_path, bytes).unwrap(),
        None => {
            let _ = fs::remove_file(&preferences_path);
        }
    }
    i18n::set_language(original_language);
    fs::remove_dir_all(directory).unwrap();
    settle();
    println!("ONBOARDING FEATURES OK");
}

/// The existing isolated display writes the actual rendered windows to PNGs.
/// Capture profiles are separate from normal first-launch preferences.
pub fn capture(studio: &Ui, mode: &str) {
    match mode {
        "onboarding-welcome" => {
            onboarding::welcome_window(
                &studio.app,
                crate::project_store::Preferences {
                    language: i18n::language().into(),
                    onboarding_first_launch_seen: true,
                    ..crate::project_store::Preferences::default()
                },
                studio_release::preferences_path(),
                |_| {},
            );
            studio.w.hide();
        }
        "onboarding-tour-narrow" => {
            studio.w.set_default_size(1100, 650);
            onboarding::start(studio);
            click(&studio.w, "tour-next");
        }
        "onboarding-tour" => {
            studio.w.set_default_size(1440, 820);
            onboarding::start(studio);
        }
        _ => panic!("Unknown onboarding capture: {mode}"),
    }
    let app = studio.app.clone();
    glib::timeout_add_local_once(std::time::Duration::from_millis(1400), move || app.quit());
}
