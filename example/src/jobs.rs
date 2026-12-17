//! Bounded process execution for Linux. Each job gets its own process group;
//! the group is terminated on every exit path, including successful completion.
use std::{
    fs::File,
    io::{self, Read, Write},
    os::{fd::AsRawFd, raw::c_int, unix::process::CommandExt},
    process::{Child, Command, ExitStatus, Stdio},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::{Duration, Instant},
};

unsafe extern "C" {
    fn kill(pid: c_int, signal: c_int) -> c_int;
    fn fcntl(fd: c_int, command: c_int, ...) -> c_int;
    fn waitid(kind: c_int, pid: u32, info: *mut WaitInfo, options: c_int) -> c_int;
}

// Linux ABI constants. Forma is distributed for Linux.
const SIGKILL: c_int = 9;
const F_GETFL: c_int = 3;
const F_SETFL: c_int = 4;
const O_NONBLOCK: c_int = 0x800;
const P_PID: c_int = 1;
const WNOHANG: c_int = 1;
const WEXITED: c_int = 4;
const WNOWAIT: c_int = 0x01000000;

// Linux siginfo_t is 128 bytes. Only its first field is needed here; the
// remaining architecture-specific union is opaque and suitably aligned.
#[repr(C, align(8))]
struct WaitInfo {
    signal: c_int,
    opaque: [u8; 124],
}

struct Registry {
    active: Vec<c_int>,
    shutting_down: bool,
}

static REGISTRY: Mutex<Registry> = Mutex::new(Registry {
    active: Vec::new(),
    shutting_down: false,
});

fn kill_group(group: c_int) {
    if group > 1 {
        unsafe { kill(-group, SIGKILL) };
    }
}

/// Stop active jobs during application shutdown and reject later submissions.
/// Registration, group cleanup and shutdown share a lock. A registered leader
/// is never reaped before its group is stopped, so its PID cannot be reused.
pub fn terminate_all() {
    let mut registry = REGISTRY.lock().unwrap_or_else(|e| e.into_inner());
    registry.shutting_down = true;
    for &group in &registry.active {
        kill_group(group);
    }
}

#[derive(Debug)]
pub enum Error {
    Spawn(io::Error),
    Io(io::Error),
    TimedOut,
    OutputLimit,
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Spawn(error) => write!(f, "Could not start process: {error}"),
            Self::Io(error) => write!(f, "Could not capture process output: {error}"),
            Self::TimedOut => f.write_str("Process timed out"),
            Self::OutputLimit => f.write_str("Process output exceeded its limit"),
        }
    }
}

struct ProcessGroup {
    child: Child,
    cleaned: bool,
}

impl ProcessGroup {
    fn spawn(command: &mut Command) -> io::Result<Self> {
        let mut registry = REGISTRY.lock().unwrap_or_else(|e| e.into_inner());
        if registry.shutting_down {
            return Err(io::Error::new(
                io::ErrorKind::Interrupted,
                "Application is shutting down",
            ));
        }
        // Holding the registry lock across spawn closes the window in which
        // shutdown could otherwise miss a newly created process group.
        let child = command.spawn()?;
        registry.active.push(child.id() as c_int);
        Ok(Self {
            child,
            cleaned: false,
        })
    }

    fn exited(&self) -> io::Result<bool> {
        let mut info = WaitInfo {
            signal: 0,
            opaque: [0; 124],
        };
        loop {
            let result = unsafe {
                waitid(
                    P_PID,
                    self.child.id(),
                    &mut info,
                    WEXITED | WNOHANG | WNOWAIT,
                )
            };
            if result == 0 {
                return Ok(info.signal != 0);
            }
            let error = io::Error::last_os_error();
            if error.kind() != io::ErrorKind::Interrupted {
                return Err(error);
            }
        }
    }

    fn stop(&mut self) -> io::Result<ExitStatus> {
        if self.cleaned {
            return self.child.wait();
        }
        let mut registry = REGISTRY.lock().unwrap_or_else(|e| e.into_inner());
        // A negative PID addresses exactly this job's process group. The group
        // was established by CommandExt before the child executable started.
        let group = self.child.id() as c_int;
        kill_group(group);
        let _ = self.child.kill();
        let status = self.child.wait();
        // The lock prevents terminate_all from observing the entry between
        // reaping the leader and removing it from the active registry.
        registry.active.retain(|&active| active != group);
        self.cleaned = true;
        status
    }
}

impl Drop for ProcessGroup {
    fn drop(&mut self) {
        let _ = self.stop();
    }
}

#[derive(Default)]
struct CaptureState {
    written: u64,
    exceeded: bool,
    error: Option<io::Error>,
}

fn nonblocking(pipe: &impl AsRawFd) -> io::Result<()> {
    let descriptor = pipe.as_raw_fd();
    let flags = unsafe { fcntl(descriptor, F_GETFL) };
    if flags < 0 || unsafe { fcntl(descriptor, F_SETFL, flags | O_NONBLOCK) } < 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

fn reader(
    mut pipe: impl Read + Send + 'static,
    mut destination: File,
    limit: u64,
    state: Arc<Mutex<CaptureState>>,
    stopped: Arc<AtomicBool>,
) -> thread::JoinHandle<()> {
    thread::spawn(move || {
        let mut buffer = [0u8; 8192];
        let mut drain_until = None;
        loop {
            if stopped.load(Ordering::Acquire) {
                let deadline =
                    drain_until.get_or_insert_with(|| Instant::now() + Duration::from_millis(100));
                if Instant::now() >= *deadline {
                    break;
                }
            }
            match pipe.read(&mut buffer) {
                Ok(0) => break,
                Ok(length) => {
                    let mut state = state.lock().unwrap_or_else(|e| e.into_inner());
                    if state.exceeded || state.error.is_some() {
                        break;
                    }
                    let accepted =
                        (limit.saturating_sub(state.written)).min(length as u64) as usize;
                    if let Err(error) = destination.write_all(&buffer[..accepted]) {
                        state.error = Some(error);
                        break;
                    }
                    state.written += accepted as u64;
                    if accepted < length {
                        state.exceeded = true;
                        break;
                    }
                }
                Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                    if stopped.load(Ordering::Acquire) {
                        break;
                    }
                    thread::sleep(Duration::from_millis(5));
                }
                Err(error) => {
                    state.lock().unwrap_or_else(|e| e.into_inner()).error = Some(error);
                    break;
                }
            }
        }
    })
}

/// Stream stdout and stderr to files, sharing one exact byte budget. To combine
/// both streams in one log, pass two clones of the same file. stdin is configured
/// by the caller. This controls ordinary descendants; it is not a code sandbox.
pub fn run(
    command: &mut Command,
    stdout: File,
    stderr: File,
    timeout: Duration,
    max_output: u64,
) -> Result<ExitStatus, Error> {
    command
        .process_group(0)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut group = ProcessGroup::spawn(command).map_err(Error::Spawn)?;
    let output = group.child.stdout.take().expect("stdout is piped");
    let errors = group.child.stderr.take().expect("stderr is piped");
    nonblocking(&output).map_err(Error::Io)?;
    nonblocking(&errors).map_err(Error::Io)?;
    let state = Arc::new(Mutex::new(CaptureState::default()));
    let stopped = Arc::new(AtomicBool::new(false));
    let readers = [
        reader(output, stdout, max_output, state.clone(), stopped.clone()),
        reader(errors, stderr, max_output, state.clone(), stopped.clone()),
    ];
    let started = Instant::now();
    let result = loop {
        {
            let mut state = state.lock().unwrap_or_else(|e| e.into_inner());
            if let Some(error) = state.error.take() {
                break Err(Error::Io(error));
            }
            if state.exceeded {
                break Err(Error::OutputLimit);
            }
        }
        match group.exited() {
            Ok(true) => break group.stop().map_err(Error::Io),
            Ok(false) => {}
            Err(error) => break Err(Error::Io(error)),
        }
        if started.elapsed() >= timeout {
            break Err(Error::TimedOut);
        }
        thread::sleep(Duration::from_millis(10));
    };
    let _ = group.stop();
    stopped.store(true, Ordering::Release);
    for reader in readers {
        if reader.join().is_err() {
            return Err(Error::Io(io::Error::other("Output reader failed")));
        }
    }
    // Readers drain buffered bytes after exit, so a fast successful process
    // cannot evade the limit by exiting before the monitoring loop observes it.
    let mut state = state.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(error) = state.error.take() {
        return Err(Error::Io(error));
    }
    if state.exceeded {
        return Err(Error::OutputLimit);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        fs,
        path::PathBuf,
        sync::atomic::AtomicU64,
        time::{SystemTime, UNIX_EPOCH},
    };
    static NEXT: AtomicU64 = AtomicU64::new(0);
    struct Directory(PathBuf);
    impl Directory {
        fn new() -> Self {
            let stamp = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos();
            let path = std::env::temp_dir().join(format!(
                "forma jobs {}-{stamp}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir(&path).unwrap();
            Self(path)
        }
        fn run(&self, script: &str, timeout: Duration, limit: u64) -> Result<ExitStatus, Error> {
            let mut command = Command::new("/bin/sh");
            command
                .args(["-c", script, "forma-test"])
                .arg(self.0.join("leaked"));
            command.stdin(Stdio::null());
            let log = File::create(self.0.join("output")).unwrap();
            run(&mut command, log.try_clone().unwrap(), log, timeout, limit)
        }
    }
    impl Drop for Directory {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn preserves_both_streams_and_nonzero_status() {
        let directory = Directory::new();
        let status = directory
            .run(
                "printf stdout; printf stderr >&2; exit 7",
                Duration::from_secs(1),
                1024,
            )
            .unwrap();
        assert_eq!(status.code(), Some(7));
        let log = fs::read_to_string(directory.0.join("output")).unwrap();
        assert!(log.contains("stdout"));
        assert!(log.contains("stderr"));
    }

    #[test]
    fn fast_output_and_combined_streams_obey_exact_limit() {
        let directory = Directory::new();
        let script = format!("printf '%s' '{}'; printf error >&2", "x".repeat(8192));
        assert!(matches!(
            directory.run(&script, Duration::from_secs(1), 1024),
            Err(Error::OutputLimit)
        ));
        assert_eq!(
            fs::metadata(directory.0.join("output")).unwrap().len(),
            1024
        );
        assert!(matches!(
            directory.run(
                "printf 123456; printf abcdef >&2",
                Duration::from_secs(1),
                10
            ),
            Err(Error::OutputLimit)
        ));
        assert_eq!(fs::metadata(directory.0.join("output")).unwrap().len(), 10);
    }

    #[test]
    fn descendants_are_stopped_after_success_and_timeout() {
        for timeout_case in [false, true] {
            let directory = Directory::new();
            let script = if timeout_case {
                "(sleep 0.3; printf leaked > \"$1\") & wait"
            } else {
                "(sleep 0.3; printf leaked > \"$1\") & printf done; exit 0"
            };
            let start = Instant::now();
            let result = directory.run(script, Duration::from_millis(60), 1024);
            if timeout_case {
                assert!(matches!(result, Err(Error::TimedOut)));
            } else {
                assert!(result.unwrap().success());
            }
            assert!(start.elapsed() < Duration::from_secs(2));
            thread::sleep(Duration::from_millis(350));
            assert!(!directory.0.join("leaked").exists());
        }
    }

    #[test]
    fn shutdown_stops_concurrent_jobs_and_rejects_later_spawns() {
        const CHILD_TEST: &str = "FORMA_TEST_JOBS_SHUTDOWN";
        if std::env::var_os(CHILD_TEST).is_some() {
            // Shutdown is terminal, so this branch runs in its own process and
            // cannot interfere with other tests running in parallel.
            struct Cleanup;
            impl Drop for Cleanup {
                fn drop(&mut self) {
                    terminate_all();
                }
            }
            let _cleanup = Cleanup;
            let barrier = Arc::new(std::sync::Barrier::new(5));
            let directories: Vec<_> = (0..4).map(|_| Directory::new()).collect();
            let logs: Vec<_> = directories.iter().map(|d| d.0.join("output")).collect();
            let workers: Vec<_> = directories
                .into_iter()
                .map(|directory| {
                    let barrier = barrier.clone();
                    thread::spawn(move || {
                        barrier.wait();
                        let result = directory.run(
                            "printf ready; (sleep 0.2; printf leaked > \"$1\") & sleep 5",
                            Duration::from_secs(5),
                            1024,
                        );
                        (directory, result)
                    })
                })
                .collect();
            barrier.wait();
            let ready_deadline = Instant::now() + Duration::from_secs(1);
            while !logs
                .iter()
                .any(|p| fs::metadata(p).is_ok_and(|m| m.len() > 0))
            {
                assert!(Instant::now() < ready_deadline, "Jobs did not start");
                thread::sleep(Duration::from_millis(5));
            }
            let started = Instant::now();
            terminate_all();
            let completed: Vec<_> = workers
                .into_iter()
                .map(|worker| worker.join().unwrap())
                .collect();
            assert!(started.elapsed() < Duration::from_secs(2));
            for (_, result) in &completed {
                match result {
                    Ok(status) => assert!(!status.success()),
                    Err(Error::Spawn(error)) => {
                        assert_eq!(error.kind(), io::ErrorKind::Interrupted)
                    }
                    other => panic!("Unexpected shutdown result: {other:?}"),
                }
            }
            let directory = Directory::new();
            assert!(matches!(
                directory.run("exit 0", Duration::from_secs(1), 1024),
                Err(Error::Spawn(error)) if error.kind() == io::ErrorKind::Interrupted
            ));
            thread::sleep(Duration::from_millis(250));
            for (directory, _) in completed {
                assert!(!directory.0.join("leaked").exists());
            }
            return;
        }
        let directory = Directory::new();
        let test_module = module_path!().split_once("::").unwrap().1;
        let test_name =
            format!("{test_module}::shutdown_stops_concurrent_jobs_and_rejects_later_spawns");
        let mut command = Command::new(std::env::current_exe().unwrap());
        command
            .args(["--exact", &test_name, "--nocapture"])
            .env(CHILD_TEST, "1")
            .stdin(Stdio::null());
        let log = File::create(directory.0.join("output")).unwrap();
        let result = run(
            &mut command,
            log.try_clone().unwrap(),
            log,
            Duration::from_secs(4),
            16 * 1024,
        );
        assert!(
            result.as_ref().is_ok_and(|status| status.success()),
            "Shutdown test failed: {result:?}\n{}",
            fs::read_to_string(directory.0.join("output")).unwrap_or_default()
        );
    }
}
