//! Match documented calls to source.
//!
//! `agents-lint` checks that `docs/agents.md` exists and names the required
//! headings. This crate checks that a documented call exists in source.
//! A documented call absent from source refuses. A present call admits.
//!
//! ```
//! use call_card::check_calls;
//!
//! let docs = "## Call\n\n- `assemble(fragments)`\n\n## Success\n";
//! let source = "pub fn assemble(fragments: &[u8]) {}";
//! assert!(check_calls(docs, source).unwrap().admitted);
//! ```

#![forbid(unsafe_code)]

use std::fmt;
use std::fs;
use std::path::Path;

/// One documented call extracted from the Call section.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DocumentedCall {
    pub name: String,
}

/// Result of matching documented calls to source.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CardReport {
    pub admitted: bool,
    pub documented: Vec<DocumentedCall>,
    pub missing: Vec<String>,
}

/// Refusal from a call-card check.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CardError {
    MissingAgentsMd,
    MissingCallHeading,
    EmptyCallSection,
    Unreadable { path: String },
    DocumentedCallAbsent { names: Vec<String> },
}

impl fmt::Display for CardError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CardError::MissingAgentsMd => write!(f, "docs/agents.md is absent"),
            CardError::MissingCallHeading => write!(f, "docs/agents.md lacks heading Call"),
            CardError::EmptyCallSection => write!(f, "Call section names no call"),
            CardError::Unreadable { path } => write!(f, "unreadable {path}"),
            CardError::DocumentedCallAbsent { names } => {
                write!(
                    f,
                    "documented call absent from source: {}",
                    names.join(", ")
                )
            }
        }
    }
}

impl std::error::Error for CardError {}

fn heading_name(line: &str) -> Option<&str> {
    let trimmed = line.trim();
    let rest = trimmed.strip_prefix("## ")?;
    Some(rest.trim())
}

/// Extract the Call section body from `docs/agents.md` text.
pub fn call_section(agents_md: &str) -> Result<&str, CardError> {
    let mut start = None;
    let mut end = agents_md.len();
    let mut offset = 0usize;
    for line in agents_md.split_inclusive('\n') {
        if let Some(name) = heading_name(line) {
            if start.is_none() {
                if name == "Call" {
                    start = Some(offset + line.len());
                }
            } else {
                end = offset;
                break;
            }
        }
        offset += line.len();
    }
    let start = start.ok_or(CardError::MissingCallHeading)?;
    Ok(&agents_md[start..end])
}

fn is_ident_start(c: char) -> bool {
    c.is_ascii_alphabetic() || c == '_'
}

fn is_ident(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

fn push_name(names: &mut Vec<String>, raw: &str) {
    let mut name = raw.trim();
    if let Some((_, rest)) = name.rsplit_once("::") {
        name = rest;
    }
    if name.is_empty() || !name.chars().next().map(is_ident_start).unwrap_or(false) {
        return;
    }
    if !name.chars().all(is_ident) {
        return;
    }
    if matches!(
        name,
        "Call" | "Success" | "Failure" | "Invariants" | "true" | "false" | "Self"
    ) {
        return;
    }
    if !names.iter().any(|n| n == name) {
        names.push(name.to_string());
    }
}

/// Documented calls from a Call section.
///
/// A call is a backticked identifier followed by `(...)`, or an identifier
/// immediately followed by `(`.
pub fn documented_calls(call_body: &str) -> Vec<DocumentedCall> {
    let mut names = Vec::new();
    let bytes = call_body.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] == b'`' {
            if let Some(end) = call_body[i + 1..].find('`') {
                let inner = &call_body[i + 1..i + 1 + end];
                if inner.contains('(') {
                    let ident = inner.split('(').next().unwrap_or(inner).trim();
                    push_name(&mut names, ident);
                }
                i += end + 2;
                continue;
            }
        }
        i += 1;
    }

    let chars: Vec<char> = call_body.chars().collect();
    let mut j = 0usize;
    while j < chars.len() {
        if is_ident_start(chars[j]) {
            let start = j;
            j += 1;
            while j < chars.len() && is_ident(chars[j]) {
                j += 1;
            }
            if j < chars.len() && chars[j] == '(' {
                let ident: String = chars[start..j].iter().collect();
                push_name(&mut names, &ident);
            }
        } else {
            j += 1;
        }
    }

    names
        .into_iter()
        .map(|name| DocumentedCall { name })
        .collect()
}

fn source_has_fn(source: &str, name: &str) -> bool {
    let needle_fn = format!("fn {name}");
    let needle_enum = format!("enum {name}");
    let needle_struct = format!("struct {name}");
    let needle_trait = format!("trait {name}");
    let needle_type = format!("type {name}");
    let needle_const = format!("const {name}");
    for line in source.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("//") {
            continue;
        }
        if trimmed.contains(&needle_fn)
            || trimmed.contains(&needle_enum)
            || trimmed.contains(&needle_struct)
            || trimmed.contains(&needle_trait)
            || trimmed.contains(&needle_type)
            || trimmed.contains(&needle_const)
        {
            // Require a boundary after the name so `fn assemble` does not
            // match `fn assemble_lifted`.
            for prefix in [
                &needle_fn,
                &needle_enum,
                &needle_struct,
                &needle_trait,
                &needle_type,
                &needle_const,
            ] {
                if let Some(at) = trimmed.find(prefix.as_str()) {
                    let after = &trimmed[at + prefix.len()..];
                    let next = after.chars().next();
                    if next.map(|c| !is_ident(c)).unwrap_or(true) {
                        return true;
                    }
                }
            }
        }
    }
    false
}

/// Match documented calls in `agents_md` to `source`.
///
/// Admits only when every documented call exists in source. A documented
/// call absent from source refuses.
pub fn check_calls(agents_md: &str, source: &str) -> Result<CardReport, CardError> {
    let body = call_section(agents_md)?;
    let documented = documented_calls(body);
    if documented.is_empty() {
        return Err(CardError::EmptyCallSection);
    }
    let mut missing = Vec::new();
    for call in &documented {
        if !source_has_fn(source, &call.name) {
            missing.push(call.name.clone());
        }
    }
    if !missing.is_empty() {
        return Err(CardError::DocumentedCallAbsent { names: missing });
    }
    Ok(CardReport {
        admitted: true,
        documented,
        missing: Vec::new(),
    })
}

fn read_to_string(path: &Path) -> Result<String, CardError> {
    fs::read_to_string(path).map_err(|_| CardError::Unreadable {
        path: path.display().to_string(),
    })
}

fn collect_rust_source(dir: &Path) -> Result<String, CardError> {
    let mut out = String::new();
    let src = dir.join("src");
    if !src.is_dir() {
        return Err(CardError::Unreadable {
            path: src.display().to_string(),
        });
    }
    let mut stack = vec![src];
    while let Some(path) = stack.pop() {
        let entries = fs::read_dir(&path).map_err(|_| CardError::Unreadable {
            path: path.display().to_string(),
        })?;
        for entry in entries {
            let entry = entry.map_err(|_| CardError::Unreadable {
                path: path.display().to_string(),
            })?;
            let p = entry.path();
            if p.is_dir() {
                stack.push(p);
            } else if p.extension().and_then(|e| e.to_str()) == Some("rs") {
                out.push_str(&read_to_string(&p)?);
                out.push('\n');
            }
        }
    }
    Ok(out)
}

/// Check one crate directory: documented calls in `docs/agents.md` must
/// exist in `src`.
pub fn check_dir(path: impl AsRef<Path>) -> Result<CardReport, CardError> {
    let dir = path.as_ref();
    let agents = dir.join("docs/agents.md");
    if !agents.is_file() {
        return Err(CardError::MissingAgentsMd);
    }
    let agents_md = read_to_string(&agents)?;
    let source = collect_rust_source(dir)?;
    check_calls(&agents_md, &source)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn present_call_admits() {
        let docs = "## Call\n\n- `assemble(fragments)`\n\n## Success\n\nok\n";
        let source = "pub fn assemble(fragments: &[u8]) -> usize { fragments.len() }\n";
        let report = check_calls(docs, source).unwrap();
        assert!(report.admitted);
        assert_eq!(report.documented[0].name, "assemble");
    }

    #[test]
    fn documented_call_absent_from_source_refuses() {
        let docs = "## Call\n\n- `missing_call(x)`\n\n## Success\n\nok\n";
        let source = "pub fn assemble(fragments: &[u8]) {}\n";
        let err = check_calls(docs, source).unwrap_err();
        assert_eq!(
            err,
            CardError::DocumentedCallAbsent {
                names: vec!["missing_call".into()]
            }
        );
    }

    #[test]
    fn assemble_does_not_match_assemble_lifted() {
        let docs = "## Call\n\n- `assemble(fragments)`\n\n## Success\n";
        let source = "pub fn assemble_lifted(x: u8) {}\n";
        assert!(check_calls(docs, source).is_err());
    }

    #[test]
    fn missing_call_heading_refuses() {
        let docs = "## Success\n\nok\n";
        assert_eq!(
            call_section(docs).unwrap_err(),
            CardError::MissingCallHeading
        );
    }

    #[test]
    fn empty_call_section_refuses() {
        let docs = "## Call\n\nNo names here.\n\n## Success\n";
        assert_eq!(
            check_calls(docs, "fn foo() {}").unwrap_err(),
            CardError::EmptyCallSection
        );
    }
}
