//! A first-launch welcome and a read-only tour of the real editor.
//!
//! The first-launch opportunity is consumed on disk before any dialog opens.
//! Closing a window or interrupting a tour must never bring it back next time.
use crate::i18n::{self, tr};
use crate::project_store::{self, Preferences};
use crate::{Horizontal, Panel, Studio, Ui, Vertical, label, padded};
use gtk::{gio, glib, prelude::*};
use std::{
    cell::{Cell, RefCell},
    path::{Path, PathBuf},
    rc::{Rc, Weak},
};

#[derive(Default)]
pub struct Startup {
    pub preferences: Option<Preferences>,
    pub tour: bool,
    pub notice: Option<String>,
}

/// `None` means that the one automatic welcome has already been consumed.
/// This is only called for an ordinary GUI launch, never for CLI or fixtures.
pub fn consume_first_launch(path: &Path) -> Result<Option<Preferences>, String> {
    // Avoid touching existing or damaged profiles merely to migrate onboarding.
    if project_store::read_preferences(path).onboarding_first_launch_seen {
        return Ok(None);
    }
    // NON_UNIQUE permits simultaneous launches. Hold the same filesystem lock
    // across the reread and atomic write so only one process gets the welcome.
    use std::fs::{self, OpenOptions};
    use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
    if let Some(parent) = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(parent)
            .map_err(|error| error.to_string())?;
    }
    let lock_path = path.with_extension("onboarding.lock");
    if fs::symlink_metadata(&lock_path).is_ok_and(|metadata| metadata.file_type().is_symlink()) {
        return Err(format!(
            "Cannot use a symbolic link as the onboarding lock: {}",
            lock_path.display()
        ));
    }
    let lease = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .mode(0o600)
        .open(&lock_path)
        .map_err(|error| error.to_string())?;
    if !lease
        .metadata()
        .map_err(|error| error.to_string())?
        .is_file()
    {
        return Err(format!(
            "The onboarding lock is not a regular file: {}",
            lock_path.display()
        ));
    }
    lease.lock().map_err(|error| error.to_string())?;
    let mut preferences = project_store::read_preferences(path);
    if preferences.onboarding_first_launch_seen {
        return Ok(None);
    }
    preferences.onboarding_first_launch_seen = true;
    project_store::write_preferences(path, &preferences)?;
    Ok(Some(preferences))
}

pub fn launch(app: &adw::Application, project: Option<PathBuf>) {
    // Re-activating an application must not create a second welcome or editor.
    if let Some(window) = app.active_window() {
        window.present();
        return;
    }
    if std::env::var_os("FORMA_TEST").is_some() {
        crate::setup(app, project, Startup::default());
        return;
    }
    let path = crate::studio_release::preferences_path();
    match consume_first_launch(&path) {
        Ok(None) => crate::setup(app, project, Startup::default()),
        Err(error) => {
            let mut preferences = project_store::read_preferences(&path);
            preferences.onboarding_first_launch_seen = true;
            crate::setup(
                app,
                project,
                Startup {
                    preferences: Some(preferences),
                    notice: Some(format!(
                        "{}: {error}",
                        tr(
                            "First-launch settings could not be saved. Open Settings to start the tour."
                        )
                    )),
                    ..Startup::default()
                },
            );
        }
        Ok(Some(preferences)) => {
            let weak = app.downgrade();
            welcome_window(app, preferences, path, move |startup| {
                if let Some(app) = weak.upgrade() {
                    crate::setup(&app, project.clone(), startup);
                }
            });
        }
    }
}

/// Construct the actual welcome controls separately so the GTK smoke checks can
/// exercise their callbacks without constructing a second editor or project.
pub fn welcome_window(
    app: &adw::Application,
    preferences: Preferences,
    path: PathBuf,
    ready: impl Fn(Startup) + 'static,
) -> gtk::ApplicationWindow {
    crate::studio_release::apply_theme(&preferences.theme);
    let window = gtk::ApplicationWindow::builder()
        .application(app)
        .title(tr("Welcome to Forma"))
        .default_width(600)
        .default_height(440)
        .build();
    window.set_widget_name("forma-welcome");
    let header = gtk::HeaderBar::new();
    header.set_title_widget(Some(&label("Forma", "title-3")));
    window.set_titlebar(Some(&header));
    let scroll = gtk::ScrolledWindow::new();
    scroll.set_policy(gtk::PolicyType::Never, gtk::PolicyType::Automatic);
    let content = Panel::new(Vertical, 18);
    padded(&content, 30);
    let title = label(tr("Welcome to Forma"), "title-1");
    title.set_wrap(true);
    content.append(&title);
    let intro = label(
        tr(
            "Create Linux apps with visual tools. Choose your interface language, then take a short tour of your workspace.",
        ),
        "body",
    );
    intro.set_wrap(true);
    intro.set_max_width_chars(54);
    content.append(&intro);
    content.append(&label("Language · Язык", "heading"));
    let languages = gtk::DropDown::from_strings(&["English", "Русский"]);
    languages.set_widget_name("welcome-language");
    languages.set_tooltip_text(Some("Choose your language · Выберите язык"));
    // CLI/environment overrides seed the first picker. A conscious choice here
    // wins for this session; ordinary override precedence resumes next launch.
    languages.set_selected(u32::from(i18n::language() == "ru"));
    content.append(&languages);
    let note = label(
        tr(
            "You can change the language and start the tour again in Settings. Existing project text keeps its own language.",
        ),
        "dim-label",
    );
    note.set_wrap(true);
    note.set_max_width_chars(54);
    content.append(&note);
    let actions = Panel::new(Horizontal, 10);
    actions.set_halign(gtk::Align::End);
    let skip = gtk::Button::with_label(tr("Skip tour"));
    skip.set_widget_name("welcome-skip");
    let start = gtk::Button::with_label(tr("Start tour"));
    start.set_widget_name("welcome-start");
    start.add_css_class("suggested-action");
    actions.append(&skip);
    actions.append(&start);
    content.append(&actions);
    scroll.set_child(Some(&content));
    window.set_child(Some(&scroll));

    let weak = window.downgrade();
    let start_label = start.clone();
    let skip_label = skip.clone();
    languages.connect_selected_notify(move |choice| {
        i18n::set_language(if choice.selected() == 1 { "ru" } else { "en" });
        if let Some(window) = weak.upgrade() {
            window.set_title(Some(tr("Welcome to Forma")));
        }
        title.set_label(tr("Welcome to Forma"));
        intro.set_label(tr("Create Linux apps with visual tools. Choose your interface language, then take a short tour of your workspace."));
        note.set_label(tr("You can change the language and start the tour again in Settings. Existing project text keeps its own language."));
        start_label.set_label(tr("Start tour"));
        skip_label.set_label(tr("Skip tour"));
    });

    let accepted = Rc::new(Cell::new(false));
    let ready = Rc::new(ready);
    for (button, tour) in [(&start, true), (&skip, false)] {
        let accepted = accepted.clone();
        let ready = ready.clone();
        let languages = languages.downgrade();
        let weak = window.downgrade();
        let mut preferences = preferences.clone();
        let path = path.clone();
        // Each button keeps a separate immutable starting snapshot; only one
        // callback can be accepted, including reentrant activations.
        preferences.onboarding_first_launch_seen = true;
        button.connect_clicked(move |_| {
            let Some(languages) = languages.upgrade() else { return };
            if accepted.replace(true) {
                return;
            }
            let mut preferences = preferences.clone();
            preferences.language = if languages.selected() == 1 { "ru" } else { "en" }.into();
            preferences.onboarding_language_chosen = true;
            preferences.onboarding_tour_seen = !tour;
            i18n::set_language(&preferences.language);
            let notice = project_store::write_preferences(&path, &preferences)
                .err()
                .map(|error| format!("{}: {error}", tr("Your language choice could not be saved. It is active for this session.")));
            // Keep an application window alive until the editor is ready.
            ready(Startup {
                preferences: Some(preferences),
                tour,
                notice,
            });
            if let Some(window) = weak.upgrade() {
                window.close();
            }
        });
    }
    window.present();
    start.grab_focus();
    window
}

struct Step {
    workspace: &'static str,
    anchor: &'static str,
    title: &'static str,
    body: &'static str,
}

const STEPS: &[Step] = &[
    Step {
        workspace: "design",
        anchor: "design-surface",
        title: "Design your screen",
        body: "This is the live layout of your app. Add objects from the Design toolbar, choose a layout and viewport, then arrange your interface. The tour only shows the workspace; your project stays unchanged.",
    },
    Step {
        workspace: "design",
        anchor: "design-tree",
        title: "Find every object",
        body: "The object tree shows the current screen and its containers. Select an object here or on the canvas. Use the parent selector and move controls to organize it, even when it is hidden or hard to reach.",
    },
    Step {
        workspace: "design",
        anchor: "studio-inspector",
        title: "Make it your own",
        body: "The inspector follows your selection. Edit an object's text, appearance, layout, events and data bindings here. With nothing selected, it shows the project settings.",
    },
    Step {
        workspace: "logic",
        anchor: "studio-workspace",
        title: "Connect what happens",
        body: "In Logic, connect an output port to an input port to describe what your app does. Buttons, conditions and calculations work without Python. Check project helps you find broken connections before previewing.",
    },
    Step {
        workspace: "data",
        anchor: "studio-workspace",
        title: "Give your app a memory",
        body: "Data holds named values such as text, numbers, switches and lists. Bind them to objects or read and update them through logic. Choose whether each value lasts for one session or is saved between runs.",
    },
    Step {
        workspace: "components",
        anchor: "studio-workspace",
        title: "Reuse useful parts",
        body: "Save an object or a group as a component, then insert copies into other screens. Components help you reuse interface pieces and their internal behavior without rebuilding them each time.",
    },
    Step {
        workspace: "resources",
        anchor: "studio-workspace",
        title: "Keep images with the project",
        body: "Resources lists images embedded in your project. Add or replace images in an object's appearance settings, then review them here. Embedded resources travel with the project when you share it.",
    },
    Step {
        workspace: "design",
        anchor: "studio-preview",
        title: "Try it when you are ready",
        body: "Preview opens your app so you can try its behavior. Build and Run create an executable when the build tools are available. Finish the tour, then try Preview yourself. You can replay this guide from Settings → Start tour.",
    },
];

pub struct Tour {
    studio: Weak<Studio>,
    card: Panel,
    title: gtk::Label,
    body: gtk::Label,
    progress: gtk::Label,
    back: gtk::Button,
    next: gtk::Button,
    step: Cell<usize>,
    highlighted: RefCell<Option<gtk::Widget>>,
    original_workspace: String,
    original_focus: Option<gtk::Widget>,
    root_sensitive: bool,
    header_controls: Vec<(gtk::Widget, bool)>,
    actions: Vec<(gio::SimpleAction, bool)>,
    finished: Cell<bool>,
    position: Cell<Option<(i32, i32)>>,
    ticker: RefCell<Option<gtk::TickCallbackId>>,
}

/// Called once, after the startup file or recovery prompt has been handled.
/// `enabled` is a transient permission from this first launch, never a version
/// or an incomplete-tour preference that could trigger another automatic tour.
pub fn offer(studio: &Ui, enabled: bool) {
    if !enabled || studio.onboarding_offered.replace(true) {
        return;
    }
    let weak = Rc::downgrade(studio);
    glib::idle_add_local_once(move || {
        if let Some(studio) = weak.upgrade()
            && studio.w.is_visible()
        {
            start(&studio);
        }
    });
}

/// Manual replay is exposed only by Settings. Repeated activation focuses the
/// existing card, and every exit restores the view it temporarily visited.
pub fn start(studio: &Ui) {
    if let Some(tour) = studio.tour.borrow().as_ref() {
        tour.next.grab_focus();
        return;
    }
    let card = Panel::new(Vertical, 14);
    card.set_widget_name("onboarding-tour");
    card.add_css_class("tour-card");
    card.set_halign(gtk::Align::Start);
    card.set_valign(gtk::Align::Start);
    card.set_width_request(370);
    let content = Panel::new(Vertical, 14);
    padded(&content, 20);
    card.append(&content);
    let meta = Panel::new(Horizontal, 16);
    let kind = label(tr("Guided tour"), "dim-label");
    kind.set_hexpand(true);
    meta.append(&kind);
    let progress = label("", "tour-progress");
    progress.set_widget_name("tour-progress");
    meta.append(&progress);
    content.append(&meta);
    let title = label("", "title-2");
    title.set_wrap(true);
    title.set_max_width_chars(36);
    title.set_widget_name("tour-title");
    content.append(&title);
    let body = label("", "body");
    body.set_wrap(true);
    body.set_max_width_chars(43);
    body.set_widget_name("tour-description");
    content.append(&body);
    let controls = Panel::new(Horizontal, 8);
    let skip = gtk::Button::with_label(tr("Skip tour"));
    skip.set_widget_name("tour-skip");
    skip.set_tooltip_text(Some(tr(
        "Close the tour. You can start it again in Settings.",
    )));
    controls.append(&skip);
    let spacer = Panel::new(Horizontal, 0);
    spacer.set_hexpand(true);
    controls.append(&spacer);
    let back = gtk::Button::with_label(tr("Back"));
    back.set_widget_name("tour-back");
    controls.append(&back);
    let next = gtk::Button::with_label(tr("Next"));
    next.set_widget_name("tour-next");
    next.add_css_class("suggested-action");
    controls.append(&next);
    content.append(&controls);

    let actions = studio
        .w
        .list_actions()
        .iter()
        .filter_map(|name| {
            studio
                .w
                .lookup_action(name)?
                .downcast::<gio::SimpleAction>()
                .ok()
        })
        .map(|action| {
            let enabled = action.is_enabled();
            action.set_enabled(false);
            (action, enabled)
        })
        .collect();
    let header_controls = crate::descendants(studio.header.upcast_ref())
        .into_iter()
        .filter(|widget| {
            matches!(
                widget.widget_name().as_str(),
                "studio-toolbar-left" | "studio-toolbar-right" | "studio-main-menu"
            )
        })
        .map(|widget| {
            let sensitive = widget.is_sensitive();
            widget.set_sensitive(false);
            (widget, sensitive)
        })
        .collect();
    let tour = Rc::new(Tour {
        studio: Rc::downgrade(studio),
        card,
        title,
        body,
        progress,
        back,
        next,
        step: Cell::new(0),
        highlighted: RefCell::new(None),
        original_workspace: studio
            .workspace
            .visible_child_name()
            .unwrap_or_else(|| "design".into())
            .to_string(),
        original_focus: gtk::prelude::GtkWindowExt::focus(&studio.w),
        root_sensitive: studio.editor_root.is_sensitive(),
        header_controls,
        actions,
        finished: Cell::new(false),
        position: Cell::new(None),
        ticker: RefCell::new(None),
    });
    // The card is an overlay sibling, so its controls remain interactive while
    // the editor and all keyboard actions are protected from accidental edits.
    studio.editor_root.set_sensitive(false);
    studio.overlay.add_overlay(&tour.card);
    studio.tour.replace(Some(tour.clone()));

    let weak = Rc::downgrade(&tour);
    tour.back.connect_clicked(move |_| {
        if let Some(tour) = weak.upgrade() {
            tour.show(tour.step.get().saturating_sub(1));
        }
    });
    let weak = Rc::downgrade(&tour);
    tour.next.connect_clicked(move |_| {
        if let Some(tour) = weak.upgrade() {
            let next = tour.step.get() + 1;
            if next == STEPS.len() {
                tour.finish(true);
            } else {
                tour.show(next);
            }
        }
    });
    let weak = Rc::downgrade(&tour);
    skip.connect_clicked(move |_| {
        if let Some(tour) = weak.upgrade() {
            tour.finish(false);
        }
    });
    let keys = gtk::EventControllerKey::new();
    let weak = Rc::downgrade(&tour);
    keys.connect_key_pressed(move |_, key, _, _| {
        if key == gtk::gdk::Key::Escape {
            if let Some(tour) = weak.upgrade() {
                tour.finish(false);
            }
            glib::Propagation::Stop
        } else {
            glib::Propagation::Proceed
        }
    });
    tour.card.add_controller(keys);
    let weak = Rc::downgrade(&tour);
    tour.ticker
        .replace(Some(studio.overlay.add_tick_callback(move |_, _| {
            if let Some(tour) = weak.upgrade()
                && !tour.finished.get()
            {
                tour.place();
                glib::ControlFlow::Continue
            } else {
                glib::ControlFlow::Break
            }
        })));
    tour.show(0);
    tour.next.grab_focus();
}

impl Tour {
    fn show(&self, index: usize) {
        let Some(studio) = self.studio.upgrade() else {
            return;
        };
        if self.finished.get() || index >= STEPS.len() {
            return;
        }
        if let Some(previous) = self.highlighted.take() {
            previous.remove_css_class("tour-highlight");
        }
        self.step.set(index);
        let step = &STEPS[index];
        studio.workspace.set_visible_child_name(step.workspace);
        let target = crate::descendants(studio.w.upcast_ref())
            .into_iter()
            .find(|widget| widget.widget_name() == step.anchor)
            .unwrap_or_else(|| studio.workspace.clone().upcast());
        target.add_css_class("tour-highlight");
        self.highlighted.replace(Some(target));
        self.title.set_label(tr(step.title));
        self.body.set_label(tr(step.body));
        self.progress.set_label(&i18n::format(
            "{} of {}",
            &[&(index + 1).to_string(), &STEPS.len().to_string()],
        ));
        self.back.set_sensitive(index > 0);
        self.next.set_label(tr(if index + 1 == STEPS.len() {
            "Finish"
        } else {
            "Next"
        }));
        self.position.set(None);
        self.place();
    }

    fn place(&self) {
        let Some(studio) = self.studio.upgrade() else {
            return;
        };
        let bounds = self
            .highlighted
            .borrow()
            .as_ref()
            .and_then(|target| target.compute_bounds(&studio.overlay));
        let width = studio.overlay.width();
        let height = studio.overlay.height();
        let card_width = self.card.width().max(370);
        let card_height = self.card.height().max(290);
        let (x, y) = if let Some(bounds) = bounds {
            match STEPS[self.step.get()].anchor {
                "design-tree" => (
                    bounds.x() as i32 + bounds.width() as i32 + 16,
                    bounds.y() as i32 + 12,
                ),
                "studio-inspector" => (bounds.x() as i32 - card_width - 16, bounds.y() as i32 + 16),
                "studio-preview" => (bounds.x() as i32 + bounds.width() as i32 - card_width, 16),
                _ => (
                    bounds.x() as i32 + bounds.width() as i32 - card_width - 20,
                    bounds.y() as i32 + bounds.height() as i32 - card_height - 20,
                ),
            }
        } else {
            (width - card_width - 20, height - card_height - 20)
        };
        let position = (
            x.clamp(12, (width - card_width - 12).max(12)),
            y.clamp(12, (height - card_height - 12).max(12)),
        );
        if self.position.replace(Some(position)) != Some(position) {
            self.card.set_margin_start(position.0);
            self.card.set_margin_top(position.1);
        }
    }

    fn finish(&self, completed: bool) {
        let Some(studio) = self.studio.upgrade() else {
            return;
        };
        if !self.cleanup(&studio) {
            return;
        }
        studio.session.preferences.borrow_mut().onboarding_tour_seen = true;
        let saved = project_store::write_preferences(
            &crate::studio_release::preferences_path(),
            &studio.session.preferences.borrow(),
        );
        match saved {
            Ok(()) => studio.msg(tr(if completed {
                "Tour finished. You can replay it in Settings → Start tour."
            } else {
                "Tour closed. You can replay it in Settings → Start tour."
            })),
            Err(error) => studio.msg(&format!(
                "{}: {error}",
                tr("Tour closed, but its settings could not be saved.")
            )),
        }
    }

    fn cleanup(&self, studio: &Ui) -> bool {
        if self.finished.replace(true) {
            return false;
        }
        if let Some(ticker) = self.ticker.take() {
            ticker.remove();
        }
        if let Some(target) = self.highlighted.take() {
            target.remove_css_class("tour-highlight");
        }
        studio.overlay.remove_overlay(&self.card);
        studio
            .workspace
            .set_visible_child_name(&self.original_workspace);
        studio.editor_root.set_sensitive(self.root_sensitive);
        for (widget, sensitive) in &self.header_controls {
            widget.set_sensitive(*sensitive);
        }
        for (action, enabled) in &self.actions {
            action.set_enabled(*enabled);
        }
        if let Some(focus) = &self.original_focus
            && focus.is_sensitive()
            && focus.is_visible()
        {
            focus.grab_focus();
        }
        studio.tour.take();
        true
    }
}

/// Closing the editor aborts the overlay before an unsaved-work confirmation.
/// The first-launch marker was already saved, so aborting cannot repeat it.
pub fn cancel(studio: &Ui) {
    let tour = studio.tour.borrow().clone();
    if let Some(tour) = tour {
        tour.cleanup(studio);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    struct Directory(PathBuf);

    impl Directory {
        fn new() -> Self {
            let directory = std::env::temp_dir().join(format!(
                "forma-first-launch-{}-{}",
                std::process::id(),
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_nanos()
            ));
            fs::create_dir_all(&directory).unwrap();
            Self(directory)
        }
    }

    impl Drop for Directory {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn first_launch_is_consumed_before_language_or_tour_completion() {
        let directory = Directory::new();
        let path = directory.0.join("preferences.json");
        let first = consume_first_launch(&path).unwrap().unwrap();
        assert!(first.onboarding_first_launch_seen);
        assert!(!first.onboarding_language_chosen);
        assert!(!first.onboarding_tour_seen);
        // Close, crash or an interrupted tour: no completion update is needed
        // to prevent a second automatic welcome.
        for _ in 0..3 {
            assert!(consume_first_launch(&path).unwrap().is_none());
        }
        assert_eq!(project_store::read_preferences(&path), first);
    }

    #[test]
    fn upgrading_legacy_preferences_does_not_offer_a_new_welcome() {
        let directory = Directory::new();
        let path = directory.0.join("preferences.json");
        let original = br#"{"language":"ru","theme":"light"}"#;
        fs::write(&path, original).unwrap();
        assert!(consume_first_launch(&path).unwrap().is_none());
        assert_eq!(fs::read(&path).unwrap(), original);
        let preferences = project_store::read_preferences(&path);
        assert_eq!(preferences.language, "ru");
        assert_eq!(preferences.theme, "light");
        assert!(preferences.onboarding_first_launch_seen);
    }

    #[test]
    fn failed_consumption_cannot_authorize_an_unpersisted_welcome() {
        let directory = Directory::new();
        let path = directory.0.join("preferences.json");
        let link = directory.0.join("linked-preferences.json");
        project_store::write_preferences(&path, &Preferences::default()).unwrap();
        let original = fs::read(&path).unwrap();
        std::os::unix::fs::symlink(&path, &link).unwrap();
        assert!(consume_first_launch(&link).is_err());
        assert_eq!(fs::read(&path).unwrap(), original);
        assert!(!project_store::read_preferences(&path).onboarding_first_launch_seen);
    }

    #[test]
    fn damaged_existing_preferences_never_repeat_the_welcome() {
        let directory = Directory::new();
        let path = directory.0.join("preferences.json");
        let original = b"{incomplete settings from an earlier session";
        fs::write(&path, original).unwrap();
        assert!(consume_first_launch(&path).unwrap().is_none());
        assert_eq!(fs::read(&path).unwrap(), original);
        assert!(!path.with_extension("onboarding.lock").exists());
    }

    #[test]
    fn simultaneous_launches_have_exactly_one_welcome() {
        let directory = Directory::new();
        let path = directory.0.join("preferences.json");
        let barrier = std::sync::Arc::new(std::sync::Barrier::new(2));
        let handles = (0..2)
            .map(|_| {
                let path = path.clone();
                let barrier = barrier.clone();
                std::thread::spawn(move || {
                    barrier.wait();
                    consume_first_launch(&path).unwrap().is_some()
                })
            })
            .collect::<Vec<_>>();
        let winners = handles
            .into_iter()
            .map(|handle| usize::from(handle.join().unwrap()))
            .sum::<usize>();
        assert_eq!(winners, 1);
        assert!(consume_first_launch(&path).unwrap().is_none());
    }
}
