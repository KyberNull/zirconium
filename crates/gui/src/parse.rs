//! Lightweight frontend-only parsers for note inspection and reading preview.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Heading {
    pub level: u8,
    pub title: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MdBlock {
    Heading { level: u8, text: String },
    Paragraph(String),
    BulletItem(String),
    OrderedItem { number: String, text: String },
    Quote(String),
    CodeBlock(String),
    Divider,
}

#[must_use]
pub fn parse_headings(markdown: &str) -> Vec<Heading> {
    let mut headings = Vec::new();
    let mut in_code_block = false;

    for line in markdown.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") {
            in_code_block = !in_code_block;
            continue;
        }
        if in_code_block {
            continue;
        }

        let hashes = trimmed.bytes().take_while(|&b| b == b'#').count();
        if (1..=6).contains(&hashes) {
            let rest = &trimmed[hashes..];
            if let Some(stripped) = rest.strip_prefix(' ') {
                let title = stripped.trim();
                if !title.is_empty() {
                    headings.push(Heading {
                        level: hashes as u8,
                        title: title.to_string(),
                    });
                }
            }
        }
    }

    headings
}

#[must_use]
pub fn parse_wikilinks(markdown: &str) -> Vec<String> {
    let mut links = Vec::new();
    let mut rest = markdown;

    while let Some(start) = rest.find("[[") {
        let after_open = &rest[start + 2..];
        let Some(end) = after_open.find("]]") else {
            break;
        };
        let raw = &after_open[..end];
        let target = raw.split('|').next().unwrap_or(raw).trim();
        if !target.is_empty() && !links.iter().any(|existing| existing == target) {
            links.push(target.to_string());
        }
        rest = &after_open[end + 2..];
    }

    links
}

#[must_use]
pub fn parse_inline_tags(markdown: &str) -> Vec<(String, usize)> {
    let mut counts: Vec<(String, usize)> = Vec::new();
    let mut in_code_block = false;

    for line in markdown.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") {
            in_code_block = !in_code_block;
            continue;
        }
        if in_code_block {
            continue;
        }

        for token in line.split_whitespace() {
            let Some(after_hash) = token.strip_prefix('#') else {
                continue;
            };
            // Ignore markdown headings like "##"
            if after_hash.is_empty() || after_hash.starts_with('#') {
                continue;
            }
            let tag = after_hash.trim_end_matches([',', '.', ';', ':', ')', ']', '!', '?']);
            if tag.is_empty()
                || !tag
                    .chars()
                    .all(|c| c.is_alphanumeric() || matches!(c, '_' | '-' | '/'))
            {
                continue;
            }

            if let Some((_, count)) = counts.iter_mut().find(|(existing, _)| existing == tag) {
                *count += 1;
            } else {
                counts.push((tag.to_string(), 1));
            }
        }
    }

    counts.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    counts
}

#[must_use]
pub fn word_count(markdown: &str) -> usize {
    markdown.split_whitespace().count()
}

#[must_use]
pub fn parse_markdown_blocks(markdown: &str) -> Vec<MdBlock> {
    let mut blocks = Vec::new();
    let mut in_code = false;
    let mut code_lines = Vec::new();

    for line in markdown.lines() {
        let trimmed = line.trim_start();

        if trimmed.starts_with("```") {
            if in_code {
                blocks.push(MdBlock::CodeBlock(code_lines.join("\n")));
                code_lines.clear();
                in_code = false;
            } else {
                in_code = true;
            }
            continue;
        }

        if in_code {
            code_lines.push(line);
            continue;
        }

        if trimmed.is_empty() {
            continue;
        }

        if matches!(trimmed, "---" | "***" | "___") {
            blocks.push(MdBlock::Divider);
            continue;
        }

        let hashes = trimmed.bytes().take_while(|&b| b == b'#').count();
        if (1..=6).contains(&hashes)
            && let Some(rest) = trimmed[hashes..].strip_prefix(' ')
        {
            blocks.push(MdBlock::Heading {
                level: hashes as u8,
                text: rest.trim().to_string(),
            });
            continue;
        }

        if let Some(rest) = trimmed
            .strip_prefix("- ")
            .or_else(|| trimmed.strip_prefix("* "))
        {
            blocks.push(MdBlock::BulletItem(rest.to_string()));
            continue;
        }

        if let Some(rest) = trimmed.strip_prefix("> ") {
            blocks.push(MdBlock::Quote(rest.to_string()));
            continue;
        }

        if let Some((num, rest)) = trimmed.split_once(". ")
            && !num.is_empty()
            && num.bytes().all(|b| b.is_ascii_digit())
        {
            blocks.push(MdBlock::OrderedItem {
                number: num.to_string(),
                text: rest.to_string(),
            });
            continue;
        }

        blocks.push(MdBlock::Paragraph(trimmed.to_string()));
    }

    if in_code && !code_lines.is_empty() {
        blocks.push(MdBlock::CodeBlock(code_lines.join("\n")));
    }

    blocks
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_headings_ignoring_code_blocks() {
        let md = "# Title\n\n```\n# Not a heading\n```\n\n## Sub\n";
        let got = parse_headings(md);
        assert_eq!(
            got,
            vec![
                Heading {
                    level: 1,
                    title: "Title".into()
                },
                Heading {
                    level: 2,
                    title: "Sub".into()
                },
            ]
        );
    }

    #[test]
    fn parses_deduped_wikilinks_with_aliases() {
        let md = "See [[Note A]] and [[Note B|alias]] and [[Note A]].";
        assert_eq!(parse_wikilinks(md), vec!["Note A", "Note B"]);
    }

    #[test]
    fn parses_inline_tags_and_counts() {
        let md = "# Heading\n\nWorking on #ai/agent and #rust, more #ai/agent.";
        let got = parse_inline_tags(md);
        assert_eq!(got, vec![("ai/agent".into(), 2), ("rust".into(), 1)]);
    }

    #[test]
    fn parses_markdown_blocks_for_reading_view() {
        let md = "# Top\n- one\n1. first\n> quote\n```rs\nlet x = 1;\n```\n---";
        let blocks = parse_markdown_blocks(md);
        assert_eq!(blocks.len(), 6);
        assert!(matches!(blocks[0], MdBlock::Heading { level: 1, .. }));
        assert!(matches!(blocks[4], MdBlock::CodeBlock(_)));
        assert!(matches!(blocks[5], MdBlock::Divider));
    }
}
