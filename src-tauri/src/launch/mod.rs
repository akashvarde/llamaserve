//! Builds the llama-server command line and a dry-run report of what launching
//! would do. Nothing is started here.
//!
//! GPU toggle (no -ngl):
//!   on  -> no flag; llama-server decides offload itself (default -ngl auto)
//!   off -> `--device none` ("none = don't offload", llama-server --help)

use crate::config::TemplateMode;
use crate::models::has_chat_template;
use crate::process::LaunchSpec;
use crate::runtime::{self, RuntimeKind};
use serde::{Deserialize, Serialize};
use std::net::TcpListener;
use std::path::Path;

/// Everything the Run button needs, sent from the frontend.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RunRequest {
    pub runtime_folder: Option<String>,
    pub model: Option<String>,
    pub host: String,
    pub port: u16,
    #[serde(default)]
    pub server_extra_args: String,
    pub ctx_size: Option<u32>,
    pub gpu: bool,
    #[serde(default)]
    pub run_extra_args: String,
    #[serde(default)]
    pub mmproj: String,
    #[serde(default)]
    pub template_mode: TemplateMode,
    #[serde(default)]
    pub template_text: String,
    #[serde(default)]
    pub template_file: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Level {
    Info,
    Ok,
    Warn,
    Error,
}

#[derive(Debug, Clone, Serialize)]
pub struct PlanLine {
    pub level: Level,
    pub text: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RunPlan {
    pub ok: bool,
    pub command: Option<String>,
    pub lines: Vec<PlanLine>,
}

/// Env vars llama-server reads as defaults. The launcher will strip them so the
/// preset is the only source of truth.
pub const STRIPPED_ENV_PREFIX: &str = "LLAMA_ARG_";

/// Dry run only.
pub fn plan(req: &RunRequest) -> RunPlan {
    prepare(req).0
}

/// Runs every check. The `LaunchSpec` is `Some` only when there are zero errors,
/// so Start launches exactly what the dry run printed.
pub fn prepare(req: &RunRequest) -> (RunPlan, Option<LaunchSpec>) {
    let mut lines = Vec::new();
    let mut push = |level, text: String| lines.push(PlanLine { level, text });

    // 1. runtime
    let rt = req.runtime_folder.as_deref().map(runtime::inspect);
    let exe = match &rt {
        None => {
            push(Level::Error, "Runtime: none selected (Runtime tab).".into());
            None
        }
        Some(info) => match (&info.exe, info.kind) {
            (Some(exe), Some(kind)) => {
                push(Level::Ok, format!("Runtime: {exe}"));
                push(Level::Info, format!("Working dir: {}", info.folder));
                Some((exe.clone(), kind, info.folder.clone()))
            }
            _ => {
                push(
                    Level::Error,
                    format!("Runtime: no llama-server found in {}", info.folder),
                );
                None
            }
        },
    };

    // 2. model
    let model = match req.model.as_deref() {
        None => {
            push(Level::Error, "Model: none selected (Models tab).".into());
            None
        }
        Some(m) if !Path::new(m).is_file() => {
            push(Level::Error, format!("Model: file not found: {m}"));
            None
        }
        Some(m) => {
            let size = Path::new(m).metadata().map(|x| x.len()).unwrap_or(0);
            push(
                Level::Ok,
                format!("Model: {m} ({:.1} GB)", size as f64 / 1024f64.powi(3)),
            );
            Some(m.to_string())
        }
    };

    // 3. server address
    let host = req.host.trim();
    if host.is_empty() {
        push(Level::Error, "Server: host is empty (Server tab).".into());
    } else if req.port == 0 {
        push(Level::Error, "Server: port 0 is not valid.".into());
    } else if port_free(host, req.port) {
        push(Level::Ok, format!("Server: {host}:{} is free", req.port));
    } else {
        push(
            Level::Error,
            format!(
                "Server: {host}:{} is already in use (another llama-server running?)",
                req.port
            ),
        );
    }

    // 4. settings summary
    push(
        Level::Info,
        match req.ctx_size {
            Some(c) => format!("Context: {c} tokens (-c {c})"),
            None => "Context: model default (no -c)".into(),
        },
    );
    push(
        Level::Info,
        if req.gpu {
            "GPU: enabled (llama-server decides how much to offload)".into()
        } else {
            "GPU: disabled (--device none, CPU only)".into()
        },
    );

    // 4b. vision projector
    let mmproj = req.mmproj.trim();
    if !mmproj.is_empty() {
        if Path::new(mmproj).is_file() {
            push(Level::Ok, format!("Vision: --mmproj {mmproj}"));
        } else {
            push(
                Level::Error,
                format!("Vision: mmproj file not found: {mmproj}"),
            );
        }
    }

    // 4c. chat template
    match req.template_mode {
        TemplateMode::Model => {
            if model
                .as_deref()
                .and_then(|m| has_chat_template(Path::new(m)))
                == Some(false)
            {
                push(
                    Level::Warn,
                    "Chat template: this GGUF has none embedded. Chat may not work; set one under Chat template.".into(),
                );
            } else {
                push(Level::Info, "Chat template: from model".into());
            }
        }
        TemplateMode::Text => {
            if req.template_text.trim().is_empty() {
                push(
                    Level::Error,
                    "Chat template: text mode selected but the box is empty.".into(),
                );
            } else {
                push(
                    Level::Info,
                    "Chat template: custom text (--chat-template)".into(),
                );
            }
        }
        TemplateMode::File => {
            let f = req.template_file.trim();
            if f.is_empty() {
                push(
                    Level::Error,
                    "Chat template: file mode selected but no file chosen.".into(),
                );
            } else if Path::new(f).is_file() {
                push(
                    Level::Ok,
                    format!("Chat template: --chat-template-file {f}"),
                );
            } else {
                push(Level::Error, format!("Chat template: file not found: {f}"));
            }
        }
    }

    // 5. env vars that will be stripped
    let env_names = llama_env_vars();
    if env_names.is_empty() {
        push(
            Level::Ok,
            format!("Env: no {STRIPPED_ENV_PREFIX}* variables set"),
        );
    } else {
        push(
            Level::Warn,
            format!(
                "Env: will remove {} {STRIPPED_ENV_PREFIX}* variable(s) for this launch: {}",
                env_names.len(),
                env_names.join(", ")
            ),
        );
    }

    // 6. command
    let built = model.as_deref().map(|m| {
        let (exe_path, kind, _) = exe.clone().unwrap_or_else(|| {
            (
                "llama-server".into(),
                RuntimeKind::LlamaServer,
                String::new(),
            )
        });
        let args = build_args(kind, m, req);
        let display = display_command(&exe_path, &args);
        (args, display)
    });
    if let Some((_, display)) = &built {
        push(Level::Info, format!("Command: {display}"));
    }

    let errors = lines.iter().filter(|l| l.level == Level::Error).count();
    let ok = errors == 0;
    lines.push(if ok {
        PlanLine {
            level: Level::Ok,
            text: "All checks passed.".into(),
        }
    } else {
        PlanLine {
            level: Level::Error,
            text: format!("{errors} problem(s) to fix before launching."),
        }
    });

    let spec = match (ok, exe, &built) {
        (true, Some((exe_path, _, cwd)), Some((args, display))) => Some(LaunchSpec {
            exe: exe_path.into(),
            args: args.clone(),
            cwd: cwd.into(),
            host: host.to_string(),
            port: req.port,
            display: display.clone(),
        }),
        _ => None,
    };

    let plan = RunPlan {
        ok,
        command: built.map(|(_, d)| d),
        lines,
    };
    (plan, spec)
}

pub fn build_args(kind: RuntimeKind, model: &str, req: &RunRequest) -> Vec<String> {
    let mut args = Vec::new();
    if kind == RuntimeKind::LlamaServe {
        args.push("serve".into());
    }
    args.extend(["-m".into(), model.to_string()]);
    if let Some(c) = req.ctx_size {
        args.extend(["-c".into(), c.to_string()]);
    }
    if !req.gpu {
        args.extend(["--device".into(), "none".into()]);
    }
    let mmproj = req.mmproj.trim();
    if !mmproj.is_empty() {
        args.extend(["--mmproj".into(), mmproj.to_string()]);
    }
    match req.template_mode {
        TemplateMode::Model => {}
        TemplateMode::Text => {
            let t = req.template_text.trim();
            if !t.is_empty() {
                args.extend(["--chat-template".into(), t.to_string()]);
            }
        }
        TemplateMode::File => {
            let f = req.template_file.trim();
            if !f.is_empty() {
                args.extend(["--chat-template-file".into(), f.to_string()]);
            }
        }
    }
    args.extend([
        "--host".into(),
        req.host.trim().to_string(),
        "--port".into(),
        req.port.to_string(),
    ]);
    args.extend(split_args(&req.server_extra_args));
    args.extend(split_args(&req.run_extra_args));
    args
}

/// Splits on whitespace, keeping "double quoted parts" together.
/// No backslash escaping, so Windows paths like C:\models\x.gguf stay intact.
pub fn split_args(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut in_quotes = false;
    let mut has_token = false;

    for ch in s.chars() {
        match ch {
            '"' => {
                in_quotes = !in_quotes;
                has_token = true;
            }
            c if c.is_whitespace() && !in_quotes => {
                if has_token {
                    out.push(std::mem::take(&mut cur));
                    has_token = false;
                }
            }
            c => {
                cur.push(c);
                has_token = true;
            }
        }
    }
    if has_token {
        out.push(cur);
    }
    out
}

fn display_command(exe: &str, args: &[String]) -> String {
    std::iter::once(exe)
        .chain(args.iter().map(String::as_str))
        .map(|a| {
            if a.is_empty() || a.contains(char::is_whitespace) {
                format!("\"{a}\"")
            } else {
                a.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn port_free(host: &str, port: u16) -> bool {
    TcpListener::bind((host, port)).is_ok()
}

fn llama_env_vars() -> Vec<String> {
    let mut names: Vec<String> = std::env::vars_os()
        .filter_map(|(k, _)| k.into_string().ok())
        .filter(|k| k.starts_with(STRIPPED_ENV_PREFIX))
        .collect();
    names.sort();
    names
}

#[cfg(test)]
mod tests {
    use super::*;

    fn req() -> RunRequest {
        RunRequest {
            runtime_folder: None,
            model: Some("C:\\models\\a.gguf".into()),
            host: "127.0.0.1".into(),
            port: 8080,
            server_extra_args: String::new(),
            ctx_size: None,
            gpu: true,
            run_extra_args: String::new(),
            mmproj: String::new(),
            template_mode: TemplateMode::Model,
            template_text: String::new(),
            template_file: String::new(),
        }
    }

    #[test]
    fn mmproj_and_template_flags() {
        let mut r = req();
        r.mmproj = r"C:\m\mmproj-BF16.gguf".into();
        r.template_mode = TemplateMode::Text;
        r.template_text = "chatml".into();
        let a = build_args(RuntimeKind::LlamaServer, "m.gguf", &r);
        assert!(
            a.windows(2)
                .any(|w| w == ["--mmproj", r"C:\m\mmproj-BF16.gguf"])
        );
        assert!(a.windows(2).any(|w| w == ["--chat-template", "chatml"]));

        r.template_mode = TemplateMode::File;
        r.template_file = "t.jinja".into();
        let a = build_args(RuntimeKind::LlamaServer, "m.gguf", &r);
        assert!(
            a.windows(2)
                .any(|w| w == ["--chat-template-file", "t.jinja"])
        );
        assert!(!a.contains(&"--chat-template".to_string()));

        r.template_mode = TemplateMode::Model;
        r.mmproj = "  ".into();
        let a = build_args(RuntimeKind::LlamaServer, "m.gguf", &r);
        assert!(
            !a.iter()
                .any(|x| x.starts_with("--chat-template") || x == "--mmproj")
        );
    }

    #[test]
    fn missing_mmproj_or_template_file_is_an_error() {
        let mut r = req();
        r.mmproj = "/nope/mmproj.gguf".into();
        r.template_mode = TemplateMode::File;
        r.template_file = "/nope/t.jinja".into();
        let p = plan(&r);
        assert!(
            p.lines
                .iter()
                .any(|l| l.level == Level::Error && l.text.contains("mmproj file not found"))
        );
        assert!(
            p.lines.iter().any(
                |l| l.level == Level::Error && l.text.contains("Chat template: file not found")
            )
        );
    }

    #[test]
    fn split_keeps_quotes_and_windows_paths() {
        assert_eq!(
            split_args(r#"--alias "my model"  --mmproj C:\m\p.gguf"#),
            vec!["--alias", "my model", "--mmproj", r"C:\m\p.gguf"]
        );
        assert!(split_args("   ").is_empty());
        assert_eq!(split_args(r#"--x """#), vec!["--x", ""]);
    }

    #[test]
    fn gpu_off_adds_device_none_and_gpu_on_adds_nothing() {
        let mut r = req();
        let on = build_args(RuntimeKind::LlamaServer, "m.gguf", &r);
        assert!(!on.contains(&"--device".to_string()));
        assert!(!on.iter().any(|a| a == "-ngl"));

        r.gpu = false;
        let off = build_args(RuntimeKind::LlamaServer, "m.gguf", &r);
        let i = off.iter().position(|a| a == "--device").unwrap();
        assert_eq!(off[i + 1], "none");
    }

    #[test]
    fn unified_binary_gets_serve_subcommand_and_ctx() {
        let mut r = req();
        r.ctx_size = Some(8192);
        r.run_extra_args = "--jinja".into();
        let a = build_args(RuntimeKind::LlamaServe, "m.gguf", &r);
        assert_eq!(a[0], "serve");
        assert!(a.windows(2).any(|w| w == ["-c", "8192"]));
        assert_eq!(a.last().unwrap(), "--jinja");
    }

    #[test]
    fn plan_reports_missing_runtime_and_model_without_panicking() {
        let p = plan(&req());
        assert!(!p.ok);
        assert!(p.lines.iter().any(|l| l.text.contains("Runtime: none")));
        assert!(p.lines.iter().any(|l| l.text.contains("file not found")));
    }

    #[test]
    fn display_quotes_spaces() {
        assert_eq!(
            display_command(
                r"C:\My Tools\llama-server.exe",
                &["-m".into(), "a b.gguf".into()]
            ),
            r#""C:\My Tools\llama-server.exe" -m "a b.gguf""#
        );
    }
}
