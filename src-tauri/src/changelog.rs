use crate::error::AppError;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

const MAX_CHANGELOG_READ_BYTES: u64 = 512 * 1024;
const MAX_ITEMS: usize = 80;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChangelogEntry {
    pub kind: String, // "subheading" | "bullet" | "text"
    pub text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChangelogPreview {
    pub source_label: String,
    pub section_title: String,
    pub entries: Vec<ChangelogEntry>,
    pub truncated: bool,
}

pub fn read_dev_changelog(repo_path: &Path) -> Result<Option<ChangelogPreview>, AppError> {
    let changelog_path = repo_path.join("CHANGELOG.md");
    if !changelog_path.is_file() {
        return Ok(None);
    }

    let meta = fs::metadata(&changelog_path)
        .map_err(|err| AppError::io("Nepodařilo se zjistit velikost CHANGELOG.md.", err))?;
    if meta.len() > MAX_CHANGELOG_READ_BYTES {
        let content = read_bounded_utf8(&changelog_path, MAX_CHANGELOG_READ_BYTES as usize)?;
        return Ok(Some(parse_first_section(
            content.trim_start_matches('\u{FEFF}'),
            "CHANGELOG.md (dev repozitář)",
            true,
        )));
    }

    let bytes = fs::read(&changelog_path)
        .map_err(|err| AppError::io("Nepodařilo se přečíst CHANGELOG.md.", err))?;
    let content = String::from_utf8_lossy(&bytes);
    Ok(Some(parse_first_section(
        content.trim_start_matches('\u{FEFF}'),
        "CHANGELOG.md (dev repozitář)",
        false,
    )))
}

pub fn preview_release_notes(tag: &str, body: &str) -> ChangelogPreview {
    parse_markdown_plain_lines(
        body,
        format!("GitHub Release {tag}"),
        format!("Poznámky k vydání {tag}"),
        false,
    )
}

fn read_bounded_utf8(path: &Path, limit: usize) -> Result<String, AppError> {
    use std::io::Read;
    let file = fs::File::open(path)
        .map_err(|err| AppError::io("Nepodařilo se otevřít CHANGELOG.md.", err))?;
    let mut buf = Vec::with_capacity(limit.min(65536));
    file.take(limit as u64)
        .read_to_end(&mut buf)
        .map_err(|err| AppError::io("Nepodařilo se přečíst začátek CHANGELOG.md.", err))?;
    Ok(String::from_utf8_lossy(&buf).into_owned())
}

fn parse_first_section(raw: &str, source_label: &str, pre_truncated: bool) -> ChangelogPreview {
    let mut section_title = "Nejnovější změny".to_string();
    let mut section_lines: Vec<&str> = Vec::new();
    let mut in_first_section = false;
    let mut truncated = pre_truncated;

    for line in raw.lines() {
        let trimmed = line.trim();
        if let Some(heading) = trimmed.strip_prefix("## ") {
            if in_first_section {
                truncated = true;
                break;
            }
            in_first_section = true;
            section_title = strip_markdown_syntax(heading);
            continue;
        }
        if in_first_section {
            section_lines.push(line);
        }
    }

    if !in_first_section {
        return parse_markdown_plain_lines(
            raw,
            source_label.to_string(),
            section_title,
            truncated,
        );
    }

    let joined = section_lines.join("\n");
    parse_markdown_plain_lines(&joined, source_label.to_string(), section_title, truncated)
}

fn parse_markdown_plain_lines(
    raw: &str,
    source_label: String,
    section_title: String,
    already_truncated: bool,
) -> ChangelogPreview {
    let mut entries: Vec<ChangelogEntry> = Vec::new();
    let mut truncated = already_truncated;

    for raw_line in raw.lines() {
        let trimmed = raw_line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if entries.len() >= MAX_ITEMS {
            truncated = true;
            break;
        }

        if let Some(sub) = trimmed
            .strip_prefix("### ")
            .or_else(|| trimmed.strip_prefix("## "))
        {
            entries.push(ChangelogEntry {
                kind: "subheading".to_string(),
                text: strip_markdown_syntax(sub),
            });
        } else if let Some(bullet) = trimmed
            .strip_prefix("- ")
            .or_else(|| trimmed.strip_prefix("* "))
        {
            entries.push(ChangelogEntry {
                kind: "bullet".to_string(),
                text: strip_markdown_syntax(bullet),
            });
        } else {
            entries.push(ChangelogEntry {
                kind: "text".to_string(),
                text: strip_markdown_syntax(trimmed),
            });
        }
    }

    ChangelogPreview {
        source_label,
        section_title,
        entries,
        truncated,
    }
}

/// Converts markdown formatting into safe plain text with zero HTML interpretation.
pub fn strip_markdown_syntax(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let chars: Vec<char> = input.chars().collect();
    let mut i = 0;

    while i < chars.len() {
        if chars[i] == '[' {
            if let Some(close_bracket) = chars[i + 1..].iter().position(|&c| c == ']') {
                let text_end = i + 1 + close_bracket;
                if text_end + 1 < chars.len() && chars[text_end + 1] == '(' {
                    if let Some(close_paren) = chars[text_end + 2..].iter().position(|&c| c == ')') {
                        for &ch in &chars[i + 1..text_end] {
                            if ch != '`' && ch != '*' {
                                out.push(ch);
                            }
                        }
                        i = text_end + 2 + close_paren + 1;
                        continue;
                    }
                }
            }
        }

        let ch = chars[i];
        if ch != '`' {
            out.push(ch);
        }
        i += 1;
    }

    out.replace("**", "").trim().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_only_first_changelog_section_as_plain_text() {
        let md = "## Unreleased — v0.20.0\n\nSee [plan](docs/PLAN.md).\n\n### Added\n- **Trains** and `stations`\n\n## v0.19.0\n- Older item\n";
        let preview = parse_first_section(md, "CHANGELOG.md", false);
        assert_eq!(preview.section_title, "Unreleased — v0.20.0");
        assert!(preview.truncated);
        assert!(preview.entries.iter().any(|e| e.text == "See plan."));
        assert!(preview
            .entries
            .iter()
            .any(|e| e.kind == "bullet" && e.text == "Trains and stations"));
        assert!(!preview.entries.iter().any(|e| e.text.contains("Older item")));
    }
}
