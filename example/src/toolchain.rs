use std::{env, ffi::OsString, fs, os::unix::fs::PermissionsExt, path::PathBuf, process::Command};

struct SearchPaths {
    path: Option<OsString>,
    cargo_home: Option<PathBuf>,
    home: Option<PathBuf>,
    working_dir: PathBuf,
}

/// Find Rust tools even when a desktop launcher has not loaded the shell's PATH.
/// Keep the existing PATH first and change only the child process environment.
pub fn command(tool: &str) -> Result<Command, String> {
    let paths = SearchPaths {
        path: env::var_os("PATH"),
        cargo_home: env::var_os("CARGO_HOME").map(PathBuf::from),
        home: env::var_os("HOME").map(PathBuf::from),
        working_dir: env::current_dir().map_err(|e| {
            crate::i18n::format(
                "Не удалось определить рабочий каталог Forma • {}",
                &[&e.to_string()],
            )
        })?,
    };
    command_with_paths(tool, &paths)
}

fn command_with_paths(tool: &str, paths: &SearchPaths) -> Result<Command, String> {
    let mut directories = Vec::new();
    let mut add = |directory: PathBuf| {
        let absolute = if directory.is_absolute() {
            directory
        } else {
            paths.working_dir.join(directory)
        };
        if !directories.contains(&absolute) {
            directories.push(absolute);
        }
    };
    let default_path = OsString::from("/usr/local/bin:/usr/bin:/bin");
    for directory in env::split_paths(paths.path.as_ref().unwrap_or(&default_path)) {
        add(directory);
    }
    if let Some(home) = &paths.cargo_home {
        if !home.as_os_str().is_empty() {
            add(home.join("bin"));
        }
    }
    if let Some(home) = &paths.home {
        if !home.as_os_str().is_empty() {
            add(home.join(".cargo/bin"));
        }
    }
    let executable = directories
        .iter()
        .map(|directory| directory.join(tool))
        .find(|path| {
            fs::metadata(path).is_ok_and(|metadata| {
                metadata.is_file() && metadata.permissions().mode() & 0o111 != 0
            })
        })
        .ok_or_else(|| {
            let label = match tool {
                "cargo" => "Cargo",
                "rustc" => "Компилятор Rust (rustc)",
                other => other,
            };
            crate::i18n::format(
                "{} не найден в окружении Forma. Проверены PATH, $CARGO_HOME/bin и $HOME/.cargo/bin. Если инструмент работает в терминале, запустите Forma из этого терминала или добавьте каталог инструмента в PATH.",
                &[crate::i18n::tr(label)]
            )
        })?;
    let child_path = env::join_paths(&directories).map_err(|e| {
        crate::i18n::format("Не удалось настроить PATH для Rust • {}", &[&e.to_string()])
    })?;
    // Do not canonicalize: cargo/rustc are often rustup proxies whose name matters.
    let mut command = Command::new(executable);
    command.env("PATH", child_path);
    if let Some(home) = &paths.cargo_home {
        if !home.as_os_str().is_empty() {
            let absolute = if home.is_absolute() {
                home.clone()
            } else {
                paths.working_dir.join(home)
            };
            command.env("CARGO_HOME", absolute);
        }
    }
    Ok(command)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        os::unix::fs::{DirBuilderExt, symlink},
        path::Path,
        sync::atomic::{AtomicU64, Ordering},
        time::{SystemTime, UNIX_EPOCH},
    };

    static NEXT: AtomicU64 = AtomicU64::new(0);

    struct TemporaryDirectory(PathBuf);
    impl TemporaryDirectory {
        fn new() -> Self {
            let path = env::temp_dir().join(format!(
                "forma toolchain {}-{}-{}",
                std::process::id(),
                SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .unwrap()
                    .as_nanos(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            fs::DirBuilder::new().mode(0o700).create(&path).unwrap();
            Self(path)
        }

        fn paths(&self) -> SearchPaths {
            SearchPaths {
                path: Some(self.0.join("desktop-bin").into_os_string()),
                cargo_home: None,
                home: Some(self.0.join("home with spaces")),
                working_dir: self.0.clone(),
            }
        }
    }
    impl Drop for TemporaryDirectory {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn script(directory: &Path, name: &str, source: &str) -> PathBuf {
        fs::create_dir_all(directory).unwrap();
        let path = directory.join(name);
        fs::write(&path, source).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
        path
    }

    fn output(mut command: Command) -> String {
        let result = command.output().unwrap();
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
        String::from_utf8(result.stdout).unwrap()
    }

    #[test]
    fn finds_default_installation_with_desktop_path_and_spaces() {
        let temporary = TemporaryDirectory::new();
        let paths = temporary.paths();
        let bin = paths.home.as_ref().unwrap().join(".cargo/bin");
        script(&bin, "cargo", "#!/bin/sh\nprintf '%s\\n' fallback-cargo\n");
        assert_eq!(
            output(command_with_paths("cargo", &paths).unwrap()),
            "fallback-cargo\n"
        );
    }

    #[test]
    fn custom_cargo_home_is_available_to_child_rustc() {
        let temporary = TemporaryDirectory::new();
        let mut paths = temporary.paths();
        paths.cargo_home = Some(temporary.0.join("custom cargo home"));
        let bin = paths.cargo_home.as_ref().unwrap().join("bin");
        script(&bin, "cargo", "#!/bin/sh\nexec rustc\n");
        script(&bin, "rustc", "#!/bin/sh\nprintf '%s\\n' child-rustc\n");
        assert_eq!(
            output(command_with_paths("cargo", &paths).unwrap()),
            "child-rustc\n"
        );
        assert_eq!(
            output(command_with_paths("rustc", &paths).unwrap()),
            "child-rustc\n"
        );
    }

    #[test]
    fn respects_path_priority_and_preserves_proxy_name() {
        let temporary = TemporaryDirectory::new();
        let mut paths = temporary.paths();
        let preferred = temporary.0.join("preferred tools");
        script(
            &preferred,
            "rustup",
            "#!/bin/sh\nprintf '%s\\n' \"${0##*/}\"\n",
        );
        symlink("rustup", preferred.join("cargo")).unwrap();
        script(
            &paths.home.as_ref().unwrap().join(".cargo/bin"),
            "cargo",
            "#!/bin/sh\nprintf '%s\\n' wrong-cargo\n",
        );
        paths.path = Some(preferred.clone().into_os_string());
        let command = command_with_paths("cargo", &paths).unwrap();
        assert_eq!(command.get_program(), preferred.join("cargo").as_os_str());
        assert_eq!(output(command), "cargo\n");
    }

    #[test]
    fn relative_path_survives_changing_child_directory() {
        let temporary = TemporaryDirectory::new();
        let mut paths = temporary.paths();
        paths.path = Some(OsString::from("tools"));
        script(
            &temporary.0.join("tools"),
            "cargo",
            "#!/bin/sh\nexec rustc\n",
        );
        script(
            &temporary.0.join("tools"),
            "rustc",
            "#!/bin/sh\nprintf '%s\\n' relative-tool\n",
        );
        let project = temporary.0.join("project");
        fs::create_dir(&project).unwrap();
        let mut command = command_with_paths("cargo", &paths).unwrap();
        command.current_dir(project);
        assert_eq!(output(command), "relative-tool\n");
    }

    #[test]
    fn relative_cargo_home_survives_changing_child_directory() {
        let temporary = TemporaryDirectory::new();
        let mut paths = temporary.paths();
        paths.cargo_home = Some(PathBuf::from("relative cargo home"));
        let absolute_home = temporary.0.join("relative cargo home");
        script(
            &absolute_home.join("bin"),
            "cargo",
            "#!/bin/sh\nprintf '%s\\n' \"$CARGO_HOME\"\nexec rustc\n",
        );
        script(
            &absolute_home.join("bin"),
            "rustc",
            "#!/bin/sh\nprintf '%s\\n' relative-home-rustc\n",
        );
        let project = temporary.0.join("project");
        fs::create_dir(&project).unwrap();
        let mut command = command_with_paths("cargo", &paths).unwrap();
        command.current_dir(project);
        assert_eq!(
            output(command),
            format!("{}\nrelative-home-rustc\n", absolute_home.display())
        );
    }

    #[test]
    fn missing_or_nonexecutable_tool_has_actionable_error() {
        let temporary = TemporaryDirectory::new();
        let paths = temporary.paths();
        let message = command_with_paths("cargo", &paths).unwrap_err();
        assert!(message.contains("Cargo"));
        assert!(message.contains("PATH"));
        assert!(message.contains("$CARGO_HOME/bin"));
        let path = script(
            &paths.home.as_ref().unwrap().join(".cargo/bin"),
            "rustc",
            "#!/bin/sh\nexit 0\n",
        );
        fs::set_permissions(path, fs::Permissions::from_mode(0o644)).unwrap();
        assert!(
            command_with_paths("rustc", &paths)
                .unwrap_err()
                .contains("rustc")
        );
    }
}
