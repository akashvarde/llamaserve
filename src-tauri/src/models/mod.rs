//! Recursive GGUF scan over the user's model folders.
//!
//! Skips: `mmproj` vision projectors (not standalone models) and parts 2..N of
//! split models (`*-00002-of-00003.gguf`); llama-server only needs part 1.
//! Unreadable folders/files are skipped silently, never fatal.

mod gguf;

pub use gguf::has_chat_template;

use regex::Regex;
use serde::Serialize;
use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::LazyLock;
use walkdir::WalkDir;

const MAX_DEPTH: usize = 8;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelFile {
    pub path: String,
    pub file_name: String,
    /// File name without extension, quant and split suffix.
    pub name: String,
    pub quant: Option<String>,
    pub size_bytes: u64,
    /// Embedded chat template: Some(true/false), or None if the header couldn't be read.
    pub chat_template: Option<bool>,
    /// `mmproj*.gguf` files in the same folder (vision projectors this model may pair with).
    pub mmproj_candidates: Vec<String>,
    /// Which configured model folder it was found under.
    pub dir: String,
}

static QUANT_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)(?:^|[-._])((?:UD-)?(?:I?Q\d(?:_[A-Z0-9]+)*|BF16|F16|F32|MXFP4(?:_MOE)?))(?:$|[-._])",
    )
    .expect("valid quant regex")
});

static SPLIT_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)-(\d{5})-of-(\d{5})$").expect("valid split regex"));

pub fn scan(dirs: &[String]) -> Vec<ModelFile> {
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    // folder -> mmproj files in it
    let mut mmprojs: HashMap<std::path::PathBuf, Vec<String>> = HashMap::new();

    for dir in dirs {
        let walker = WalkDir::new(dir).follow_links(true).max_depth(MAX_DEPTH);
        for entry in walker.into_iter().filter_map(Result::ok) {
            if !entry.file_type().is_file() {
                continue;
            }
            let path = entry.path();
            if is_mmproj(path) {
                if let Some(parent) = path.parent() {
                    let list = mmprojs.entry(parent.to_path_buf()).or_default();
                    let p = path.to_string_lossy().into_owned();
                    if !list.contains(&p) {
                        list.push(p);
                    }
                }
                continue;
            }
            let Some(model) = to_model(path, dir) else {
                continue;
            };
            if seen.insert(model.path.clone()) {
                out.push(model);
            }
        }
    }

    for m in &mut out {
        if let Some(parent) = Path::new(&m.path).parent()
            && let Some(list) = mmprojs.get(parent)
        {
            m.mmproj_candidates = list.clone();
            m.mmproj_candidates.sort();
        }
    }
    out.sort_by_key(|m| m.name.to_lowercase());
    out
}

fn is_mmproj(path: &Path) -> bool {
    path.extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("gguf"))
        && path
            .file_name()
            .is_some_and(|n| n.to_string_lossy().to_lowercase().contains("mmproj"))
}

fn to_model(path: &Path, dir: &str) -> Option<ModelFile> {
    let is_gguf = path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("gguf"));
    if !is_gguf {
        return None;
    }

    let file_name = path.file_name()?.to_string_lossy().into_owned();
    if file_name.to_lowercase().contains("mmproj") {
        return None;
    }

    let mut stem = path.file_stem()?.to_string_lossy().into_owned();
    if let Some(caps) = SPLIT_RE.captures(&stem) {
        if &caps[1] != "00001" {
            return None;
        }
        stem.truncate(caps.get(0).map_or(stem.len(), |m| m.start()));
    }

    let quant = parse_quant(&stem);
    let name = display_name(&stem, quant.as_deref());
    let size_bytes = path.metadata().map(|m| m.len()).unwrap_or(0);

    Some(ModelFile {
        path: path.to_string_lossy().into_owned(),
        file_name,
        name,
        quant,
        size_bytes,
        chat_template: gguf::has_chat_template(path),
        mmproj_candidates: Vec::new(),
        dir: dir.to_string(),
    })
}

fn parse_quant(stem: &str) -> Option<String> {
    QUANT_RE
        .captures_iter(stem)
        .last()
        .map(|c| c[1].to_uppercase())
}

fn display_name(stem: &str, quant: Option<&str>) -> String {
    let mut name = stem.to_string();
    if let Some(q) = quant
        && let Some(pos) = name.to_uppercase().rfind(q)
    {
        name.replace_range(pos..pos + q.len(), "");
    }
    let trimmed = name.trim_matches(|c| c == '-' || c == '.' || c == '_' || c == ' ');
    if trimmed.is_empty() {
        stem.to_string()
    } else {
        trimmed.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn quant_parsing() {
        let cases = [
            ("gemma-4-E2B.Q4_K_S", Some("Q4_K_S")),
            ("gemma-4-12b-it-UD-Q6_K_XL", Some("UD-Q6_K_XL")),
            ("Phi-4-mini-instruct-Q4_K_M", Some("Q4_K_M")),
            ("Qwen3.5-4B-thing.i1.Q6_K", Some("Q6_K")),
            ("Qwen3.5-2B-Q4_0", Some("Q4_0")),
            ("model-IQ4_XS", Some("IQ4_XS")),
            ("model-bf16", Some("BF16")),
            ("Qwen3-8B", None),
        ];
        for (stem, want) in cases {
            assert_eq!(parse_quant(stem).as_deref(), want, "{stem}");
        }
    }

    #[test]
    fn display_names() {
        assert_eq!(
            display_name("gemma-4-E2B.Q4_K_S", Some("Q4_K_S")),
            "gemma-4-E2B"
        );
        assert_eq!(display_name("Qwen3-8B", None), "Qwen3-8B");
    }

    #[test]
    fn scan_skips_mmproj_split_parts_and_non_gguf() {
        let d = std::env::temp_dir().join("llamaserve-test-scan");
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(d.join("sub/deeper")).unwrap();
        fs::write(d.join("tmpl-Q4_0.gguf"), gguf::tests::fake_gguf(true)).unwrap();
        for f in [
            "a-Q4_K_M.gguf",
            "mmproj-BF16.gguf",
            "notes.txt",
            "sub/big-Q8_0-00001-of-00002.gguf",
            "sub/big-Q8_0-00002-of-00002.gguf",
            "sub/deeper/c.GGUF",
        ] {
            fs::write(d.join(f), b"x").unwrap();
        }
        let dir = d.to_string_lossy().into_owned();
        // same folder listed twice -> no duplicates
        let models = scan(&[dir.clone(), dir]);
        let names: Vec<_> = models.iter().map(|m| m.file_name.as_str()).collect();
        assert_eq!(models.len(), 4, "{names:?}");
        let tmpl = models
            .iter()
            .find(|m| m.file_name == "tmpl-Q4_0.gguf")
            .unwrap();
        assert_eq!(tmpl.chat_template, Some(true));
        let junk = models
            .iter()
            .find(|m| m.file_name == "a-Q4_K_M.gguf")
            .unwrap();
        assert_eq!(junk.chat_template, None);
        assert!(names.contains(&"big-Q8_0-00001-of-00002.gguf"));
        assert!(!names.iter().any(|n| n.contains("mmproj")));
        // a model in the root folder pairs with the root mmproj; one in sub/deeper doesn't
        let a = models
            .iter()
            .find(|m| m.file_name == "a-Q4_K_M.gguf")
            .unwrap();
        assert_eq!(a.mmproj_candidates.len(), 1);
        assert!(a.mmproj_candidates[0].ends_with("mmproj-BF16.gguf"));
        let c = models.iter().find(|m| m.file_name == "c.GGUF").unwrap();
        assert!(c.mmproj_candidates.is_empty());
    }

    #[test]
    fn missing_dir_is_empty_not_error() {
        assert!(scan(&["Z:\\nope".into()]).is_empty());
    }
}
