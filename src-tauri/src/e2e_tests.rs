//! End-to-end checks against REAL llama.cpp binaries (not run by default).
//!
//! Runs the app's own detection (`runtime`), dry run (`launch::prepare`) and process manager
//! (`process::ServerManager`) against an actual `llama-server` and unified `llama`, then talks to
//! the started server over HTTP. Prints one PASS/FAIL line per check.
//!
//!   LLAMASERVE_E2E_BIN=<folder with llama-server and llama>
//!   LLAMASERVE_E2E_MODEL=<gguf with chat template>
//!   LLAMASERVE_E2E_MODEL_NOTPL=<gguf without chat template>
//!   cargo test e2e -- --ignored --nocapture --test-threads=1

use crate::launch::{self, Level, RunRequest};
use crate::process::{Phase, ServerManager};
use crate::runtime::{self, RuntimeKind, RuntimeSource};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

struct Report(Vec<(bool, String)>);
impl Report {
    fn check(&mut self, ok: bool, name: &str, detail: String) {
        println!("{} {name}: {detail}", if ok { "PASS" } else { "FAIL" });
        self.0.push((ok, name.to_string()));
    }
}

fn env_path(k: &str) -> Option<PathBuf> {
    std::env::var_os(k).map(PathBuf::from)
}

fn free_port() -> u16 {
    TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port()
}

/// Minimal HTTP/1.1 client: returns (status, body).
fn http(port: u16, method: &str, path: &str, body: Option<&str>) -> Option<(u16, String)> {
    let mut s = TcpStream::connect(("127.0.0.1", port)).ok()?;
    s.set_read_timeout(Some(Duration::from_secs(60))).ok()?;
    let body = body.unwrap_or("");
    let req = format!(
        "{method} {path} HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    s.write_all(req.as_bytes()).ok()?;
    let mut out = String::new();
    s.read_to_string(&mut out).ok()?;
    let status = out.split_whitespace().nth(1)?.parse().ok()?;
    let body = out.split_once("\r\n\r\n").map(|x| x.1).unwrap_or("");
    Some((status, body.to_string()))
}

fn link_dir(name: &str, bins: &[(&Path, &str)]) -> String {
    let d = std::env::temp_dir().join(name);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    for (src, as_name) in bins {
        #[cfg(unix)]
        std::os::unix::fs::symlink(src, d.join(as_name)).unwrap();
        #[cfg(windows)]
        std::fs::copy(src, d.join(as_name)).unwrap();
    }
    d.to_string_lossy().into_owned()
}

fn req(runtime: &str, model: &Path, port: u16) -> RunRequest {
    RunRequest {
        runtime_folder: Some(runtime.to_string()),
        model: Some(model.to_string_lossy().into_owned()),
        host: "127.0.0.1".into(),
        port,
        server_extra_args: String::new(),
        ctx_size: Some(512),
        gpu: true,
        run_extra_args: "--threads 2".into(),
        mmproj: String::new(),
        template_file: String::new(),
    }
}

/// prepare -> start -> wait Ready -> /health -> chat -> stop. Returns the command line used.
fn launch_and_chat(r: &mut Report, label: &str, rq: &RunRequest) -> Option<String> {
    let (plan, spec) = launch::prepare(rq);
    let errors: Vec<_> = plan
        .lines
        .iter()
        .filter(|l| l.level == Level::Error)
        .map(|l| l.text.clone())
        .collect();
    r.check(
        plan.ok && spec.is_some(),
        &format!("{label} · dry run"),
        if errors.is_empty() {
            plan.command.clone().unwrap_or_default()
        } else {
            errors.join(" | ")
        },
    );
    let spec = spec?;
    let mgr = ServerManager::new(Arc::new(|_| {}));
    let log = std::env::temp_dir().join(format!("llamaserve-e2e-{}.log", rq.port));
    let started = mgr.start(&spec, &log);
    r.check(
        started.is_ok(),
        &format!("{label} · start"),
        started
            .as_ref()
            .map(|s| format!("pid {:?}", s.pid))
            .unwrap_or_else(|e| e.clone()),
    );
    let t0 = Instant::now();
    while t0.elapsed() < Duration::from_secs(90) {
        match mgr.state().phase {
            Phase::Ready | Phase::Exited => break,
            _ => std::thread::sleep(Duration::from_millis(200)),
        }
    }
    let phase = mgr.state().phase;
    r.check(
        phase == Phase::Ready,
        &format!("{label} · reaches Ready"),
        format!("{phase:?} after {:.1}s", t0.elapsed().as_secs_f32()),
    );
    let health = http(rq.port, "GET", "/health", None);
    r.check(
        matches!(health, Some((200, _))),
        &format!("{label} · GET /health"),
        format!("{:?}", health.map(|h| h.0)),
    );
    let chat = http(
        rq.port,
        "POST",
        "/v1/chat/completions",
        Some(r#"{"messages":[{"role":"user","content":"hi"}],"max_tokens":4}"#),
    );
    let chat_ok = matches!(&chat, Some((200, b)) if b.contains("\"choices\""));
    r.check(
        chat_ok,
        &format!("{label} · POST /v1/chat/completions"),
        chat.map(|(s, b)| format!("{s} {}", &b[..b.len().min(90)]))
            .unwrap_or_else(|| "no reply".into()),
    );
    mgr.stop();
    std::thread::sleep(Duration::from_millis(300));
    let freed = TcpListener::bind(("127.0.0.1", rq.port)).is_ok();
    r.check(
        mgr.state().phase == Phase::Stopped && freed,
        &format!("{label} · stop frees the port"),
        format!("{:?}, port free: {freed}", mgr.state().phase),
    );
    Some(spec.display)
}

#[test]
#[ignore]
fn e2e() {
    let (Some(bin), Some(model), Some(model_notpl)) = (
        env_path("LLAMASERVE_E2E_BIN"),
        env_path("LLAMASERVE_E2E_MODEL"),
        env_path("LLAMASERVE_E2E_MODEL_NOTPL"),
    ) else {
        println!("set LLAMASERVE_E2E_BIN / _MODEL / _MODEL_NOTPL");
        return;
    };
    let exe = std::env::consts::EXE_SUFFIX;
    let server_bin = bin.join(format!("llama-server{exe}"));
    let llama_bin = bin.join(format!("llama{exe}"));
    let mut r = Report(Vec::new());

    // ---------- detection: folders ----------
    let only_server = link_dir(
        "e2e-only-server",
        &[(&server_bin, &format!("llama-server{exe}"))],
    );
    let only_llama = link_dir("e2e-only-llama", &[(&llama_bin, &format!("llama{exe}"))]);
    let both = link_dir(
        "e2e-both",
        &[
            (&server_bin, &format!("llama-server{exe}")),
            (&llama_bin, &format!("llama{exe}")),
        ],
    );
    let empty = link_dir("e2e-empty", &[]);

    let i = runtime::inspect(&only_server);
    r.check(
        i.kind == Some(RuntimeKind::LlamaServer) && i.version.is_some(),
        "folder with only llama-server",
        format!("kind {:?}, version {:?}", i.kind, i.version),
    );
    let i = runtime::inspect(&only_llama);
    r.check(
        i.kind == Some(RuntimeKind::LlamaServe) && i.version.is_some(),
        "folder with only llama (unified)",
        format!("kind {:?}, version {:?}", i.kind, i.version),
    );
    let i = runtime::inspect(&both);
    r.check(
        i.kind == Some(RuntimeKind::LlamaServer),
        "folder with both prefers llama-server",
        format!("kind {:?}", i.kind),
    );
    let i = runtime::inspect(&empty);
    r.check(
        i.exe.is_none(),
        "empty folder = not found",
        format!("exe {:?}", i.exe),
    );

    // ---------- detection: commands on PATH ----------
    let old_path = std::env::var_os("PATH").unwrap_or_default();
    let mut paths = vec![bin.clone()];
    paths.extend(std::env::split_paths(&old_path));
    // SAFETY: single-threaded test (--test-threads=1); nothing else reads PATH concurrently.
    unsafe { std::env::set_var("PATH", std::env::join_paths(paths).unwrap()) };

    for (name, kind) in [
        ("llama-server", RuntimeKind::LlamaServer),
        ("llama", RuntimeKind::LlamaServe),
    ] {
        let i = runtime::inspect(name);
        r.check(
            i.source == RuntimeSource::Path && i.kind == Some(kind) && i.version.is_some(),
            &format!("`{name}` on PATH"),
            format!(
                "source {:?}, kind {:?}, version {:?}",
                i.source, i.kind, i.version
            ),
        );
    }
    let found = runtime::find_installed();
    r.check(
        found.len() == 2,
        "find_installed finds both commands",
        format!(
            "{:?}",
            found
                .iter()
                .map(|f| (&f.folder, &f.version))
                .collect::<Vec<_>>()
        ),
    );
    let i = runtime::inspect("llamaserve-no-such-command");
    r.check(
        i.exe.is_none(),
        "missing command = not found",
        format!("exe {:?}", i.exe),
    );

    // ---------- launch: every runtime kind, real server, real HTTP ----------
    for (label, rt) in [
        ("folder llama-server", only_server.as_str()),
        ("folder llama (serve)", only_llama.as_str()),
        ("PATH llama-server", "llama-server"),
        ("PATH llama (serve)", "llama"),
    ] {
        let cmd = launch_and_chat(&mut r, label, &req(rt, &model, free_port()));
        if let Some(cmd) = cmd {
            let serve = cmd.contains(" serve ");
            let want_serve = label.contains("(serve)");
            r.check(
                serve == want_serve,
                &format!("{label} · `serve` sub-command only for unified llama"),
                cmd,
            );
        }
    }

    // ---------- launch options ----------
    let mut q = req("llama-server", &model, free_port());
    q.gpu = false;
    let cmd = launch_and_chat(&mut r, "GPU off", &q).unwrap_or_default();
    r.check(
        cmd.contains("--device none"),
        "GPU off adds --device none",
        cmd,
    );

    let tpl = std::env::temp_dir().join("e2e-template.jinja");
    std::fs::write(
        &tpl,
        "{% for m in messages %}{{ m['role'] }}: {{ m['content'] }}\n{% endfor %}assistant:",
    )
    .unwrap();
    let mut q = req("llama", &model_notpl, free_port());
    q.template_file = tpl.to_string_lossy().into_owned();
    let cmd = launch_and_chat(&mut r, "template file via llama serve", &q).unwrap_or_default();
    r.check(
        cmd.contains("--chat-template-file"),
        "File template passes --chat-template-file",
        cmd,
    );

    let (plan, _) = launch::prepare(&req("llama-server", &model_notpl, free_port()));
    let warned = plan
        .lines
        .iter()
        .any(|l| l.level == Level::Warn && l.text.to_lowercase().contains("template"));
    r.check(
        warned,
        "model without template + empty template field warns",
        String::new(),
    );

    // port already in use
    let busy = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = busy.local_addr().unwrap().port();
    let (plan, spec) = launch::prepare(&req("llama-server", &model, port));
    r.check(
        !plan.ok && spec.is_none(),
        "port in use blocks launch",
        plan.lines
            .iter()
            .filter(|l| l.level != Level::Ok)
            .map(|l| l.text.clone())
            .collect::<Vec<_>>()
            .join(" | "),
    );
    drop(busy);

    // a PATH command that disappeared
    let (plan, spec) = launch::prepare(&req("llamaserve-no-such-command", &model, free_port()));
    r.check(
        !plan.ok && spec.is_none(),
        "removed PATH command blocks launch with a clear error",
        plan.lines
            .iter()
            .filter(|l| l.level == Level::Error)
            .map(|l| l.text.clone())
            .collect::<Vec<_>>()
            .join(" | "),
    );

    unsafe { std::env::set_var("PATH", old_path) };
    let failed: Vec<_> = r.0.iter().filter(|(ok, _)| !ok).map(|x| &x.1).collect();
    println!("\n{} checks, {} failed", r.0.len(), failed.len());
    assert!(failed.is_empty(), "failed: {failed:?}");
}
