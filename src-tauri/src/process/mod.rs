//! Owns the llama-server child process: start, stop, live logs, /health polling,
//! crash detection and cleanup.
//!
//! Cleanup guarantees:
//! - App closes normally -> `stop()` is called from the Tauri exit handler (lib.rs).
//! - App crashes / is killed (Windows) -> the child is in a Job Object with
//!   KILL_ON_JOB_CLOSE, so Windows kills it when our process dies. No orphaned
//!   llama-server sitting in VRAM.
//!
//! Events go out through an `Emit` callback, so this module has no Tauri dependency
//! and can be tested with a fake server.

mod health;
#[cfg(windows)]
mod job;

use serde::Serialize;
use std::fs::{self, File};
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use crate::launch::STRIPPED_ENV_PREFIX;

const MONITOR_TICK: Duration = Duration::from_millis(250);
const HEALTH_EVERY_TICKS: u32 = 4; // ~1 s

// ---------- public types ----------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Phase {
    /// Not running (never started, or stopped by the user).
    Stopped,
    /// Process spawned, HTTP port not answering yet.
    Starting,
    /// /health answers but not 200 yet (model loading).
    Loading,
    /// /health = 200: accepting requests.
    Ready,
    /// Process ended on its own (crash, bad args, out of memory...).
    Exited,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ServerState {
    pub phase: Phase,
    pub pid: Option<u32>,
    pub host: Option<String>,
    pub port: Option<u16>,
    pub command: Option<String>,
    pub exit_code: Option<i32>,
    pub started_at_ms: Option<u64>,
}

impl Default for ServerState {
    fn default() -> Self {
        Self {
            phase: Phase::Stopped,
            pid: None,
            host: None,
            port: None,
            command: None,
            exit_code: None,
            started_at_ms: None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Stream {
    Out,
    Err,
    /// Messages from llamaserve itself ("started", "ready", "stopped"...).
    App,
}

#[derive(Debug, Clone, Serialize)]
pub struct LogLine {
    pub stream: Stream,
    pub line: String,
}

pub enum Event {
    Log(LogLine),
    State(ServerState),
}

pub type Emit = Arc<dyn Fn(Event) + Send + Sync>;

/// Everything needed to spawn the process (built by `launch::prepare`).
#[derive(Debug, Clone)]
pub struct LaunchSpec {
    pub exe: PathBuf,
    pub args: Vec<String>,
    /// Folder runtimes run inside their folder; PATH commands keep the app's working dir.
    pub cwd: Option<PathBuf>,
    pub host: String,
    pub port: u16,
    pub display: String,
}

// ---------- manager ----------

#[derive(Clone)]
pub struct ServerManager {
    inner: Arc<Inner>,
}

struct Inner {
    emit: Emit,
    child: Mutex<Option<Child>>,
    state: Mutex<ServerState>,
    /// Bumped on every start/stop; background threads quit when it changes.
    generation: AtomicU64,
    #[cfg(windows)]
    job: Option<job::Job>,
}

/// A poisoned mutex only means another thread panicked mid-update; the data is still usable.
fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

impl ServerManager {
    pub fn new(emit: Emit) -> Self {
        #[cfg(windows)]
        let job = job::Job::new();
        #[cfg(windows)]
        if job.is_none() {
            log::warn!("could not create job object; llama-server may outlive a crash");
        }

        Self {
            inner: Arc::new(Inner {
                emit,
                child: Mutex::new(None),
                state: Mutex::new(ServerState::default()),
                generation: AtomicU64::new(0),
                #[cfg(windows)]
                job,
            }),
        }
    }

    pub fn state(&self) -> ServerState {
        lock(&self.inner.state).clone()
    }

    pub fn start(&self, spec: &LaunchSpec, log_path: &Path) -> Result<ServerState, String> {
        let inner = &self.inner;
        let mut slot = lock(&inner.child);
        if slot.is_some() {
            return Err("llama-server is already running. Stop it first.".into());
        }
        let generation = inner.generation.fetch_add(1, Ordering::SeqCst) + 1;

        let mut cmd = Command::new(&spec.exe);
        cmd.args(&spec.args)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        if let Some(cwd) = &spec.cwd {
            cmd.current_dir(cwd);
        }
        for (key, _) in std::env::vars_os() {
            if key.to_string_lossy().starts_with(STRIPPED_ENV_PREFIX) {
                cmd.env_remove(key);
            }
        }
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            cmd.creation_flags(CREATE_NO_WINDOW);
        }

        let mut child = cmd
            .spawn()
            .map_err(|e| format!("Could not start {}: {e}", spec.exe.display()))?;

        #[cfg(windows)]
        if let Some(job) = &inner.job
            && !job.assign(&child)
        {
            log::warn!("could not attach llama-server to job object");
        }

        let log_file = open_log(log_path);
        if let Some(out) = child.stdout.take() {
            spawn_reader(out, Stream::Out, inner.emit.clone(), log_file.clone());
        }
        if let Some(err) = child.stderr.take() {
            spawn_reader(err, Stream::Err, inner.emit.clone(), log_file.clone());
        }

        let pid = child.id();
        *slot = Some(child);
        drop(slot);

        self.app_log(&format!("Started (pid {pid}): {}", spec.display));
        let state = self.set_state(|s| {
            *s = ServerState {
                phase: Phase::Starting,
                pid: Some(pid),
                host: Some(spec.host.clone()),
                port: Some(spec.port),
                command: Some(spec.display.clone()),
                exit_code: None,
                started_at_ms: Some(now_ms()),
            };
        });

        let me = self.clone();
        let (host, port) = (spec.host.clone(), spec.port);
        thread::spawn(move || me.monitor(generation, &host, port));

        Ok(state)
    }

    /// Kills the process if running. Safe to call any time, any number of times.
    pub fn stop(&self) -> ServerState {
        self.inner.generation.fetch_add(1, Ordering::SeqCst);
        let child = lock(&self.inner.child).take();
        if let Some(mut child) = child {
            let pid = child.id();
            let _ = child.kill();
            let _ = child.wait(); // reap, so the OS frees it now
            self.app_log(&format!("Stopped (pid {pid})."));
        }
        self.set_state(|s| {
            s.phase = Phase::Stopped;
            s.pid = None;
        })
    }

    /// Background loop: detects exit every tick, polls /health every ~1 s.
    fn monitor(&self, generation: u64, host: &str, port: u16) {
        let mut tick = 0u32;
        loop {
            thread::sleep(MONITOR_TICK);
            if self.inner.generation.load(Ordering::SeqCst) != generation {
                return; // stopped or restarted
            }

            // 1. did it exit on its own?
            let exited = {
                let mut slot = lock(&self.inner.child);
                match slot.as_mut().map(|c| c.try_wait()) {
                    Some(Ok(Some(status))) => {
                        slot.take();
                        Some(status.code())
                    }
                    Some(Ok(None)) => None,
                    Some(Err(e)) => {
                        log::error!("try_wait failed: {e}");
                        None
                    }
                    None => return, // already taken by stop()
                }
            };
            if let Some(code) = exited {
                let code_text = code.map_or("killed".to_string(), |c| c.to_string());
                self.app_log(&format!(
                    "llama-server exited (code {code_text}). See the log above."
                ));
                self.set_state(|s| {
                    s.phase = Phase::Exited;
                    s.pid = None;
                    s.exit_code = code;
                });
                return;
            }

            // 2. health
            tick += 1;
            if !tick.is_multiple_of(HEALTH_EVERY_TICKS) {
                continue;
            }
            let next = match health::probe(host, port) {
                Some(200) => Phase::Ready,
                Some(_) => Phase::Loading,
                None => Phase::Starting,
            };
            let current = self.state().phase;
            if current != next && self.inner.generation.load(Ordering::SeqCst) == generation {
                if next == Phase::Ready {
                    self.app_log(&format!(
                        "Ready: http://{}:{port}  (OpenAI API: /v1)",
                        health::client_host(host)
                    ));
                }
                self.set_state(|s| s.phase = next);
            }
        }
    }

    fn set_state(&self, f: impl FnOnce(&mut ServerState)) -> ServerState {
        let snapshot = {
            let mut s = lock(&self.inner.state);
            f(&mut s);
            s.clone()
        };
        (self.inner.emit)(Event::State(snapshot.clone()));
        snapshot
    }

    fn app_log(&self, line: &str) {
        (self.inner.emit)(Event::Log(LogLine {
            stream: Stream::App,
            line: line.to_string(),
        }));
    }
}

/// Fresh log file per launch: <data>/logs/llama-server.log. Logging to file is best-effort.
fn open_log(path: &Path) -> Option<Arc<Mutex<File>>> {
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    match File::create(path) {
        Ok(f) => Some(Arc::new(Mutex::new(f))),
        Err(e) => {
            log::warn!("could not open log file {}: {e}", path.display());
            None
        }
    }
}

fn spawn_reader(
    pipe: impl Read + Send + 'static,
    stream: Stream,
    emit: Emit,
    file: Option<Arc<Mutex<File>>>,
) {
    thread::spawn(move || {
        let mut reader = BufReader::new(pipe);
        let mut buf = Vec::new();
        loop {
            buf.clear();
            match reader.read_until(b'\n', &mut buf) {
                Ok(0) | Err(_) => break, // EOF: process closed the pipe
                Ok(_) => {
                    let line = String::from_utf8_lossy(&buf)
                        .trim_end_matches(['\r', '\n'])
                        .to_string();
                    if let Some(f) = &file {
                        let _ = writeln!(lock(f), "{line}");
                    }
                    emit(Event::Log(LogLine { stream, line }));
                }
            }
        }
    });
}

// Integration tests use a tiny Python HTTP server as a stand-in for llama-server.
#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::net::TcpListener;
    use std::time::Instant;

    const FAKE_SERVER: &str = r#"
import sys, time, http.server
port = int(sys.argv[1]); t0 = time.time()
class H(http.server.BaseHTTPRequestHandler):
    def do_GET(s):
        code = 200 if time.time() - t0 > 1.5 else 503
        s.send_response(code); s.end_headers(); s.wfile.write(b'{}')
    def log_message(*a): pass
print("loading model...", flush=True)
print("some warning", file=sys.stderr, flush=True)
http.server.HTTPServer(("127.0.0.1", port), H).serve_forever()
"#;

    fn free_port() -> u16 {
        TcpListener::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap()
            .port()
    }

    fn manager() -> (ServerManager, Arc<Mutex<Vec<String>>>) {
        let seen = Arc::new(Mutex::new(Vec::new()));
        let s2 = seen.clone();
        let emit: Emit = Arc::new(move |e| {
            let text = match e {
                Event::Log(l) => format!("log:{:?}:{}", l.stream, l.line),
                Event::State(s) => format!("state:{:?}", s.phase),
            };
            lock(&s2).push(text);
        });
        (ServerManager::new(emit), seen)
    }

    fn spec(args: Vec<String>, port: u16) -> LaunchSpec {
        LaunchSpec {
            exe: "python3".into(),
            args,
            cwd: Some(std::env::temp_dir()),
            host: "127.0.0.1".into(),
            port,
            display: "python3 fake".into(),
        }
    }

    fn wait_for(m: &ServerManager, phase: Phase, secs: u64) -> bool {
        let end = Instant::now() + Duration::from_secs(secs);
        while Instant::now() < end {
            if m.state().phase == phase {
                return true;
            }
            thread::sleep(Duration::from_millis(100));
        }
        false
    }

    #[test]
    fn start_goes_ready_streams_logs_and_stop_kills() {
        let (m, seen) = manager();
        let port = free_port();
        let log = std::env::temp_dir().join("llamaserve-test-proc/llama-server.log");
        let st = m
            .start(
                &spec(
                    vec!["-c".into(), FAKE_SERVER.into(), port.to_string()],
                    port,
                ),
                &log,
            )
            .unwrap();
        assert_eq!(st.phase, Phase::Starting);
        let pid = st.pid.unwrap();

        assert!(
            m.start(&spec(vec![], port), &log).is_err(),
            "double start must fail"
        );
        assert!(
            wait_for(&m, Phase::Ready, 10),
            "never became ready: {:?}",
            lock(&seen)
        );

        let events = lock(&seen).join("\n");
        assert!(events.contains("log:Out:loading model..."));
        assert!(events.contains("log:Err:some warning"));
        assert!(events.contains("state:Loading") || events.contains("state:Starting"));
        assert!(
            fs::read_to_string(&log)
                .unwrap()
                .contains("loading model...")
        );

        assert_eq!(m.stop().phase, Phase::Stopped);
        thread::sleep(Duration::from_millis(300));
        assert!(
            !Path::new(&format!("/proc/{pid}")).exists(),
            "process still alive"
        );
        assert_eq!(m.stop().phase, Phase::Stopped, "second stop is a no-op");
    }

    #[test]
    fn crash_is_detected_with_exit_code() {
        let (m, _) = manager();
        let port = free_port();
        let log = std::env::temp_dir().join("llamaserve-test-proc2/llama-server.log");
        m.start(
            &spec(
                vec![
                    "-c".into(),
                    "import sys; print('bad arg'); sys.exit(3)".into(),
                ],
                port,
            ),
            &log,
        )
        .unwrap();
        assert!(wait_for(&m, Phase::Exited, 5));
        assert_eq!(m.state().exit_code, Some(3));
        // can start again after a crash
        assert!(
            m.start(&spec(vec!["-c".into(), "pass".into()], port), &log)
                .is_ok()
        );
        m.stop();
    }

    #[test]
    fn missing_exe_is_an_error_not_a_panic() {
        let (m, _) = manager();
        let mut s = spec(vec![], 1);
        s.exe = "/definitely/not/here/llama-server".into();
        let log = std::env::temp_dir().join("llamaserve-test-proc3/x.log");
        assert!(m.start(&s, &log).is_err());
        assert_eq!(m.state().phase, Phase::Stopped);
    }
}
