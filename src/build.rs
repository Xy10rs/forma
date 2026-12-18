use crate::{i18n, jobs, model::Project};
use std::{
    fs,
    io::{Read, Seek, SeekFrom, Write},
    os::unix::fs::{DirBuilderExt, OpenOptionsExt},
    path::Path,
    process::{Command, Stdio},
    time::Duration,
};

const BUILD_TIMEOUT: Duration = Duration::from_secs(20 * 60);
const BUILD_LOG_LIMIT: u64 = 16 * 1024 * 1024;

pub fn save(p: &Project, path: &Path) -> Result<(), String> {
    crate::project_store::save_project(p, path, false)
}
fn package(dir: &Path) -> String {
    use std::hash::{DefaultHasher, Hash, Hasher};
    let mut h = DefaultHasher::new();
    dir.hash(&mut h);
    format!("forma_{:016x}", h.finish())
}
pub fn export(p: &Project, dir: &Path) -> Result<(), String> {
    let write = || -> std::io::Result<()> {
        fs::DirBuilder::new().mode(0o700).create(dir)?;
        fs::create_dir(dir.join("src"))?;
        fs::create_dir(dir.join("tests"))?;
        fs::write(
            dir.join("tests/image.png"),
            include_bytes!("../tests/image.png"),
        )?;
        fs::write(
            dir.join("Cargo.toml"),
            include_str!("../Cargo.toml")
                .replace("name=\"forma\"", &format!("name=\"{}\"", package(dir))),
        )?;
        fs::write(
            dir.join("Cargo.lock"),
            include_str!("../Cargo.lock")
                .replace("name = \"forma\"", &format!("name = \"{}\"", package(dir))),
        )?;
        fs::write(dir.join("src/appearance.rs"), include_str!("appearance.rs"))?;
        fs::write(dir.join("src/scripting.rs"), include_str!("scripting.rs"))?;
        fs::write(dir.join("src/toolchain.rs"), include_str!("toolchain.rs"))?;
        fs::write(dir.join("src/i18n.rs"), include_str!("i18n.rs"))?;
        fs::write(dir.join("src/jobs.rs"), include_str!("jobs.rs"))?;
        fs::write(
            dir.join("src/data_runtime_checks.rs"),
            include_str!("data_runtime_checks.rs"),
        )?;
        fs::write(
            dir.join("src/studio_runtime_checks.rs"),
            include_str!("studio_runtime_checks.rs"),
        )?;
        fs::write(dir.join("src/app_data.rs"), include_str!("app_data.rs"))?;
        fs::write(
            dir.join("src/record_list.rs"),
            include_str!("record_list.rs"),
        )?;
        fs::write(dir.join("src/model.rs"), include_str!("model.rs"))?;
        fs::write(dir.join("src/runtime.rs"), include_str!("runtime.rs"))?;
        fs::write(dir.join("LICENSE"), include_str!("../LICENSE"))?;
        fs::write(
            dir.join("README.md"),
            r#"# Exported Forma application

This directory contains a standalone Rust / GTK4 application and a snapshot of
your Forma project. The project is embedded into the binary at build time.

## Build and run

Install Rust with Cargo, a C compiler/linker, pkg-config, and the GTK4 (4.6 or
newer) and Libadwaita development packages in the same environment. The first
build needs access to Cargo dependencies, or an existing Cargo cache.

From this directory, run:

```sh
cargo run --locked
```

To build without opening the application, run `cargo build --locked`. A release
build is available with `cargo build --release --locked`. The package name in
Cargo.toml determines the binary name inside target/debug or target/release.
If Forma has already built this export, run `./forma_output` directly.

Build and run in the same environment as your Rust and GTK development tools.
Forma's build.log records build output.

## Project and custom code

project.json uses Forma project format v7 and preserves its signal language,
screen hierarchy, events, property bindings, and reusable component snapshots.
Open it in Forma to continue editing. Changes to project.json require a rebuild;
changes to the exported Rust source do not automatically update the editor.
User labels and source code are preserved exactly as authored.

Application variables marked persistent are stored separately from project.json
in the user data directory. Preview data uses a separate namespace. Keep the
project data identity stable when updating an application so it can find its
existing records. Never distribute another user's runtime data with your source.

Python blocks require python3 and any modules used by your code. Rust blocks
require rustc. Code runs with your user permissions. Each event has a 10-second
execution limit, Rust compilation has a 30-second limit, and combined stdout
and stderr are limited to 1 MiB. These limits are resource controls, not a
security sandbox. Only run code you intend to execute.

The generated runtime source is provided under the included MIT license.
Your own project content and custom code remain yours.
"#,
        )?;
        fs::write(
            dir.join("src/main.rs"),
            r#"mod data_runtime_checks;
mod studio_runtime_checks;
mod app_data;
mod record_list;
mod appearance;
mod scripting;
mod toolchain;
mod i18n;
mod jobs;
// The model is shared with the editor; this runtime uses only part of it.
#[allow(dead_code)]
mod model;
mod runtime;
use gtk::prelude::*;
fn main(){
let p=model::Project::parse(include_str!("../project.json")).expect("Invalid project");
i18n::set_language(&p.language);
let app=adw::Application::builder().application_id("io.forma.Output").flags(gtk::gio::ApplicationFlags::NON_UNIQUE).build();
app.connect_shutdown(|_|jobs::terminate_all());
app.connect_activate(move |a|{
adw::StyleManager::default().set_color_scheme(adw::ColorScheme::ForceDark);
let w=runtime::preview(a,&p,true);
if std::env::var_os("FORMA_TEST").is_some(){
    if std::env::var_os("FORMA_EXPECT_STUDIO").is_some() { studio_runtime_checks::run(a,true); }
    if let Ok(phase)=std::env::var("FORMA_EXPECT_PERSISTENCE") { data_runtime_checks::verify_export(&w,&p,&phase); }
    if std::env::var_os("FORMA_EXPECT_WORKFLOWS").is_some(){
        let mut pending=vec![w.clone().upcast::<gtk::Widget>()];
        let mut output=false;let mut progress=false;
        while let Some(widget)=pending.pop(){
            if let Some(label)=widget.downcast_ref::<gtk::Label>(){output|=label.text()=="Workflow: 42";}
            if let Some(bar)=widget.downcast_ref::<gtk::ProgressBar>(){progress|=(bar.fraction()-0.25).abs()<0.0001;}
            let mut child=widget.first_child();while let Some(next)=child{child=next.next_sibling();pending.push(next);}
        }
        assert!(output && progress,"Exported workflow startup did not produce expected math/progress results");
        println!("EXPORTED WORKFLOWS OK");
    }
    if let Ok(expected)=std::env::var("FORMA_EXPECT_TEXT"){
        let mut pending=vec![w.clone().upcast::<gtk::Widget>()];let mut labels=vec![];
        while let Some(widget)=pending.pop(){
            if let Some(entry)=widget.downcast_ref::<gtk::Entry>(){if widget.widget_name().starts_with("forma-node-"){entry.set_text("проверка");entry.emit_activate();}}
            if let Ok(label)=widget.clone().downcast::<gtk::Label>(){labels.push(label)}
            let mut child=widget.first_child();while let Some(next)=child{child=next.next_sibling();pending.push(next)}
        }
        let started=std::time::Instant::now();
        gtk::glib::timeout_add_local(std::time::Duration::from_millis(50),move||{
            if labels.iter().filter(|label|label.text()==expected).count()>=2{
                println!("EXPORTED PYTHON AND RUST OK");w.close();return gtk::glib::ControlFlow::Break
            }
            assert!(started.elapsed()<std::time::Duration::from_secs(10),"Exported code did not produce expected output");
            gtk::glib::ControlFlow::Continue
        });
    }else{gtk::glib::timeout_add_local_once(std::time::Duration::from_millis(650),move||w.close());}
}
});
app.run();}
"#,
        )?;
        Ok(())
    };
    write().map_err(|e| i18n::format("Ошибка экспорта • {}", &[&e.to_string()]))?;
    save(p, &dir.join("project.json"))
}

fn log_tail(path: &Path) -> String {
    let read = || -> std::io::Result<String> {
        let mut file = fs::File::open(path)?;
        let size = file.metadata()?.len();
        file.seek(SeekFrom::Start(size.saturating_sub(8192)))?;
        let mut data = Vec::new();
        file.take(8192).read_to_end(&mut data)?;
        let text = String::from_utf8_lossy(&data);
        let lines: Vec<_> = text
            .lines()
            .rev()
            .filter(|line| !line.trim().is_empty())
            .take(8)
            .collect();
        let tail = lines.into_iter().rev().collect::<Vec<_>>().join("\n");
        let characters: Vec<_> = tail
            .chars()
            .filter(|c| !c.is_control() || *c == '\n' || *c == '\t')
            .collect();
        Ok(characters[characters.len().saturating_sub(1600)..]
            .iter()
            .collect())
    };
    read().unwrap_or_default()
}

fn failure(reason: &str, log: &Path) -> String {
    i18n::format(
        "Build failed • {}\nLog: {}\n{}",
        &[reason, &log.display().to_string(), &log_tail(log)],
    )
}

fn append_log(file: &mut fs::File, text: &str) {
    if let Ok(metadata) = file.metadata() {
        let remaining = BUILD_LOG_LIMIT.saturating_sub(metadata.len()) as usize;
        let bytes = text.as_bytes();
        let _ = file.write_all(&bytes[..bytes.len().min(remaining)]);
    }
}

pub fn compile(dir: &Path, run: bool) -> Result<String, String> {
    // The package name must use the same path spelling as export().
    let package_name = package(dir);
    let project_dir = fs::canonicalize(dir).map_err(|e| {
        i18n::format(
            "Каталог проекта недоступен • {} • {}",
            &[&dir.display().to_string(), &e.to_string()],
        )
    })?;
    if !project_dir.is_dir() {
        return Err(i18n::format(
            "Путь проекта не является каталогом • {}",
            &[&project_dir.display().to_string()],
        ));
    }
    if !project_dir.join("Cargo.toml").is_file() {
        return Err(i18n::format(
            "В каталоге проекта нет Cargo.toml • {}",
            &[&project_dir.display().to_string()],
        ));
    }
    let target = project_dir.parent().unwrap_or(&project_dir).join("target");
    let log_path = project_dir.join("build.log");
    let mut log = fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(0o600)
        .open(&log_path)
        .map_err(|e| i18n::format("Could not create build log • {}", &[&e.to_string()]))?;
    append_log(
        &mut log,
        &format!("Forma build\nProject: {}\n\n", project_dir.display()),
    );
    if let Err(error) = crate::diagnostics::check_build() {
        append_log(&mut log, &error);
        return Err(failure(
            i18n::tr("Build environment check failed"),
            &log_path,
        ));
    }
    let mut cargo = crate::toolchain::command("cargo").map_err(|error| {
        append_log(&mut log, &error);
        failure(&error, &log_path)
    })?;
    let cargo_path = cargo.get_program().to_owned();
    cargo
        .current_dir(&project_dir)
        .args(["build", "--locked"])
        .arg("--target-dir")
        .arg(&target)
        .env("CARGO_TERM_COLOR", "never")
        .stdin(Stdio::null());
    append_log(
        &mut log,
        &format!("Cargo: {}\n\n", Path::new(&cargo_path).display()),
    );
    let budget = BUILD_LOG_LIMIT.saturating_sub(log.metadata().map_err(|e| e.to_string())?.len());
    let result = jobs::run(
        &mut cargo,
        log.try_clone().map_err(|e| e.to_string())?,
        log.try_clone().map_err(|e| e.to_string())?,
        BUILD_TIMEOUT,
        budget,
    );
    let status = result.map_err(|error| {
        let reason = match error {
            jobs::Error::Spawn(error) => i18n::format(
                "Не удалось запустить Cargo «{}» • {}",
                &[
                    &Path::new(&cargo_path).display().to_string(),
                    &error.to_string(),
                ],
            ),
            jobs::Error::TimedOut => i18n::tr("Build timed out after 20 minutes").into(),
            jobs::Error::OutputLimit => i18n::tr("Build output exceeded 16 MiB").into(),
            jobs::Error::Io(error) => {
                i18n::format("Could not capture build output • {}", &[&error.to_string()])
            }
        };
        append_log(&mut log, &format!("\n{reason}\n"));
        failure(&reason, &log_path)
    })?;
    if !status.success() {
        return Err(failure(&status.to_string(), &log_path));
    }
    let bin = project_dir.join("forma_output");
    fs::copy(target.join("debug").join(package_name), &bin).map_err(|e| {
        failure(
            &i18n::format(
                "Could not copy the built application • {}",
                &[&e.to_string()],
            ),
            &log_path,
        )
    })?;
    if run {
        let mut child = Command::new(&bin)
            .current_dir(&project_dir)
            .spawn()
            .map_err(|e| {
                i18n::format(
                    "Could not start the built application • {}",
                    &[&e.to_string()],
                )
            })?;
        std::thread::spawn(move || {
            let _ = child.wait();
        });
    }
    Ok(format!(
        "{} • {}",
        if run {
            i18n::tr("Запущено")
        } else {
            i18n::tr("Собрано")
        },
        bin.display()
    ))
}
