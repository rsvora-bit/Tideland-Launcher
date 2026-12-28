use crate::error::AppError;
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::Read;
use std::path::Path;
use url::Url;

const MAX_CHANGELOG_READ_BYTES: u64 = 512 * 1024;
const MAX_SECTIONS: usize = 8;
const MAX_ITEMS_PER_SECTION: usize = 90;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum ChangelogCategory {
    Added,
    Fixed,
    Changed,
    Perf,
    Other,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum InlineToken {
    Text { text: String },
    Bold { text: String },
    Code { text: String },
    Link { text: String, url: String },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChangelogItem {
    pub category: ChangelogCategory,
    pub tokens: Vec<InlineToken>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChangelogSection {
    pub title: String,
    pub date: Option<String>,
    pub items: Vec<ChangelogItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StructuredChangelog {
    pub source_label: String,
    pub sections: Vec<ChangelogSection>,
    pub truncated: bool,
}

pub fn read_dev_changelog(repo_path: &Path) -> Result<Option<StructuredChangelog>, AppError> {
    let changelog_path = repo_path.join("CHANGELOG.md");
    if !changelog_path.is_file() {
        return Ok(None);
    }
    read_changelog_file(&changelog_path, "CHANGELOG.md (dev repozitář)")
}

pub fn read_changelog_file(
    changelog_path: &Path,
    source_label: &str,
) -> Result<Option<StructuredChangelog>, AppError> {
    if !changelog_path.is_file() {
        return Ok(None);
    }

    let meta = fs::metadata(changelog_path)
        .map_err(|err| AppError::io("Nepodařilo se zjistit velikost CHANGELOG.md.", err))?;
    if meta.len() > MAX_CHANGELOG_READ_BYTES {
        let content = read_bounded_utf8_safe(changelog_path, MAX_CHANGELOG_READ_BYTES as usize)?;
        return Ok(Some(parse_markdown_sections(
            content.trim_start_matches('\u{FEFF}'),
            source_label,
            true,
        )));
    }

    let bytes = fs::read(changelog_path)
        .map_err(|err| AppError::io("Nepodařilo se přečíst CHANGELOG.md.", err))?;
    let content = String::from_utf8_lossy(&bytes);
    Ok(Some(parse_markdown_sections(
        content.trim_start_matches('\u{FEFF}'),
        source_label,
        false,
    )))
}

pub fn parse_changelog_text(raw: &str, source_label: &str) -> StructuredChangelog {
    parse_markdown_sections(raw.trim_start_matches('\u{FEFF}'), source_label, false)
}

pub fn preview_release_notes(tag: &str, body: &str) -> StructuredChangelog {
    let clean = body.trim_start_matches('\u{FEFF}');
    let mut parsed = parse_markdown_sections(clean, &format!("GitHub Release {tag}"), false);
    if parsed.sections.len() == 1 && parsed.sections[0].title == "Přehled změn" {
        parsed.sections[0].title = format!("Vydání {tag}");
    }
    parsed
}

pub(crate) fn read_bounded_utf8_safe(path: &Path, limit: usize) -> Result<String, AppError> {
    let file = fs::File::open(path)
        .map_err(|err| AppError::io("Nepodařilo se otevřít CHANGELOG.md.", err))?;
    let mut buf = Vec::with_capacity(limit.min(65_536));
    file.take(limit as u64)
        .read_to_end(&mut buf)
        .map_err(|err| AppError::io("Nepodařilo se přečíst začátek CHANGELOG.md.", err))?;

    // Trim trailing partial UTF-8 sequence when truncated mid-character.
    while !buf.is_empty() && std::str::from_utf8(&buf).is_err() && buf.len() > limit.saturating_sub(4) {
        buf.pop();
    }
    Ok(String::from_utf8_lossy(&buf).into_owned())
}

pub fn parse_markdown_sections(
    raw: &str,
    source_label: &str,
    pre_truncated: bool,
) -> StructuredChangelog {
    let mut sections: Vec<ChangelogSection> = Vec::new();
    let mut current_section: Option<ChangelogSection> = None;
    let mut current_category = ChangelogCategory::Other;
    let mut truncated = pre_truncated;

    for raw_line in raw.lines() {
        let mut trimmed = raw_line.trim();
        if let Some(quoted) = trimmed.strip_prefix("> ") {
            trimmed = quoted.trim();
        } else if trimmed == ">" {
            continue;
        }
        if trimmed.is_empty()
            || trimmed == "---"
            || trimmed == "***"
            || trimmed == "___"
            || matches!(
                trimmed,
                "[!NOTE]" | "[!TIP]" | "[!IMPORTANT]" | "[!WARNING]" | "[!CAUTION]"
            )
        {
            continue;
        }

        if let Some(heading) = trimmed.strip_prefix("## ") {
            if let Some(sec) = current_section.take() {
                sections.push(sec);
                if sections.len() >= MAX_SECTIONS {
                    truncated = true;
                    break;
                }
            }
            let (title, date) = split_heading_and_date(heading);
            current_section = Some(ChangelogSection {
                title,
                date,
                items: Vec::new(),
            });
            current_category = ChangelogCategory::Other;
            continue;
        }

        // Handle top-level `# Heading` if file has no `##` headings yet.
        if trimmed.starts_with("# ") && current_section.is_none() && sections.is_empty() {
            continue;
        }

        let section = current_section.get_or_insert_with(|| ChangelogSection {
            title: "Přehled změn".to_string(),
            date: None,
            items: Vec::new(),
        });

        if let Some(sub) = trimmed.strip_prefix("### ") {
            current_category = classify_category(sub);
            continue;
        }

        if section.items.len() >= MAX_ITEMS_PER_SECTION {
            truncated = true;
            continue;
        }

        if let Some(bullet) = trimmed
            .strip_prefix("- ")
            .or_else(|| trimmed.strip_prefix("* "))
        {
            let category = refine_item_category(current_category, bullet);
            let tokens = tokenize_inline(bullet);
            if !tokens.is_empty() {
                section.items.push(ChangelogItem { category, tokens });
            }
        } else {
            let tokens = tokenize_inline(trimmed);
            if !tokens.is_empty() {
                section.items.push(ChangelogItem {
                    category: current_category,
                    tokens,
                });
            }
        }
    }

    if let Some(sec) = current_section.take() {
        if sections.len() < MAX_SECTIONS {
            sections.push(sec);
        } else {
            truncated = true;
        }
    }

    // Remove completely empty sections unless it's the only one
    if sections.len() > 1 {
        sections.retain(|s| !s.items.is_empty());
    }

    StructuredChangelog {
        source_label: source_label.to_string(),
        sections,
        truncated,
    }
}

fn split_heading_and_date(heading: &str) -> (String, Option<String>) {
    let clean = strip_plain(heading);
    if let Some(start) = clean.rfind('(') {
        if let Some(end_rel) = clean[start + 1..].find(')') {
            let candidate = clean[start + 1..start + 1 + end_rel].trim();
            if is_iso_date_like(candidate) {
                let date_str = candidate.to_string();
                let title = clean[..start].trim().trim_end_matches('—').trim().to_string();
                return (
                    if title.is_empty() { clean } else { title },
                    Some(date_str),
                );
            }
        }
    }
    (clean, None)
}

fn is_iso_date_like(s: &str) -> bool {
    let bytes = s.as_bytes();
    bytes.len() == 10
        && bytes[0..4].iter().all(u8::is_ascii_digit)
        && bytes[4] == b'-'
        && bytes[5..7].iter().all(u8::is_ascii_digit)
        && bytes[7] == b'-'
        && bytes[8..10].iter().all(u8::is_ascii_digit)
}

fn classify_category(sub: &str) -> ChangelogCategory {
    let lower = sub.trim().to_ascii_lowercase();
    if lower.contains("add") || lower.contains("přid") || lower.contains("nov") {
        ChangelogCategory::Added
    } else if lower.contains("fix") || lower.contains("oprav") {
        ChangelogCategory::Fixed
    } else if lower.contains("perf") || lower.contains("výkon") || lower.contains("optimal") {
        ChangelogCategory::Perf
    } else if lower.contains("chang") || lower.contains("změn") || lower.contains("upr") {
        ChangelogCategory::Changed
    } else {
        ChangelogCategory::Other
    }
}

fn refine_item_category(base: ChangelogCategory, text: &str) -> ChangelogCategory {
    if base == ChangelogCategory::Changed || base == ChangelogCategory::Other {
        let lower = text.to_ascii_lowercase();
        if lower.contains("draw call")
            || lower.contains("fps")
            || lower.contains("frame time")
            || lower.contains("faster")
            || lower.contains("ms ")
            || lower.contains("sooner")
        {
            return ChangelogCategory::Perf;
        }
    }
    base
}

pub(crate) fn is_allowed_tideland_github_url(raw_url: &str) -> bool {
    let Ok(parsed) = Url::parse(raw_url.trim()) else {
        return false;
    };
    if parsed.scheme() != "https"
        || parsed.host_str() != Some("github.com")
        || !parsed.username().is_empty()
        || parsed.password().is_some()
    {
        return false;
    }

    let path = parsed.path();
    let matches_repo = |prefix: &str| {
        path == prefix
            || path
                .strip_prefix(prefix)
                .is_some_and(|rest| rest.starts_with('/'))
    };

    matches_repo("/rsvora-bit/Tideland") || matches_repo("/rsvora-bit/Tideland-Launcher")
}

pub fn is_allowed_tideland_link(raw_url: &str) -> bool {
    is_allowed_tideland_github_url(raw_url)
}

pub fn tokenize_inline(input: &str) -> Vec<InlineToken> {
    let mut tokens: Vec<InlineToken> = Vec::new();
    let mut buf = String::new();
    let chars: Vec<char> = input.chars().collect();
    let mut i = 0;

    let flush_text = |buf: &mut String, tokens: &mut Vec<InlineToken>| {
        if !buf.is_empty() {
            tokens.push(InlineToken::Text {
                text: std::mem::take(buf),
            });
        }
    };

    while i < chars.len() {
        // Inline code: `...`
        if chars[i] == '`' {
            if let Some(end_rel) = chars[i + 1..].iter().position(|&c| c == '`') {
                let code_text: String = chars[i + 1..i + 1 + end_rel].iter().collect();
                if !code_text.is_empty() {
                    flush_text(&mut buf, &mut tokens);
                    tokens.push(InlineToken::Code { text: code_text });
                    i = i + 1 + end_rel + 1;
                    continue;
                }
            }
        }

        // Bold: **...**
        if i + 1 < chars.len() && chars[i] == '*' && chars[i + 1] == '*' {
            if let Some(end_rel) = chars[i + 2..]
                .windows(2)
                .position(|w| w[0] == '*' && w[1] == '*')
            {
                let bold_text: String = chars[i + 2..i + 2 + end_rel].iter().collect();
                if !bold_text.is_empty() {
                    flush_text(&mut buf, &mut tokens);
                    tokens.push(InlineToken::Bold { text: bold_text });
                    i = i + 2 + end_rel + 2;
                    continue;
                }
            }
        }

        // Markdown link: [label](url)
        if chars[i] == '[' {
            if let Some(close_bracket_rel) = chars[i + 1..].iter().position(|&c| c == ']') {
                let label_end = i + 1 + close_bracket_rel;
                if label_end + 1 < chars.len() && chars[label_end + 1] == '(' {
                    if let Some(close_paren_rel) =
                        chars[label_end + 2..].iter().position(|&c| c == ')')
                    {
                        let label: String = chars[i + 1..label_end].iter().collect();
                        let url_str: String =
                            chars[label_end + 2..label_end + 2 + close_paren_rel]
                                .iter()
                                .collect();
                        flush_text(&mut buf, &mut tokens);
                        if is_allowed_tideland_link(&url_str) {
                            tokens.push(InlineToken::Link {
                                text: label,
                                url: url_str.trim().to_string(),
                            });
                        } else {
                            tokens.push(InlineToken::Text { text: label });
                        }
                        i = label_end + 2 + close_paren_rel + 1;
                        continue;
                    }
                }
            }
        }

        buf.push(chars[i]);
        i += 1;
    }

    flush_text(&mut buf, &mut tokens);
    tokens
}

fn strip_plain(input: &str) -> String {
    tokenize_inline(input)
        .into_iter()
        .map(|tok| match tok {
            InlineToken::Text { text }
            | InlineToken::Bold { text }
            | InlineToken::Code { text }
            | InlineToken::Link { text, .. } => text,
        })
        .collect::<String>()
        .trim()
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_multiple_sections_categories_and_inline_tokens() {
        let md = "## v0.21.0 — Survival 2 (2026-12-28)\n\
            ### Added\n\
            - Added **Oil Rig** with `?world=12` and [release](https://github.com/rsvora-bit/Tideland/releases/tag/v0.20.0)\n\
            - Unsafe [link](https://evil.example.com/phish) or [js](javascript:alert(1))\n\
            ### Fixed\n\
            - Fixed terrain seam\n\
            ### Changed\n\
            - Reduced draw call count by 50% (10.3 ms faster)\n\n\
            ## v0.20.0 — World Overhaul (2026-12-27)\n\
            ### Added\n\
            - Trains and stations\n";

        let parsed = parse_markdown_sections(md, "CHANGELOG.md", false);
        assert_eq!(parsed.sections.len(), 2);
        assert_eq!(parsed.sections[0].title, "v0.21.0 — Survival 2");
        assert_eq!(parsed.sections[0].date.as_deref(), Some("2026-12-28"));

        let first_item = &parsed.sections[0].items[0];
        assert_eq!(first_item.category, ChangelogCategory::Added);
        assert!(first_item
            .tokens
            .iter()
            .any(|t| matches!(t, InlineToken::Bold { text } if text == "Oil Rig")));
        assert!(first_item
            .tokens
            .iter()
            .any(|t| matches!(t, InlineToken::Code { text } if text == "?world=12")));
        assert!(first_item.tokens.iter().any(|t| matches!(
            t,
            InlineToken::Link { text, url }
            if text == "release" && url == "https://github.com/rsvora-bit/Tideland/releases/tag/v0.20.0"
        )));

        let second_item = &parsed.sections[0].items[1];
        assert!(!second_item
            .tokens
            .iter()
            .any(|t| matches!(t, InlineToken::Link { .. })));

        assert_eq!(parsed.sections[0].items[2].category, ChangelogCategory::Fixed);
        assert_eq!(parsed.sections[0].items[3].category, ChangelogCategory::Perf);
        assert_eq!(parsed.sections[1].title, "v0.20.0 — World Overhaul");
    }

    #[test]
    fn validates_github_repo_links_strictly() {
        assert!(is_allowed_tideland_github_url(
            "https://github.com/rsvora-bit/Tideland"
        ));
        assert!(is_allowed_tideland_github_url(
            "https://github.com/rsvora-bit/Tideland/releases/tag/v0.20.0"
        ));
        assert!(is_allowed_tideland_github_url(
            "https://github.com/rsvora-bit/Tideland-Launcher"
        ));
        assert!(is_allowed_tideland_github_url(
            "https://github.com/rsvora-bit/Tideland-Launcher/releases/latest"
        ));

        assert!(!is_allowed_tideland_github_url(
            "https://github.com/rsvora-bit/TidelandEvil"
        ));
        assert!(!is_allowed_tideland_github_url(
            "https://github.com/rsvora-bit/TidelandEvil/releases"
        ));
        assert!(!is_allowed_tideland_github_url(
            "https://user:pass@github.com/rsvora-bit/Tideland"
        ));
        assert!(!is_allowed_tideland_github_url(
            "http://github.com/rsvora-bit/Tideland"
        ));
    }
}
