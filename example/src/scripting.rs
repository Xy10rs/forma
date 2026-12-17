use crate::{i18n, jobs};
use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::atomic::{AtomicU64, Ordering},
    time::Duration,
};
static NEXT_JOB: AtomicU64 = AtomicU64::new(0);
const MAX_OUTPUT: u64 = 1024 * 1024;
struct JobDirectory(PathBuf);
impl Drop for JobDirectory {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn capture(
    command: &mut Command,
    directory: &Path,
    input: &str,
    timeout: u64,
) -> Result<String, String> {
    fs::write(directory.join("input"), input).map_err(|e| e.to_string())?;
    let output_path = directory.join("output");
    let error_path = directory.join("error");
    command.stdin(Stdio::from(
        fs::File::open(directory.join("input")).map_err(|e| e.to_string())?,
    ));
    let stdout = fs::File::create(&output_path).map_err(|e| e.to_string())?;
    let stderr = fs::File::create(&error_path).map_err(|e| e.to_string())?;
    let status = jobs::run(
        command,
        stdout,
        stderr,
        Duration::from_secs(timeout),
        MAX_OUTPUT,
    )
    .map_err(|error| match error {
        jobs::Error::Spawn(error) => {
            i18n::format("Не удалось запустить программу • {}", &[&error.to_string()])
        }
        jobs::Error::TimedOut => i18n::tr("Превышено время выполнения кода").into(),
        jobs::Error::OutputLimit => i18n::tr("Вывод кода превысил 1 МБ").into(),
        jobs::Error::Io(error) => {
            i18n::format("Could not capture code output • {}", &[&error.to_string()])
        }
    })?;
    use std::io::Read;
    let read = |path: &Path| -> Result<String, String> {
        let mut data = Vec::new();
        fs::File::open(path)
            .and_then(|file| file.take(MAX_OUTPUT).read_to_end(&mut data))
            .map_err(|e| i18n::format("Could not read code output • {}", &[&e.to_string()]))?;
        Ok(String::from_utf8_lossy(&data).into_owned())
    };
    if !status.success() {
        return Err(i18n::format(
            "Код завершился с ошибкой {}\n{}",
            &[&status.to_string(), &read(&error_path)?],
        ));
    }
    Ok(read(&output_path)?.trim_end_matches(['\r', '\n']).into())
}
pub fn execute(kind: usize, source: &str, input: &str) -> Result<String, String> {
    let number = NEXT_JOB.fetch_add(1, Ordering::Relaxed);
    let path = std::env::temp_dir().join(format!(
        "forma-code-{}-{}-{number}",
        std::process::id(),
        gtk::glib::real_time()
    ));
    use std::os::unix::fs::DirBuilderExt;
    fs::DirBuilder::new()
        .mode(0o700)
        .create(&path)
        .map_err(|e| e.to_string())?;
    let directory = JobDirectory(path);
    let path = &directory.0;
    if kind == 10 {
        fs::write(path.join("script.py"), source).map_err(|e| e.to_string())?;
        capture(
            Command::new("python3").arg(path.join("script.py")),
            path,
            input,
            10,
        )
    } else {
        fs::write(path.join("main.rs"), source).map_err(|e| e.to_string())?;
        capture(
            crate::toolchain::command("rustc")?
                .args(["--edition=2024"])
                .arg(path.join("main.rs"))
                .arg("-o")
                .arg(path.join("script")),
            path,
            "",
            30,
        )?;
        capture(&mut Command::new(path.join("script")), path, input, 10)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn languages_and_errors() {
        assert_eq!(
            execute(10, crate::model::PYTHON_CODE, "Привет").unwrap(),
            "ПРИВЕТ"
        );
        assert_eq!(
            execute(11, crate::model::RUST_CODE, "Привет").unwrap(),
            "ПРИВЕТ"
        );
        assert!(
            execute(10, "raise ValueError('Ошибка')", "")
                .unwrap_err()
                .contains("Ошибка")
        );
        assert!(execute(11, "invalid rust", "").is_err());
    }

    #[test]
    fn fast_oversized_python_output_is_rejected_in_either_language() {
        let error = execute(
            10,
            "import sys\nsys.stdout.write('x' * (1024 * 1024 + 1))",
            "",
        )
        .unwrap_err();
        let key = "Вывод кода превысил 1 МБ";
        assert!(
            [i18n::in_language("en", key), i18n::in_language("ru", key)].contains(&error.as_str())
        );
    }
}
