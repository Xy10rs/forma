use crate::i18n::tr;
use crate::project_store::{self, Preferences};
use crate::workflow;
use crate::{Panel, Project, Studio, Ui, Vertical, label, padded};
use gtk::{gio, glib, prelude::*};
use std::{
    cell::{Cell, RefCell},
    fs,
    path::PathBuf,
    rc::Rc,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

pub struct Session {
    pub preferences: RefCell<Preferences>,
    pub recovery_path: PathBuf,
    pub last_export: RefCell<Option<PathBuf>>,
    pub trusted_code: Cell<bool>,
    last_recovery: RefCell<Option<Project>>,
    lease: Option<fs::File>,
    recovery_error: Option<String>,
}

pub fn preferences_path() -> PathBuf {
    std::env::var_os("FORMA_STATE_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| glib::user_config_dir().join("forma"))
        .join("preferences.json")
}

fn recovery_directory() -> PathBuf {
    std::env::var_os("FORMA_STATE_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| glib::user_data_dir().join("forma"))
        .join("recovery")
}

impl Session {
    pub fn new() -> Self {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let recovery_path =
            recovery_directory().join(format!("recovery-{}-{stamp}.json", std::process::id()));
        let lease = (|| -> Result<fs::File, String> {
            use std::os::unix::fs::DirBuilderExt;
            fs::DirBuilder::new()
                .recursive(true)
                .mode(0o700)
                .create(recovery_directory())
                .map_err(|e| e.to_string())?;
            claim_recovery(&recovery_path).ok_or_else(|| "Cannot lock the recovery file".into())
        })();
        let recovery_error = lease.as_ref().err().cloned();
        Self {
            preferences: RefCell::new(project_store::read_preferences(&preferences_path())),
            recovery_path,
            lease: lease.ok(),
            recovery_error,
            last_export: RefCell::new(None),
            trusted_code: Cell::new(false),
            last_recovery: RefCell::new(None),
        }
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        if self.lease.is_some() {
            let _ = fs::remove_file(self.recovery_path.with_extension("lock"));
        }
    }
}

// A filesystem lock also works across the host/VSO PID namespace boundary.
fn claim_recovery(path: &std::path::Path) -> Option<fs::File> {
    use std::os::unix::fs::OpenOptionsExt;
    let lock_path = path.with_extension("lock");
    if fs::symlink_metadata(&lock_path).is_ok_and(|m| m.file_type().is_symlink()) {
        return None;
    }
    let file = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .mode(0o600)
        .open(lock_path)
        .ok()?;
    if !file.metadata().ok()?.is_file() {
        return None;
    }
    file.try_lock().ok()?;
    Some(file)
}

pub fn initialize_language(override_language: Option<&str>) {
    let preferences = project_store::read_preferences(&preferences_path());
    let environment = std::env::var("FORMA_LANG").ok();
    crate::i18n::set_language(
        override_language
            .or(environment.as_deref())
            .unwrap_or(&preferences.language),
    );
}

pub fn apply_theme(theme: &str) {
    adw::StyleManager::default().set_color_scheme(match theme {
        "light" => adw::ColorScheme::ForceLight,
        "system" => adw::ColorScheme::Default,
        _ => adw::ColorScheme::ForceDark,
    });
}

pub fn install(studio: &Ui, header: &gtk::HeaderBar) {
    apply_theme(&studio.session.preferences.borrow().theme);
    let menu = gio::Menu::new();
    for (title, name) in [
        ("Recent projects…", "recent"),
        ("Find in project…", "find"),
        ("Workflow outline…", "outline"),
        ("Check project…", "check"),
        ("Debug preview…", "debug"),
        ("Arrange graph", "arrange"),
        ("Fit graph", "fit"),
        ("Duplicate workflow", "duplicate-page"),
        ("Copy block or group", "copy-blocks"),
        ("Paste blocks", "paste-blocks"),
        ("Duplicate block", "duplicate"),
        ("Build environment…", "doctor"),
        ("Build log…", "build-log"),
        ("Settings…", "settings"),
        ("Keyboard shortcuts…", "shortcuts"),
        ("About Forma", "about"),
    ] {
        menu.append(Some(tr(title)), Some(&format!("win.{name}")));
    }
    let menu_button = gtk::MenuButton::builder()
        .icon_name("open-menu-symbolic")
        .menu_model(&menu)
        .build();
    menu_button.set_widget_name("studio-main-menu");
    menu_button.set_tooltip_text(Some(tr("Main menu")));
    header.pack_end(&menu_button);

    fn action(studio: &Ui, name: &str, accelerators: &[&str], callback: impl Fn(&Ui) + 'static) {
        let action = gio::SimpleAction::new(name, None);
        let weak = Rc::downgrade(studio);
        action.connect_activate(move |_, _| {
            if let Some(studio) = weak.upgrade() {
                callback(&studio);
            }
        });
        studio.w.add_action(&action);
        studio
            .app
            .set_accels_for_action(&format!("win.{name}"), accelerators);
    }
    action(studio, "new", &["<Primary>n"], |s| {
        s.create();
    });
    action(studio, "open", &["<Primary>o"], |s| s.file(false));
    action(studio, "save", &["<Primary>s"], |s| {
        let path = s.path.borrow().clone();
        if let Some(path) = path {
            s.write(path);
        } else {
            s.file(true);
        }
    });
    action(studio, "save-as", &["<Primary><Shift>s"], |s| s.file(true));
    action(studio, "undo", &["<Primary>z"], |s| s.history(false));
    action(studio, "redo", &["<Primary><Shift>z", "<Primary>y"], |s| {
        s.history(true)
    });
    action(studio, "duplicate", &["<Primary>d"], |s| {
        s.duplicate_block()
    });
    action(studio, "preview", &["F5"], |s| s.preview_checked());
    action(studio, "debug", &["F8"], |s| s.debug_checked());
    action(studio, "check", &["F4"], |s| s.validate_project());
    action(studio, "find", &["<Primary>f"], |s| s.find_blocks());
    action(studio, "outline", &[], |s| s.outline());
    action(studio, "arrange", &["<Primary><Shift>a"], |s| {
        s.arrange_graph()
    });
    action(studio, "fit", &["<Primary>0"], |s| s.fit_graph());
    action(studio, "duplicate-page", &[], |s| s.duplicate_page());
    action(studio, "copy-blocks", &[], |s| s.copy_blocks(false));
    action(studio, "paste-blocks", &[], |s| s.paste_blocks());
    action(studio, "build", &["F6"], |s| s.output(1));
    action(studio, "run", &["F7"], |s| s.run_checked());
    action(studio, "export", &["<Primary><Shift>e"], |s| s.output(0));
    action(studio, "help", &["F1"], |s| s.help());
    action(studio, "recent", &[], |s| s.recent_projects());
    action(studio, "doctor", &[], |s| s.environment_dialog());
    action(studio, "build-log", &[], |s| s.build_log());
    action(studio, "settings", &[], |s| s.settings_dialog());
    action(studio, "shortcuts", &[], |s| {
        text_window(
            s,
            tr("Keyboard shortcuts"),
            tr(
                "Ctrl+N  New project\nCtrl+O  Open project\nCtrl+S  Save\nCtrl+Shift+S  Save as\nCtrl+Z  Undo\nCtrl+Shift+Z  Redo\nCtrl+D  Duplicate selected block\nCtrl+C / Ctrl+X / Ctrl+V  Copy / cut / paste block or group (canvas focus)\nCtrl+F  Find in project\nCtrl+Shift+A  Arrange graph\nCtrl+0  Fit graph\nF4  Check project\nF8  Debug preview with signal log\nDelete  Delete selected block (canvas focus)\nEscape  Cancel connection\nF5  Preview\nF6  Build\nF7  Build and run\nCtrl+Shift+E  Export source\nF1  Help",
            ),
        );
    });
    action(studio, "about", &[], |s| {
        let dialog = gtk::AboutDialog::builder()
            .transient_for(&s.w)
            .modal(true)
            .program_name("Forma")
            .version(env!("CARGO_PKG_VERSION"))
            .comments(tr(
                "Build and test useful Linux tools with connected blocks.",
            ))
            .copyright("© 2026 Forma contributors")
            .license_type(gtk::License::MitX11)
            .logo_icon_name("io.forma.Studio")
            .build();
        dialog.present();
    });

    studio.canvas.set_focusable(true);
    let keys = gtk::EventControllerKey::new();
    let weak = Rc::downgrade(studio);
    keys.connect_key_pressed(move |_, key, _, modifiers| {
        let Some(studio) = weak.upgrade() else {
            return glib::Propagation::Proceed;
        };
        if modifiers.contains(gtk::gdk::ModifierType::CONTROL_MASK) {
            match key {
                gtk::gdk::Key::c | gtk::gdk::Key::C => studio.copy_blocks(false),
                gtk::gdk::Key::x | gtk::gdk::Key::X => studio.copy_blocks(true),
                gtk::gdk::Key::v | gtk::gdk::Key::V => studio.paste_blocks(),
                _ => return glib::Propagation::Proceed,
            }
            return glib::Propagation::Stop;
        }
        if key == gtk::gdk::Key::Delete {
            let selected = studio.sel.get();
            if let Some(index) = selected {
                let page = studio.page.get();
                studio.edit(|p| {
                    p.remove_node(page, index);
                });
                studio.select(None);
            }
            glib::Propagation::Stop
        } else if key == gtk::gdk::Key::Escape {
            studio.port.set(None);
            studio.canvas.queue_draw();
            glib::Propagation::Stop
        } else {
            glib::Propagation::Proceed
        }
    });
    studio.canvas.add_controller(keys);

    if std::env::var_os("FORMA_TEST").is_none() {
        let weak = Rc::downgrade(studio);
        glib::timeout_add_local(Duration::from_secs(10), move || {
            let Some(studio) = weak.upgrade() else {
                return glib::ControlFlow::Break;
            };
            studio.autosave();
            glib::ControlFlow::Continue
        });
    }
}

pub fn startup(studio: &Ui, initial_file: Option<PathBuf>) {
    startup_with_onboarding(studio, initial_file, false);
}

pub fn startup_with_onboarding(studio: &Ui, initial_file: Option<PathBuf>, tour: bool) {
    if let Some(error) = &studio.session.recovery_error {
        studio.msg(&format!("{}: {error}", tr("Recovery could not be saved")));
    }
    if let Some(path) = initial_file {
        match project_store::read_project(&path) {
            Ok(project) => studio.reset(project, Some(path)),
            Err(error) => {
                let window = text_window(studio, tr("Could not open project"), &error);
                let weak = Rc::downgrade(studio);
                window.connect_close_request(move |_| {
                    if let Some(studio) = weak.upgrade() {
                        crate::onboarding::offer(&studio, tour);
                    }
                    glib::Propagation::Proceed
                });
                return;
            }
        }
    } else if (std::env::var_os("FORMA_TEST").is_none() || tour) && studio.offer_recovery(tour) {
        return;
    }
    crate::onboarding::offer(studio, tour);
}

fn text_window(studio: &Studio, title: &str, text: &str) -> gtk::Window {
    let window = gtk::Window::builder()
        .transient_for(&studio.w)
        .title(title)
        .default_width(700)
        .default_height(440)
        .build();
    let content = Panel::new(Vertical, 12);
    padded(&content, 18);
    let view = gtk::TextView::new();
    view.set_editable(false);
    view.set_monospace(true);
    view.set_wrap_mode(gtk::WrapMode::WordChar);
    view.buffer().set_text(text);
    let scroll = gtk::ScrolledWindow::new();
    scroll.set_vexpand(true);
    scroll.set_child(Some(&view));
    content.append(&scroll);
    let copy = gtk::Button::with_label(tr("Copy to clipboard"));
    let buffer = view.buffer();
    copy.connect_clicked(move |button| {
        button
            .clipboard()
            .set_text(&buffer.text(&buffer.start_iter(), &buffer.end_iter(), true));
    });
    content.append(&copy);
    window.set_child(Some(&content));
    window.present();
    window
}

impl Studio {
    pub fn save_preferences(&self) {
        if let Err(error) = project_store::write_preferences(
            &preferences_path(),
            &self.session.preferences.borrow(),
        ) {
            self.msg(&error);
        }
    }

    pub fn after_reset(&self) {
        self.session.trusted_code.set(false);
        self.session.last_recovery.replace(None);
        let _ = project_store::remove_recovery(&self.session.recovery_path);
        if let Some(path) = self.path.borrow().as_ref() {
            self.session.preferences.borrow_mut().remember(path);
            self.save_preferences();
        }
    }

    pub fn save_to(&self, path: PathBuf) -> Result<(), String> {
        let project = self.p.borrow().clone();
        project_store::save_project(&project, &path, true)?;
        self.path.replace(Some(path.clone()));
        self.saved.replace(Some(project));
        self.session.preferences.borrow_mut().remember(&path);
        self.save_preferences();
        self.session.last_recovery.replace(None);
        let _ = project_store::remove_recovery(&self.session.recovery_path);
        self.update();
        self.msg(&crate::i18n::format(
            "Сохранено • {}",
            &[&path.display().to_string()],
        ));
        Ok(())
    }

    pub fn autosave(&self) {
        if self.session.lease.is_none() {
            return;
        }
        let project = self.p.borrow();
        if self.saved.borrow().as_ref() == Some(&*project) {
            let _ = project_store::remove_recovery(&self.session.recovery_path);
            self.session.last_recovery.replace(None);
            return;
        }
        if self.session.last_recovery.borrow().as_ref() == Some(&*project) {
            return;
        }
        match project_store::write_recovery(
            &self.session.recovery_path,
            &project,
            self.path.borrow().as_deref(),
        ) {
            Ok(()) => {
                self.session.last_recovery.replace(Some(project.clone()));
            }
            Err(error) => self.msg(&format!("{}: {error}", tr("Recovery could not be saved"))),
        }
    }

    pub fn choose_file(self: &Ui, save: bool, continuation: Option<Rc<dyn Fn()>>) {
        let dialog = gtk::FileChooserNative::new(
            Some(tr(if save {
                "Сохранить проект"
            } else {
                "Открыть проект"
            })),
            Some(&self.w),
            if save {
                gtk::FileChooserAction::Save
            } else {
                gtk::FileChooserAction::Open
            },
            Some(tr(if save {
                "Сохранить"
            } else {
                "Открыть"
            })),
            Some(tr("Отмена")),
        );
        let filter = gtk::FileFilter::new();
        filter.set_name(Some(tr("Forma projects (*.json)")));
        filter.add_pattern("*.json");
        dialog.add_filter(&filter);
        if let Some(directory) = self
            .session
            .preferences
            .borrow()
            .last_directory
            .as_ref()
            .filter(|p| p.is_dir())
        {
            let _ = dialog.set_current_folder(Some(&gio::File::for_path(directory)));
        }
        if save {
            let name = self
                .path
                .borrow()
                .as_ref()
                .and_then(|p| p.file_name())
                .map(|p| p.to_string_lossy().into_owned())
                .unwrap_or_else(|| "project.forma.json".into());
            dialog.set_current_name(&name);
        }
        let studio = self.clone();
        let hold = RefCell::new(Some(dialog.clone()));
        dialog.connect_response(move |dialog, response| {
            hold.take();
            if response != gtk::ResponseType::Accept {
                return;
            }
            let Some(mut path) = dialog.file().and_then(|file| file.path()) else {
                studio.msg(tr("Выберите локальный файл"));
                return;
            };
            if save {
                if path.extension().is_none() {
                    path.set_extension("forma.json");
                }
                match studio.save_to(path) {
                    Ok(()) => {
                        if let Some(callback) = &continuation {
                            callback();
                        }
                    }
                    Err(error) => {
                        text_window(&studio, tr("Could not save project"), &error);
                    }
                }
            } else {
                match project_store::read_project(&path) {
                    Err(error) => {
                        text_window(&studio, tr("Could not open project"), &error);
                    }
                    Ok(_) => studio.open_after_confirmation(path),
                }
            }
        });
        dialog.show();
    }

    pub fn confirm_changes(self: &Ui, continuation: impl Fn() + 'static) {
        if self.saved.borrow().as_ref() == Some(&*self.p.borrow()) {
            continuation();
            return;
        }
        let dialog = gtk::MessageDialog::builder()
            .transient_for(&self.w)
            .modal(true)
            .text(tr("Save changes before continuing?"))
            .secondary_text(tr(
                "You can save your project, discard these changes, or keep editing.",
            ))
            .build();
        dialog.add_button(tr("Отмена"), gtk::ResponseType::Cancel);
        dialog.add_button(tr("Discard changes"), gtk::ResponseType::Reject);
        dialog.add_button(tr("Сохранить"), gtk::ResponseType::Accept);
        dialog.set_default_response(gtk::ResponseType::Accept);
        let studio = self.clone();
        let callback: Rc<dyn Fn()> = Rc::new(continuation);
        dialog.connect_response(move |dialog, response| {
            dialog.close();
            if response == gtk::ResponseType::Reject {
                callback();
            } else if response == gtk::ResponseType::Accept {
                let path = studio.path.borrow().clone();
                if let Some(path) = path {
                    match studio.save_to(path) {
                        Ok(()) => callback(),
                        Err(error) => {
                            text_window(&studio, tr("Could not save project"), &error);
                        }
                    }
                } else {
                    studio.choose_file(true, Some(callback.clone()));
                }
            }
        });
        dialog.present();
    }

    fn offer_recovery(self: &Ui, tour: bool) -> bool {
        let mut candidates = fs::read_dir(recovery_directory())
            .into_iter()
            .flatten()
            .filter_map(Result::ok)
            .filter_map(|entry| {
                let path = entry.path();
                let name = path.file_name()?.to_str()?;
                if !name.starts_with("recovery-")
                    || !name.ends_with(".json")
                    || !entry.file_type().ok()?.is_file()
                {
                    return None;
                }
                let modified = entry.metadata().ok()?.modified().ok()?;
                Some((modified, path))
            })
            .take(1000)
            .collect::<Vec<_>>();
        candidates.sort_by_key(|(modified, _)| std::cmp::Reverse(*modified));
        // Decode one candidate at a time; a recovery can contain large images.
        let candidate = candidates.into_iter().find_map(|(_, path)| {
            let lease = claim_recovery(&path)?;
            let recovery = project_store::read_recovery(&path).ok().flatten()?;
            Some((path, recovery, lease))
        });
        let Some((path, recovery, lease)) = candidate else {
            return false;
        };
        let dialog = gtk::MessageDialog::builder()
            .transient_for(&self.w)
            .modal(true)
            .text(tr("Recover unsaved work?"))
            .secondary_text(&format!(
                "{}\n{}",
                recovery.project.name,
                tr("An earlier session ended before these changes were saved.")
            ))
            .build();
        dialog.set_widget_name("startup-recovery");
        dialog.add_button(tr("Later"), gtk::ResponseType::Cancel);
        dialog.add_button(tr("Discard recovery"), gtk::ResponseType::Reject);
        dialog.add_button(tr("Restore"), gtk::ResponseType::Accept);
        let studio = self.clone();
        dialog.connect_response(move |dialog, response| {
            dialog.close();
            let _held_lease = &lease;
            if response == gtk::ResponseType::Accept {
                let disk = recovery
                    .original_path
                    .as_ref()
                    .and_then(|p| project_store::read_project(p).ok());
                studio.reset(recovery.project.clone(), recovery.original_path.clone());
                studio.saved.replace(disk);
                studio.update();
                studio.autosave();
                if studio.saved.borrow().as_ref() == Some(&*studio.p.borrow())
                    || studio.session.recovery_path.is_file()
                {
                    let _ = project_store::remove_recovery(&path);
                    let _ = fs::remove_file(path.with_extension("lock"));
                }
                studio.msg(tr("Recovered changes. Save the project when ready."));
            } else if response == gtk::ResponseType::Reject {
                let _ = project_store::remove_recovery(&path);
                let _ = fs::remove_file(path.with_extension("lock"));
            }
            crate::onboarding::offer(&studio, tour);
        });
        dialog.present();
        true
    }

    pub fn duplicate_block(self: &Ui) {
        let Some(index) = self.sel.get() else {
            self.msg(tr("Select a block to duplicate."));
            return;
        };
        let page = self.page.get();
        if self.p.borrow().pages[page].nodes.len() >= 2000
            || self.p.borrow().object_count() >= 10_000
        {
            self.msg(tr("This graph has reached its block limit."));
            return;
        }
        let fragment = workflow::copy_selection(&self.p.borrow().pages[page], index);
        let mut staged = self.p.borrow().clone();
        let result = workflow::paste(&mut staged.pages[page], &fragment).and_then(|nodes| {
            let json = serde_json::to_string(&staged).map_err(|error| error.to_string())?;
            Project::parse(&json).map(|_| nodes)
        });
        match result {
            Ok(nodes) => {
                self.edit(|project| *project = staged);
                self.select(nodes.first().copied());
                self.msg(tr("Selection duplicated with its internal behavior."));
            }
            Err(error) => self.msg(&error),
        }
    }

    fn trust_code(self: &Ui, callback: impl Fn() + 'static) {
        if self.session.trusted_code.get()
            || !self
                .p
                .borrow()
                .pages
                .iter()
                .flat_map(|page| &page.nodes)
                .any(|node| matches!(node.kind, 10 | 11))
        {
            callback();
            return;
        }
        let dialog = gtk::MessageDialog::builder().transient_for(&self.w).modal(true)
            .text(tr("Run this project's code?"))
            .secondary_text(tr("Python and Rust blocks run with your account's permissions. Continue only if you trust this project. This choice lasts until you open another project.")).build();
        dialog.add_button(tr("Отмена"), gtk::ResponseType::Cancel);
        dialog.add_button(tr("Run code"), gtk::ResponseType::Accept);
        let studio = self.clone();
        dialog.connect_response(move |dialog, response| {
            dialog.close();
            if response == gtk::ResponseType::Accept {
                studio.session.trusted_code.set(true);
                callback();
            }
        });
        dialog.present();
    }
    pub fn preserve_data_identity(&self) {
        if self.path.borrow().is_none() && self.p.borrow().variables.iter().any(|v| v.persistent) {
            // Even an unedited starter project must retain the identity that
            // locates its preview records. Existing save/recovery UI handles it.
            self.saved.replace(None);
            self.update();
            self.autosave();
            self.msg(tr(
                "Save this project to keep access to its preview records after restarting Forma.",
            ));
        }
    }
    pub fn preview_checked(self: &Ui) {
        if !self.valid_snapshot() {
            return;
        }
        self.preserve_data_identity();
        let studio = self.clone();
        self.trust_code(move || {
            crate::runtime::preview(&studio.app, &studio.p.borrow(), false);
        });
    }
    pub fn debug_checked(self: &Ui) {
        if !self.valid_snapshot() {
            return;
        }
        self.preserve_data_identity();
        let studio = self.clone();
        self.trust_code(move || studio.debug_preview());
    }
    pub fn run_checked(self: &Ui) {
        let studio = self.clone();
        self.trust_code(move || studio.output(2));
    }

    pub fn open_after_confirmation(self: &Ui, path: PathBuf) {
        let studio = self.clone();
        self.confirm(move || {
            // Re-read after saving: the chosen path can be the current project.
            match project_store::read_project(&path) {
                Ok(project) => studio.reset(project, Some(path.clone())),
                Err(error) => {
                    text_window(&studio, tr("Could not open project"), &error);
                }
            }
        });
    }

    fn recent_projects(self: &Ui) {
        let window = gtk::Window::builder()
            .transient_for(&self.w)
            .title(tr("Recent projects"))
            .default_width(560)
            .default_height(300)
            .build();
        let content = Panel::new(Vertical, 8);
        padded(&content, 18);
        let files = self.session.preferences.borrow().recent_files.clone();
        if files.is_empty() {
            content.append(&label(
                tr("Saved and opened projects appear here."),
                "dim-label",
            ));
        }
        for path in files {
            let button = gtk::Button::new();
            let caption = label(&path.display().to_string(), "");
            caption.set_ellipsize(gtk::pango::EllipsizeMode::Middle);
            button.set_child(Some(&caption));
            button.set_tooltip_text(Some(&path.display().to_string()));
            let studio = self.clone();
            let weak = window.downgrade();
            button.connect_clicked(move |_| match project_store::read_project(&path) {
                Ok(_) => {
                    if let Some(window) = weak.upgrade() {
                        window.close();
                    }
                    studio.open_after_confirmation(path.clone());
                }
                Err(error) => {
                    text_window(&studio, tr("Could not open project"), &error);
                }
            });
            content.append(&button);
        }
        let scroll = gtk::ScrolledWindow::new();
        scroll.set_child(Some(&content));
        window.set_child(Some(&scroll));
        window.present();
    }

    pub(crate) fn settings_dialog(self: &Ui) {
        let window = gtk::Window::builder()
            .transient_for(&self.w)
            .title(tr("Settings"))
            .default_width(420)
            .build();
        window.set_widget_name("forma-settings");
        let content = Panel::new(Vertical, 12);
        padded(&content, 24);
        content.append(&label(tr("Interface language"), "heading"));
        let languages = gtk::DropDown::from_strings(&["English", "Русский"]);
        languages.set_selected(u32::from(
            self.session.preferences.borrow().language == "ru",
        ));
        content.append(&languages);
        let note = label(
            tr(
                "Language changes apply after restarting Forma. Project text keeps its original language.",
            ),
            "dim-label",
        );
        note.set_wrap(true);
        content.append(&note);
        content.append(&label(tr("Appearance"), "heading"));
        let themes = gtk::DropDown::from_strings(&[tr("Dark"), tr("Light"), tr("System")]);
        themes.set_selected(match self.session.preferences.borrow().theme.as_str() {
            "light" => 1,
            "system" => 2,
            _ => 0,
        });
        content.append(&themes);
        let studio = self.clone();
        languages.connect_selected_notify(move |list| {
            {
                let mut preferences = studio.session.preferences.borrow_mut();
                preferences.language = if list.selected() == 1 { "ru" } else { "en" }.into();
                preferences.onboarding_language_chosen = true;
            }
            studio.save_preferences();
        });
        let studio = self.clone();
        themes.connect_selected_notify(move |list| {
            let theme = ["dark", "light", "system"][list.selected().min(2) as usize];
            studio.session.preferences.borrow_mut().theme = theme.into();
            apply_theme(theme);
            studio.save_preferences();
        });
        content.append(&gtk::Separator::new(gtk::Orientation::Horizontal));
        content.append(&label(tr("Guided tour"), "heading"));
        let tour_note = label(
            tr(
                "Explore the workspace again. The automatic welcome appears only on the first launch.",
            ),
            "dim-label",
        );
        tour_note.set_wrap(true);
        content.append(&tour_note);
        let tour = gtk::Button::with_label(tr("Start tour"));
        tour.set_widget_name("settings-start-tour");
        let weak_studio = Rc::downgrade(self);
        let weak_window = window.downgrade();
        tour.connect_clicked(move |_| {
            if let Some(window) = weak_window.upgrade() {
                window.close();
            }
            if let Some(studio) = weak_studio.upgrade() {
                crate::onboarding::start(&studio);
            }
        });
        content.append(&tour);
        let close = gtk::Button::with_label(tr("Done"));
        let weak = window.downgrade();
        close.connect_clicked(move |_| {
            if let Some(window) = weak.upgrade() {
                window.close();
            }
        });
        content.append(&close);
        window.set_child(Some(&content));
        window.present();
    }

    fn environment_dialog(self: &Ui) {
        let window = text_window(
            self,
            tr("Build environment"),
            tr("Checking tools and libraries…"),
        );
        let view = window
            .child()
            .unwrap()
            .downcast::<Panel>()
            .unwrap()
            .first_child()
            .unwrap()
            .downcast::<gtk::ScrolledWindow>()
            .unwrap()
            .child()
            .unwrap()
            .downcast::<gtk::TextView>()
            .unwrap();
        let job = std::thread::spawn(crate::diagnostics::report);
        let mut job = Some(job);
        let weak = window.downgrade();
        glib::timeout_add_local(Duration::from_millis(100), move || {
            if weak.upgrade().is_none() {
                return glib::ControlFlow::Break;
            }
            if !job.as_ref().unwrap().is_finished() {
                return glib::ControlFlow::Continue;
            }
            let report = job
                .take()
                .unwrap()
                .join()
                .unwrap_or_else(|_| "Environment check could not complete.".into());
            view.buffer().set_text(&report);
            glib::ControlFlow::Break
        });
    }

    fn build_log(&self) {
        let Some(directory) = self.session.last_export.borrow().clone() else {
            self.msg(tr("Build a project first to create a log."));
            return;
        };
        let path = directory.join("build.log");
        use std::io::{Read, Seek, SeekFrom};
        let result = (|| -> std::io::Result<String> {
            let mut file = fs::File::open(&path)?;
            let length = file.metadata()?.len();
            if length > 128 * 1024 {
                file.seek(SeekFrom::End(-128 * 1024))?;
            }
            let mut bytes = Vec::new();
            file.take(128 * 1024).read_to_end(&mut bytes)?;
            Ok(format!(
                "{}\n\n{}",
                path.display(),
                String::from_utf8_lossy(&bytes)
            ))
        })();
        text_window(
            self,
            tr("Build log"),
            &result.unwrap_or_else(|error| format!("{}: {error}", path.display())),
        );
    }
}

// Called only by the isolated Wayland regression scenario (FORMA_TEST=1).
pub fn verify_release(studio: &Ui) {
    fn respond(title: &str, response: gtk::ResponseType) {
        let dialog = gtk::Window::list_toplevels()
            .into_iter()
            .filter_map(|widget| widget.downcast::<gtk::MessageDialog>().ok())
            .find(|dialog| dialog.is_visible() && dialog.text().as_deref() == Some(title))
            .unwrap_or_else(|| panic!("Expected dialog: {title}"));
        dialog.response(response);
    }
    let previous = studio.p.borrow().clone();
    let previous_path = studio.path.borrow().clone();
    let previous_saved = studio.saved.borrow().clone();
    let directory = std::env::temp_dir().join(format!(
        "forma-ui-{}-{}",
        std::process::id(),
        glib::real_time()
    ));
    fs::create_dir(&directory).unwrap();
    let path = directory.join("project with spaces.json");
    studio.reset(Project::new(1, true), None);
    studio.save_to(path.clone()).unwrap();
    studio.edit(|project| project.name = "Saved latest {} user text".into());
    studio.autosave();
    assert_eq!(
        project_store::read_recovery(&studio.session.recovery_path)
            .unwrap()
            .unwrap()
            .project,
        *studio.p.borrow()
    );

    // Reopening the current path after Save must show the newly saved data.
    studio.open_after_confirmation(path.clone());
    respond(
        tr("Save changes before continuing?"),
        gtk::ResponseType::Accept,
    );
    assert_eq!(studio.p.borrow().name, "Saved latest {} user text");
    assert_eq!(studio.saved.borrow().as_ref(), Some(&*studio.p.borrow()));
    assert!(directory.join("project with spaces.json.bak").is_file());

    studio.select(Some(0));
    let count = studio.p.borrow().pages[0].nodes.len();
    studio.w.lookup_action("duplicate").unwrap().activate(None);
    assert_eq!(studio.p.borrow().pages[0].nodes.len(), count + 1);
    studio.w.lookup_action("undo").unwrap().activate(None);
    assert_eq!(studio.p.borrow().pages[0].nodes.len(), count);

    studio.edit(|project| project.name = "Unsaved cancellation".into());
    let called = Rc::new(Cell::new(false));
    let observed = called.clone();
    studio.confirm(move || observed.set(true));
    respond(
        tr("Save changes before continuing?"),
        gtk::ResponseType::Cancel,
    );
    assert!(!called.get());
    assert_ne!(studio.saved.borrow().as_ref(), Some(&*studio.p.borrow()));

    // A live session's filesystem lock must exclude its recovery snapshot.
    let recover_path = recovery_directory().join("recovery-test-snapshot.json");
    let mut recover_project = Project::new(1, true);
    recover_project.name = "Recovered work".into();
    let lease = claim_recovery(&recover_path).unwrap();
    project_store::write_recovery(&recover_path, &recover_project, Some(&path)).unwrap();
    studio.offer_recovery(false);
    assert!(
        !gtk::Window::list_toplevels()
            .into_iter()
            .filter_map(|w| w.downcast::<gtk::MessageDialog>().ok())
            .any(|dialog| dialog.is_visible()
                && dialog.text().as_deref() == Some(tr("Recover unsaved work?")))
    );
    drop(lease);
    studio.offer_recovery(false);
    respond(tr("Recover unsaved work?"), gtk::ResponseType::Accept);
    assert_eq!(*studio.p.borrow(), recover_project);
    assert_ne!(studio.saved.borrow().as_ref(), Some(&*studio.p.borrow()));
    assert!(!recover_path.exists());
    assert!(studio.session.recovery_path.exists());
    studio.save_to(path.clone()).unwrap();
    assert!(!studio.session.recovery_path.exists());

    let mut project = Project::new(1, false);
    project.pages = vec![crate::model::Page::template_in(5, &project.language)];
    studio.reset(project, None);
    let runs = Rc::new(Cell::new(0));
    let count = runs.clone();
    studio.trust_code(move || count.set(count.get() + 1));
    respond(tr("Run this project's code?"), gtk::ResponseType::Cancel);
    assert_eq!(runs.get(), 0);
    assert!(!studio.session.trusted_code.get());
    let count = runs.clone();
    studio.trust_code(move || count.set(count.get() + 1));
    respond(tr("Run this project's code?"), gtk::ResponseType::Accept);
    assert_eq!(runs.get(), 1);
    assert!(studio.session.trusted_code.get());

    studio.settings_dialog();
    let settings = gtk::Window::list_toplevels()
        .into_iter()
        .filter_map(|widget| widget.downcast::<gtk::Window>().ok())
        .find(|window| window.title().as_deref() == Some(tr("Settings")))
        .unwrap();
    let dropdowns = crate::descendants(settings.upcast_ref())
        .into_iter()
        .filter_map(|widget| widget.downcast::<gtk::DropDown>().ok())
        .collect::<Vec<_>>();
    let language = dropdowns
        .iter()
        .find(|list| list.model().unwrap().n_items() == 2)
        .unwrap();
    let original_language = studio.session.preferences.borrow().language.clone();
    language.set_selected(1);
    assert_eq!(
        project_store::read_preferences(&preferences_path()).language,
        "ru"
    );
    language.set_selected(u32::from(original_language == "ru"));
    let theme = dropdowns
        .iter()
        .find(|list| list.model().unwrap().n_items() == 3)
        .unwrap();
    theme.set_selected(1);
    assert_eq!(
        project_store::read_preferences(&preferences_path()).theme,
        "light"
    );
    theme.set_selected(0);
    settings.close();

    startup(studio, Some(path.clone()));
    assert_eq!(*studio.p.borrow(), recover_project);
    assert!(!studio.session.trusted_code.get());
    studio.reset(previous, previous_path);
    studio.saved.replace(previous_saved);
    studio.update();
    fs::remove_dir_all(directory).unwrap();
    println!("RELEASE WORKFLOW OK");
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn recovery_lease_excludes_other_sessions_until_released() {
        let directory = std::env::temp_dir().join(format!(
            "forma-lock-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&directory).unwrap();
        let path = directory.join("recovery.json");
        let first = claim_recovery(&path).unwrap();
        assert!(claim_recovery(&path).is_none());
        drop(first);
        let next = claim_recovery(&path).unwrap();
        drop(next);
        fs::remove_dir_all(directory).unwrap();
    }
}
