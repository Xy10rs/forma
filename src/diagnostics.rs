//! Read-only build-environment checks; commands have deadlines and bounded logs.
use std::{
    env, fs,
    io::Read,
    os::unix::fs::{DirBuilderExt, OpenOptionsExt},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::atomic::{AtomicU64, Ordering},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

const PROBE_TIMEOUT: Duration = Duration::from_secs(3);
const MAX_LOG: u64 = 64 * 1024;
static NEXT: AtomicU64 = AtomicU64::new(0);

struct Probe {
    name: &'static str,
    required: bool,
    result: Result<String, String>,
}

struct ProbeLog(PathBuf);
impl Drop for ProbeLog {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn run(command: &mut Command, timeout: Duration) -> Result<String, String> {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let directory = env::temp_dir().join(format!(
        "forma-check-{}-{stamp}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    fs::DirBuilder::new()
        .mode(0o700)
        .create(&directory)
        .map_err(|e| format!("Cannot create diagnostic directory: {e}"))?;
    let log = ProbeLog(directory);
    let output_path = log.0.join("output");
    let file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&output_path)
        .map_err(|e| format!("Cannot create diagnostic log: {e}"))?;
    command
        .stdin(Stdio::null())
        .env("LC_ALL", "C")
        .env("RUSTUP_AUTO_INSTALL", "0");
    let status = crate::jobs::run(
        command,
        file.try_clone().map_err(|e| e.to_string())?,
        file,
        timeout,
        MAX_LOG,
    )
    .map_err(|e| e.to_string())?;
    let mut bytes = Vec::new();
    fs::File::open(&output_path)
        .map_err(|e| e.to_string())?
        .take(MAX_LOG)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    let output: String = String::from_utf8_lossy(&bytes)
        .trim()
        .chars()
        .take(900)
        .collect();
    if status.success() {
        Ok(output)
    } else {
        Err(format!("{status}: {output}"))
    }
}

fn probe(name: &'static str, tool: &str, args: &[&str], required: bool) -> Probe {
    let result = crate::toolchain::command(tool).and_then(|mut command| {
        let executable = command.get_program().to_string_lossy().into_owned();
        command.args(args);
        run(&mut command, PROBE_TIMEOUT).map(|text| {
            let version = text.lines().next().unwrap_or("available");
            format!("{version}\n    {executable}")
        })
    });
    Probe {
        name,
        required,
        result,
    }
}

fn collect(include_python: bool) -> Vec<Probe> {
    let mut probes = vec![
        probe("Cargo", "cargo", &["--version"], true),
        probe("Rust compiler", "rustc", &["--version"], true),
        probe("C compiler / linker (cc)", "cc", &["--version"], true),
        probe("pkg-config", "pkg-config", &["--version"], true),
        probe(
            "GTK4 (at least 4.6)",
            "pkg-config",
            &["--modversion", "gtk4 >= 4.6"],
            true,
        ),
        probe(
            "Libadwaita",
            "pkg-config",
            &["--modversion", "libadwaita-1 >= 1.0"],
            true,
        ),
        probe(
            "Development libraries",
            "pkg-config",
            &["--libs", "--cflags", "gtk4", "libadwaita-1"],
            true,
        ),
    ];
    if let Some(probe) = probes.last_mut() {
        if probe.result.is_ok() {
            probe.result = Ok("GTK4 and Libadwaita headers and link flags are available".into());
        }
    }
    if include_python {
        probes.push(probe(
            "Python 3 (optional, for Python blocks)",
            "python3",
            &["--version"],
            false,
        ));
    }
    probes
}

fn os_name() -> String {
    let release = fs::read_to_string("/etc/os-release").unwrap_or_default();
    release
        .lines()
        .find_map(|line| line.strip_prefix("PRETTY_NAME="))
        .map(|name| name.trim_matches('"').to_owned())
        .unwrap_or_else(|| "Linux".into())
}

pub fn environment() -> String {
    let context = env::var("FORMA_LAUNCH_CONTEXT").unwrap_or_default();
    let container = [
        "CONTAINER_ID",
        "CONTAINER_NAME",
        "container",
        "DISTROBOX_ENTER_PATH",
    ]
    .iter()
    .filter_map(|key| env::var(key).ok())
    .collect::<Vec<_>>()
    .join(" ");
    if context == "vso" || container.to_lowercase().contains("vso") {
        format!("VSO native subsystem ({})", os_name())
    } else if !container.is_empty()
        || Path::new("/run/.containerenv").exists()
        || Path::new("/.dockerenv").exists()
    {
        format!("Container ({})", os_name())
    } else {
        format!("Host ({})", os_name())
    }
}

fn advice() -> &'static str {
    "Keep Cargo, rustc, the C compiler/linker, pkg-config and GTK4/Libadwaita development files in the SAME environment.\n\
On Vanilla OS 3, use your existing VSO terminal (often apx-vso-native), or launch Forma with ./forma --vso. If cc works in that terminal but fails here, the environments may differ; launch Forma from that terminal or use --vso.\n\
On other distributions, install the missing development tools with that distribution's package manager.\n\
Run ./forma --doctor again after correcting the environment. Python 3 is needed only for Python blocks. See docs/INSTALL.md for setup details."
}

/// Complete human-readable diagnostics; this never installs packages.
pub fn report() -> String {
    let probes = collect(true);
    let mut text = format!(
        "Forma build diagnostics\nEnvironment: {}\n\n",
        environment()
    );
    for probe in &probes {
        let (state, detail) = match &probe.result {
            Ok(detail) => ("OK", detail),
            Err(detail) => (if probe.required { "FAIL" } else { "OPTIONAL" }, detail),
        };
        text.push_str(&format!("[{state}] {}: {detail}\n", probe.name));
    }
    text.push_str("\nRust tool lookup: PATH, CARGO_HOME/bin, HOME/.cargo/bin.\n");
    if probes.iter().any(|p| p.required && p.result.is_err()) {
        text.push_str("\nBuild setup needs attention.\n");
        text.push_str(advice());
    } else {
        text.push_str("\nRequired tools are available. Building also needs writable project storage and access to Cargo dependencies (network or cache).\n");
    }
    text
}

/// Fail before Cargo when the environment lacks a required build tool.
pub fn check_build() -> Result<(), String> {
    let failures: Vec<_> = collect(false)
        .into_iter()
        .filter_map(|probe| {
            probe
                .result
                .err()
                .map(|error| format!("{}: {error}", probe.name))
        })
        .collect();
    if failures.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "Build tools are incomplete in {}.\n\n{}\n\n{}",
            environment(),
            failures.join("\n\n"),
            advice()
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Instant;

    #[test]
    fn captures_failures_and_unicode_without_shell_interpolation() {
        let mut command = Command::new("/bin/sh");
        command.args(["-c", "printf '%s' 'compiler missing — test'; exit 7"]);
        let error = run(&mut command, Duration::from_secs(1)).unwrap_err();
        assert!(error.contains("compiler missing — test"));
        assert!(error.contains('7'));
    }

    #[test]
    fn a_slow_probe_has_a_deadline() {
        let started = Instant::now();
        let mut command = Command::new("/bin/sh");
        command.args(["-c", "exec sleep 5"]);
        assert!(
            run(&mut command, Duration::from_millis(80))
                .unwrap_err()
                .contains("timed out")
        );
        assert!(started.elapsed() < Duration::from_secs(2));
    }
}
