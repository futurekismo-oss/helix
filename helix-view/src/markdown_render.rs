//! Render-only markdown adornments ("Vista"): heading icons and bars,
//! list and task icons, blockquote bars, callouts, inline code ticks and
//! fenced code labels. Spans are computed from the raw text with a line
//! parser that tracks fenced code blocks, so they are available before
//! tree-sitter finishes and are cheap to unit test. Applying them never
//! modifies the buffer; `View::text_annotations` turns conceal spans
//! into concealed ranges plus owned inline annotations.

use helix_core::unicode::width::UnicodeWidthStr;
use helix_core::RopeSlice;
use std::ops::Range;

/// Hide `range` and show `replacement` in its place. The replacement is
/// inserted as an inline annotation at `range.start`, so its width does
/// not need to match the concealed width. Following text shifts to sit
/// right after the replacement.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConcealSpan {
    pub range: Range<usize>,
    pub replacement: String,
    pub scope: Option<&'static str>,
}

/// Insert `text` before `char_idx` without hiding anything. Used for
/// table cell padding.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PaddingSpan {
    pub char_idx: usize,
    pub text: String,
}

/// Paint a background across the full width of the lines in `range`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LineBarSpan {
    pub range: Range<usize>,
    pub kind: BarKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BarKind {
    Heading(u8),
    CodeBlock,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MarkdownRenderSpans {
    pub conceals: Vec<ConcealSpan>,
    pub padding: Vec<PaddingSpan>,
    pub bars: Vec<LineBarSpan>,
}

impl MarkdownRenderSpans {
    pub fn is_empty(&self) -> bool {
        self.conceals.is_empty() && self.padding.is_empty() && self.bars.is_empty()
    }
}

fn heading_scope(level: u8) -> &'static str {
    match level {
        1 => "markup.heading.1",
        2 => "markup.heading.2",
        3 => "markup.heading.3",
        4 => "markup.heading.4",
        5 => "markup.heading.5",
        _ => "markup.heading.6",
    }
}

/// Icon plus a single trailing space when the concealed markup ended
/// with whitespace, so following text shifts left to sit right after
/// the icon instead of keeping the full marker width.
fn icon_text(glyph: &str, had_space: bool) -> String {
    if had_space {
        format!("{glyph} ")
    } else {
        glyph.to_string()
    }
}

fn callout(kind: &str) -> (String, String, &'static str) {
    // (icon, default title, scope)
    let (icon, title, scope): (&str, &str, &'static str) = match kind {
        "note" => ("ⓘ", "Note", "markup.quote.callout.note"),
        "abstract" | "summary" | "tldr" => ("☰", "Abstract", "markup.quote.callout.abstract"),
        "info" => ("ⓘ", "Info", "markup.quote.callout.info"),
        "todo" => ("◔", "Todo", "markup.quote.callout.todo"),
        "tip" | "hint" => ("✦", "Tip", "markup.quote.callout.tip"),
        "important" => ("❗", "Important", "markup.quote.callout.important"),
        "success" | "check" | "done" => ("✓", "Success", "markup.quote.callout.success"),
        "question" | "help" | "faq" => ("?", "Question", "markup.quote.callout.question"),
        "warning" => ("⚠", "Warning", "markup.quote.callout.warning"),
        "caution" => ("⚠", "Caution", "markup.quote.callout.caution"),
        "danger" | "error" => ("✕", "Danger", "markup.quote.callout.danger"),
        "failure" | "fail" | "missing" => ("✕", "Failure", "markup.quote.callout.failure"),
        "bug" => ("✗", "Bug", "markup.quote.callout.bug"),
        "example" => ("☰", "Example", "markup.quote.callout.example"),
        "quote" | "cite" => ("❝", "Quote", "markup.quote.callout.quote"),
        _ => {
            let mut title = kind.to_string();
            if let Some(first) = title.get_mut(0..1) {
                first.make_ascii_uppercase();
            }
            return ("ⓘ".to_string(), title, "markup.quote.callout");
        }
    };
    (icon.to_string(), title.to_string(), scope)
}

fn fence_icon(label: &str) -> String {
    let fake = format!("file.{label}");
    let icon = crate::icons::ICONS
        .load()
        .fs()
        .file()
        .and_then(|file| file.get_by_extension(std::path::Path::new(&fake)));
    if let Some(icon) = icon {
        let glyph = icon.glyph();
        let glyph = glyph.trim();
        if !glyph.is_empty() && !glyph.contains(' ') {
            return glyph.to_string();
        }
    }
    match label {
        "scheme" | "racket" => "λ".to_string(),
        _ => "◆".to_string(),
    }
}

struct LineInfo {
    start: usize,
    chars: Vec<char>,
}

impl LineInfo {
    fn abs(&self, rel: usize) -> usize {
        self.start + rel
    }
    fn end(&self) -> usize {
        self.start + self.chars.len()
    }
}

/// Leading indent as (char position, column width). Tab counts as 4.
fn indent(chars: &[char]) -> (usize, usize) {
    let mut pos = 0;
    let mut cols = 0;
    while pos < chars.len() {
        match chars[pos] {
            ' ' => {
                pos += 1;
                cols += 1;
            }
            '\t' => {
                pos += 1;
                cols += 4;
            }
            _ => break,
        }
    }
    (pos, cols)
}

fn skip_spaces(chars: &[char], mut pos: usize) -> usize {
    while pos < chars.len() && (chars[pos] == ' ' || chars[pos] == '\t') {
        pos += 1;
    }
    pos
}

fn run_len(chars: &[char], mut pos: usize, ch: char) -> usize {
    let start = pos;
    while pos < chars.len() && chars[pos] == ch {
        pos += 1;
    }
    pos - start
}

fn is_blank(chars: &[char]) -> bool {
    chars.iter().all(|c| *c == ' ' || *c == '\t')
}

/// Trimmed cell ranges (relative) of a table row. Leading and trailing
/// pipes do not produce cells.
fn split_cells(chars: &[char]) -> Vec<(usize, usize)> {
    let mut pipes = Vec::new();
    for (i, ch) in chars.iter().enumerate() {
        if *ch == '|' {
            pipes.push(i);
        }
    }
    if pipes.is_empty() {
        return Vec::new();
    }
    let mut segments: Vec<(usize, usize)> = Vec::new();
    let mut prev = 0;
    for pipe in &pipes {
        segments.push((prev, *pipe));
        prev = pipe + 1;
    }
    segments.push((prev, chars.len()));

    let (_, first_cols) = indent(chars);
    let _ = first_cols;
    let first_content = skip_spaces(chars, 0);
    if first_content < chars.len() && chars[first_content] == '|' {
        segments.remove(0);
    }
    let mut last = chars.len();
    while last > 0 && (chars[last - 1] == ' ' || chars[last - 1] == '\t') {
        last -= 1;
    }
    if last > 0 && chars[last - 1] == '|' && segments.len() > 1 {
        segments.pop();
    }

    segments
        .into_iter()
        .map(|(s, e)| {
            let s = skip_spaces(chars, s).min(e);
            let mut e = e;
            while e > s && (chars[e - 1] == ' ' || chars[e - 1] == '\t') {
                e -= 1;
            }
            (s, e)
        })
        .collect()
}

fn is_delimiter_cell(chars: &[char]) -> bool {
    let mut dashes = 0;
    for (i, ch) in chars.iter().enumerate() {
        match ch {
            '-' => dashes += 1,
            ':' if i == 0 || i + 1 == chars.len() => {}
            _ => return false,
        }
    }
    dashes > 0
}

/// Conceal backtick runs of inline code spans inside `chars[seg]`.
fn scan_inline_code(
    chars: &[char],
    seg: Range<usize>,
    line_start: usize,
    out: &mut Vec<ConcealSpan>,
) {
    let mut i = seg.start;
    while i < seg.end {
        if chars[i] != '`' {
            i += 1;
            continue;
        }
        // Skip escaped backticks: odd number of backslashes before.
        let mut backslashes = 0;
        let mut j = i;
        while j > 0 && chars[j - 1] == '\\' {
            backslashes += 1;
            j -= 1;
        }
        let run = run_len(chars, i, '`');
        if backslashes % 2 == 1 {
            i += run;
            continue;
        }
        // Find a closing run of exactly the same length.
        let mut k = i + run;
        let mut close = None;
        while k < seg.end {
            if chars[k] == '`' {
                let len = run_len(chars, k, '`');
                if len == run {
                    close = Some(k);
                    break;
                }
                k += len;
            } else {
                k += 1;
            }
        }
        match close {
            Some(close) => {
                out.push(ConcealSpan {
                    range: line_start + i..line_start + i + run,
                    replacement: String::new(),
                    scope: None,
                });
                out.push(ConcealSpan {
                    range: line_start + close..line_start + close + run,
                    replacement: String::new(),
                    scope: None,
                });
                i = close + run;
            }
            None => i += run,
        }
    }
}

pub fn parse(text: RopeSlice) -> MarkdownRenderSpans {
    let mut spans = MarkdownRenderSpans::default();

    let mut lines: Vec<LineInfo> = Vec::new();
    for idx in 0..text.len_lines() {
        let start = text.line_to_char(idx);
        let raw: std::borrow::Cow<str> = text.line(idx).into();
        let mut chars: Vec<char> = raw.chars().collect();
        while matches!(chars.last(), Some('\n' | '\r')) {
            chars.pop();
        }
        lines.push(LineInfo { start, chars });
    }

    // (fence char, fence run length, first content line)
    let mut fence: Option<(char, usize, usize)> = None;
    let mut prev_para: Option<usize> = None;
    let mut prev_was_quote = false;

    let mut i = 0;
    while i < lines.len() {
        let line = &lines[i];
        let chars = &line.chars;

        if let Some((fch, flen, first_content)) = fence {
            let (ipos, icols) = indent(chars);
            let run = if icols <= 3 && ipos < chars.len() && chars[ipos] == fch {
                run_len(chars, ipos, fch)
            } else {
                0
            };
            if run >= flen && is_blank(&chars[ipos + run..]) {
                spans.conceals.push(ConcealSpan {
                    range: line.abs(ipos)..line.end(),
                    replacement: String::new(),
                    scope: None,
                });
                if first_content < i {
                    spans.bars.push(LineBarSpan {
                        range: lines[first_content].start..line.start,
                        kind: BarKind::CodeBlock,
                    });
                }
                fence = None;
            }
            prev_para = None;
            prev_was_quote = false;
            i += 1;
            continue;
        }

        if is_blank(chars) {
            prev_para = None;
            prev_was_quote = false;
            i += 1;
            continue;
        }

        let (ipos, icols) = indent(chars);

        // Fenced code open.
        if icols <= 3 && ipos < chars.len() && (chars[ipos] == '`' || chars[ipos] == '~') {
            let fch = chars[ipos];
            let run = run_len(chars, ipos, fch);
            let info: String = chars[ipos + run..].iter().collect();
            if run >= 3 && !(fch == '`' && info.contains('`')) {
                let label = info.split_whitespace().next().unwrap_or("").to_string();
                let replacement = if label.is_empty() {
                    String::new()
                } else {
                    format!("{} {}", fence_icon(&label), label)
                };
                spans.conceals.push(ConcealSpan {
                    range: line.abs(ipos)..line.end(),
                    replacement,
                    scope: Some("markup.raw.block.label"),
                });
                fence = Some((fch, run, i + 1));
                prev_para = None;
                prev_was_quote = false;
                i += 1;
                continue;
            }
        }

        // Setext heading underline for the previous paragraph line.
        if let Some(para) = prev_para {
            if icols <= 3 && ipos < chars.len() && (chars[ipos] == '=' || chars[ipos] == '-') {
                let ch = chars[ipos];
                let run = run_len(chars, ipos, ch);
                if run >= 1 && is_blank(&chars[ipos + run..]) {
                    let level = if ch == '=' { 1 } else { 2 };
                    spans.conceals.push(ConcealSpan {
                        range: line.abs(ipos)..line.end(),
                        replacement: String::new(),
                        scope: None,
                    });
                    let para_line = &lines[para];
                    spans.bars.push(LineBarSpan {
                        range: para_line.start..para_line.end(),
                        kind: BarKind::Heading(level),
                    });
                    prev_para = None;
                    prev_was_quote = false;
                    i += 1;
                    continue;
                }
            }
        }

        // Pipe table: this line is a header and the next is a delimiter.
        if chars.contains(&'|') && i + 1 < lines.len() {
            let header = split_cells(chars);
            let delim = split_cells(&lines[i + 1].chars);
            if !header.is_empty()
                && header.len() == delim.len()
                && delim
                    .iter()
                    .all(|(s, e)| is_delimiter_cell(&lines[i + 1].chars[*s..*e]))
            {
                let mut rows: Vec<usize> = vec![i];
                let mut j = i + 2;
                while j < lines.len()
                    && !is_blank(&lines[j].chars)
                    && lines[j].chars.contains(&'|')
                {
                    rows.push(j);
                    j += 1;
                }
                let cols = header.len();
                let mut widths = vec![1usize; cols];
                for row in &rows {
                    let cells = split_cells(&lines[*row].chars);
                    for (c, &(s, e)) in cells.iter().enumerate().take(cols) {
                        let cell: String = lines[*row].chars[s..e].iter().collect();
                        widths[c] = widths[c].max(cell.width());
                    }
                }
                for row in &rows {
                    let rline = &lines[*row];
                    scan_inline_code(rline.chars.as_slice(), 0..rline.chars.len(), rline.start, &mut spans.conceals);
                    let cells = split_cells(&rline.chars);
                    for (c, &(s, e)) in cells.iter().enumerate().take(cols.saturating_sub(1)) {
                        let cell: String = rline.chars[s..e].iter().collect();
                        let pad = widths[c].saturating_sub(cell.width());
                        if pad > 0 {
                            spans.padding.push(PaddingSpan {
                                char_idx: rline.abs(e),
                                text: " ".repeat(pad),
                            });
                        }
                    }
                }
                let dline = &lines[i + 1];
                let dcells = split_cells(&dline.chars);
                for (c, &(s, e)) in dcells.iter().enumerate().take(cols) {
                    spans.conceals.push(ConcealSpan {
                        range: dline.abs(s)..dline.abs(e),
                        replacement: "─".repeat(widths[c]),
                        scope: Some("punctuation.special"),
                    });
                }
                prev_para = None;
                prev_was_quote = false;
                i = j;
                continue;
            }
        }

        // Blockquote and callouts.
        if icols <= 3 && ipos < chars.len() && chars[ipos] == '>' {
            let mut content = skip_spaces(chars, ipos + 1);
            let mut handled_callout = false;
            if !prev_was_quote && content < chars.len() && chars[content] == '[' {
                // Try "[!TYPE]" at the start of the content.
                let mut j = content + 1;
                if j < chars.len() && chars[j] == '!' {
                    j += 1;
                    let type_start = j;
                    while j < chars.len() && (chars[j].is_ascii_alphabetic() || chars[j] == '-') {
                        j += 1;
                    }
                    if j > type_start && j < chars.len() && chars[j] == ']' {
                        let kind: String = chars[type_start..j]
                            .iter()
                            .collect::<String>()
                            .to_lowercase();
                        let (icon, default_title, scope) = callout(&kind);
                        let after = skip_spaces(chars, j + 1);
                        let title: String = chars[after..].iter().collect();
                        let title = title.trim_end();
                        if title.is_empty() {
                            spans.conceals.push(ConcealSpan {
                                range: line.abs(ipos)..line.end(),
                                replacement: format!("{icon} {default_title}"),
                                scope: Some(scope),
                            });
                        } else {
                            spans.conceals.push(ConcealSpan {
                                range: line.abs(ipos)..line.abs(after),
                                replacement: format!("{icon} "),
                                scope: Some(scope),
                            });
                            scan_inline_code(
                                chars,
                                after..chars.len(),
                                line.start,
                                &mut spans.conceals,
                            );
                        }
                        content = after;
                        handled_callout = true;
                    }
                }
            }
            if !handled_callout {
                spans.conceals.push(ConcealSpan {
                    range: line.abs(ipos)..line.abs(ipos + 1),
                    replacement: "|".to_string(),
                    scope: Some("markup.quote"),
                });
                scan_inline_code(chars, content..chars.len(), line.start, &mut spans.conceals);
            }
            prev_para = None;
            prev_was_quote = true;
            i += 1;
            continue;
        }
        prev_was_quote = false;

        // Thematic break.
        if icols <= 3 && ipos < chars.len() && matches!(chars[ipos], '-' | '*' | '_') {
            let ch = chars[ipos];
            let mut count = 0;
            let mut ok = true;
            for c in &chars[ipos..] {
                if *c == ch {
                    count += 1;
                } else if *c != ' ' && *c != '\t' {
                    ok = false;
                    break;
                }
            }
            if ok && count >= 3 {
                prev_para = None;
                i += 1;
                continue;
            }
        }

        // ATX heading.
        if icols <= 3 && ipos < chars.len() && chars[ipos] == '#' {
            let run = run_len(chars, ipos, '#');
            let after = ipos + run;
            if run <= 6 && (after >= chars.len() || chars[after] == ' ' || chars[after] == '\t') {
                let content = skip_spaces(chars, after);
                spans.conceals.push(ConcealSpan {
                    range: line.abs(ipos)..line.abs(content),
                    replacement: icon_text("@", content > after),
                    scope: Some(heading_scope(run as u8)),
                });
                spans.bars.push(LineBarSpan {
                    range: line.start..line.end(),
                    kind: BarKind::Heading(run as u8),
                });
                scan_inline_code(chars, content..chars.len(), line.start, &mut spans.conceals);
                prev_para = None;
                i += 1;
                continue;
            }
        }

        // List items, unordered and ordered.
        let marker_start = ipos;
        let (marker_end, ordered) = if ipos < chars.len() && matches!(chars[ipos], '-' | '*' | '+') {
            let after = ipos + 1;
            if after >= chars.len() || chars[after] == ' ' || chars[after] == '\t' {
                (after, false)
            } else {
                (0, false)
            }
        } else if ipos < chars.len() && chars[ipos].is_ascii_digit() {
            let mut j = ipos;
            while j < chars.len() && chars[j].is_ascii_digit() && j - ipos < 9 {
                j += 1;
            }
            if j < chars.len()
                && (chars[j] == '.' || chars[j] == ')')
                && (j + 1 >= chars.len() || chars[j + 1] == ' ' || chars[j + 1] == '\t')
            {
                (j + 1, true)
            } else {
                (0, false)
            }
        } else {
            (0, false)
        };
        if marker_end > 0 {
            let content = skip_spaces(chars, marker_end);
            // Task checkbox at the start of the content?
            let task: Option<(bool, usize)> = if content + 2 < chars.len()
                && chars[content] == '['
                && chars[content + 2] == ']'
                && matches!(chars[content + 1], ' ' | 'x' | 'X')
                && (content + 3 >= chars.len()
                    || chars[content + 3] == ' '
                    || chars[content + 3] == '\t')
            {
                let checked = chars[content + 1] != ' ';
                Some((checked, skip_spaces(chars, content + 3)))
            } else {
                None
            };
            let (conceal_from, conceal_to, replacement, scope) =
                if let Some((checked, task_end)) = task {
                    let glyph = if checked { "☑" } else { "☐" };
                    let scope = if checked {
                        "markup.list.checked"
                    } else {
                        "markup.list.unchecked"
                    };
                    let replacement = icon_text(glyph, task_end > content + 3);
                    if ordered {
                        (content, task_end, replacement, scope)
                    } else {
                        (marker_start, task_end, replacement, scope)
                    }
                } else if ordered {
                    (0, 0, String::new(), "")
                } else {
                    let glyph = if icols / 2 == 0 { "●" } else { "○" };
                    (
                        marker_start,
                        content,
                        icon_text(glyph, content > marker_end),
                        "markup.list.unnumbered",
                    )
                };
            if conceal_to > conceal_from {
                spans.conceals.push(ConcealSpan {
                    range: line.abs(conceal_from)..line.abs(conceal_to),
                    replacement,
                    scope: Some(scope),
                });
            }
            let scan_from = task.map(|(_, end)| end).unwrap_or(content);
            scan_inline_code(chars, scan_from..chars.len(), line.start, &mut spans.conceals);
            prev_para = None;
            i += 1;
            continue;
        }

        // Paragraph text.
        scan_inline_code(chars, ipos..chars.len(), line.start, &mut spans.conceals);
        prev_para = if icols < 4 { Some(i) } else { None };
        i += 1;
    }

    if let Some((_, _, first_content)) = fence {
        if first_content < lines.len() {
            spans.bars.push(LineBarSpan {
                range: lines[first_content].start..text.len_chars(),
                kind: BarKind::CodeBlock,
            });
        }
    }

    spans.conceals.sort_by_key(|s| (s.range.start, s.range.end));
    spans.conceals.dedup();
    spans.padding.sort_by_key(|p| p.char_idx);
    spans.bars.sort_by_key(|b| (b.range.start, b.range.end));
    spans
}

#[cfg(test)]
mod tests {
    use super::*;
    use helix_core::Rope;

    fn parse_str(s: &str) -> MarkdownRenderSpans {
        parse(Rope::from(s).slice(..))
    }

    fn texts(spans: &MarkdownRenderSpans) -> Vec<String> {
        spans.conceals.iter().map(|c| c.replacement.clone()).collect()
    }

    #[test]
    fn heading() {
        let spans = parse_str("# Title\n\ntext\n");
        assert_eq!(spans.conceals.len(), 1);
        assert_eq!(spans.conceals[0].range, 0..2);
        assert_eq!(spans.conceals[0].replacement, "@ ");
        assert_eq!(spans.conceals[0].scope, Some("markup.heading.1"));
        assert_eq!(spans.bars.len(), 1);
        assert_eq!(spans.bars[0].kind, BarKind::Heading(1));
    }

    #[test]
    fn nested_list_and_task() {
        let spans = parse_str("- one\n  - two\n- [x] done\n- [ ] todo\n");
        let reps = texts(&spans);
        assert!(reps.contains(&"● ".to_string()), "{reps:?}");
        assert!(reps.contains(&"○ ".to_string()), "{reps:?}");
        assert!(reps.contains(&"☑ ".to_string()), "{reps:?}");
        assert!(reps.contains(&"☐ ".to_string()), "{reps:?}");
    }

    #[test]
    fn ordered_list_keeps_number() {
        let spans = parse_str("1. first\n2. second\n");
        assert!(spans.conceals.is_empty(), "{spans:?}");
    }

    #[test]
    fn callout_and_plain_quote() {
        let spans = parse_str("> [!NOTE]\n> body\n\n> plain\n");
        assert_eq!(spans.conceals[0].replacement, "ⓘ Note");
        assert_eq!(spans.conceals[0].scope, Some("markup.quote.callout.note"));
        assert_eq!(spans.conceals[1].replacement, "|");
        assert_eq!(spans.conceals[2].replacement, "|");
    }

    #[test]
    fn inline_code_ticks_concealed() {
        let spans = parse_str("run `cmd` now\n");
        assert_eq!(spans.conceals.len(), 2);
        assert!(spans.conceals.iter().all(|c| c.replacement.is_empty()));
    }

    #[test]
    fn fenced_block_label_and_no_inner_spans() {
        let spans = parse_str("```scheme\n# not a heading\n- not a list\n```\n");
        // Label conceal, closing fence conceal, nothing inside.
        assert_eq!(spans.conceals.len(), 2, "{spans:?}");
        assert!(spans.conceals[0].replacement.ends_with("scheme"));
        assert_eq!(spans.bars.len(), 1);
        assert_eq!(spans.bars[0].kind, BarKind::CodeBlock);
    }

    #[test]
    fn setext_heading() {
        let spans = parse_str("Title\n=====\n");
        assert_eq!(spans.conceals.len(), 1);
        assert!(spans.conceals[0].replacement.is_empty());
        assert_eq!(spans.bars[0].kind, BarKind::Heading(1));
    }

    #[test]
    fn table_padding_and_delimiter() {
        let spans = parse_str("| a | bb |\n|---|---|\n| ccc | d |\n");
        assert_eq!(spans.padding.len(), 1, "{spans:?}");
        assert_eq!(spans.padding[0].text, "  ");
        assert_eq!(spans.conceals.len(), 2, "{spans:?}");
        assert_eq!(spans.conceals[0].replacement, "───");
        assert_eq!(spans.conceals[1].replacement, "──");
    }
}
