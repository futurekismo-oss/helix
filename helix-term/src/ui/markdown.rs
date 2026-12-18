use crate::compositor::{Component, Context};
use arc_swap::ArcSwap;
use tui::{
    buffer::Buffer as Surface,
    text::{Span, Spans, Text},
};

use std::cell::RefCell;
use std::sync::Arc;

use pulldown_cmark::{Alignment, CodeBlockKind, Event, HeadingLevel, Options, Parser, Tag, TagEnd};

use helix_core::{
    syntax::{self, HighlightEvent, OverlayHighlights},
    unicode::width::UnicodeWidthStr,
    RopeSlice, Syntax,
};
use helix_view::{
    graphics::{Margin, Rect, Style, UnderlineStyle},
    theme::Modifier,
    Theme,
};

fn styled_multiline_text<'a>(text: &str, style: Style) -> Text<'a> {
    let spans: Vec<_> = text
        .lines()
        .map(|line| Span::styled(line.to_string(), style))
        .map(Spans::from)
        .collect();
    Text::from(spans)
}

pub fn highlighted_code_block<'a>(
    text: &str,
    language: &str,
    theme: Option<&Theme>,
    loader: &syntax::Loader,
    // Optional overlay highlights to mix in with the syntax highlights.
    //
    // Note that `OverlayHighlights` is typically used with char indexing but the only caller
    // which passes this parameter currently passes **byte indices** instead.
    additional_highlight_spans: Option<OverlayHighlights>,
) -> Text<'a> {
    let mut spans = Vec::new();
    let mut lines = Vec::new();

    let get_theme = |key: &str| -> Style { theme.map(|t| t.get(key)).unwrap_or_default() };
    let text_style = get_theme(Markdown::TEXT_STYLE);
    let code_style = get_theme(Markdown::BLOCK_STYLE);

    let theme = match theme {
        Some(t) => t,
        None => return styled_multiline_text(text, code_style),
    };

    let ropeslice = RopeSlice::from(text);
    let Some(syntax) = loader
        .language_for_match(RopeSlice::from(language))
        .and_then(|lang| Syntax::new(ropeslice, lang, loader).ok())
    else {
        return styled_multiline_text(text, code_style);
    };

    let mut syntax_highlighter = syntax.highlighter(ropeslice, loader, ..);
    let mut syntax_highlight_stack = Vec::new();
    let mut overlay_highlight_stack = Vec::new();
    let mut overlay_highlighter = syntax::OverlayHighlighter::new(additional_highlight_spans);
    let mut pos = 0;

    while pos < ropeslice.len_bytes() as u32 {
        if pos == syntax_highlighter.next_event_offset() {
            let (event, new_highlights) = syntax_highlighter.advance();
            if event == HighlightEvent::Refresh {
                syntax_highlight_stack.clear();
            }
            syntax_highlight_stack.extend(new_highlights);
        } else if pos == overlay_highlighter.next_event_offset() as u32 {
            let (event, new_highlights) = overlay_highlighter.advance();
            if event == HighlightEvent::Refresh {
                overlay_highlight_stack.clear();
            }
            overlay_highlight_stack.extend(new_highlights)
        }

        let start = pos;
        pos = syntax_highlighter
            .next_event_offset()
            .min(overlay_highlighter.next_event_offset() as u32);
        if pos == u32::MAX {
            pos = ropeslice.len_bytes() as u32;
        }
        if pos == start {
            continue;
        }
        // The highlighter should always move forward.
        // If the highlighter malfunctions, bail on syntax highlighting and log an error.
        debug_assert!(pos > start);
        if pos < start {
            log::error!("Failed to highlight '{language}': {text:?}");
            return styled_multiline_text(text, code_style);
        }

        let style = syntax_highlight_stack
            .iter()
            .chain(overlay_highlight_stack.iter())
            .fold(text_style, |acc, highlight| {
                acc.patch(theme.highlight(*highlight))
            });

        let mut slice = &text[start as usize..pos as usize];
        // TODO: do we need to handle all unicode line endings
        // here, or is just '\n' okay?
        while let Some(end) = slice.find('\n') {
            // emit span up to newline
            let text = &slice[..end];
            let text = text.replace('\t', "    "); // replace tabs
            let span = Span::styled(text, style);
            spans.push(span);

            // truncate slice to after newline
            slice = &slice[end + 1..];

            // make a new line
            let spans = std::mem::take(&mut spans);
            lines.push(Spans::from(spans));
        }

        if !slice.is_empty() {
            let span = Span::styled(slice.replace('\t', "    "), style);
            spans.push(span);
        }
    }

    if !spans.is_empty() {
        let spans = std::mem::take(&mut spans);
        lines.push(Spans::from(spans));
    }

    Text::from(lines)
}

/// Accumulates table rows while parsing, so column widths can be computed
/// once the whole table has been seen.
struct TableState {
    alignments: Vec<Alignment>,
    header: Option<Vec<String>>,
    rows: Vec<Vec<String>>,
    current_row: Vec<String>,
    current_cell: String,
}

/// Pad every cell of a table to its column width, honoring alignments.
/// Returns the padded rows, header first when present, and the widths.
fn layout_table(
    header: Option<&[String]>,
    rows: &[Vec<String>],
    alignments: &[Alignment],
) -> (Vec<Vec<String>>, Vec<usize>) {
    let column_count = alignments
        .len()
        .max(header.map_or(0, |header| header.len()))
        .max(rows.iter().map(Vec::len).max().unwrap_or(0));

    let mut widths = vec![0usize; column_count];
    let mut all_rows: Vec<&[String]> = Vec::with_capacity(rows.len() + 1);
    if let Some(header) = header {
        all_rows.push(header);
    }
    all_rows.extend(rows.iter().map(Vec::as_slice));
    for row in &all_rows {
        for (index, cell) in row.iter().enumerate() {
            widths[index] = widths[index].max(cell.width());
        }
    }

    let padded: Vec<Vec<String>> = all_rows
        .iter()
        .map(|row| {
            (0..column_count)
                .map(|index| {
                    let cell = row.get(index).map(String::as_str).unwrap_or("");
                    let padding = widths[index].saturating_sub(cell.width());
                    match alignments.get(index).copied().unwrap_or(Alignment::None) {
                        Alignment::Right => format!("{}{cell}", " ".repeat(padding)),
                        Alignment::Center => {
                            let left = padding / 2;
                            format!("{}{}{}", " ".repeat(left), cell, " ".repeat(padding - left))
                        }
                        _ => format!("{cell}{}", " ".repeat(padding)),
                    }
                })
                .collect()
        })
        .collect();

    (padded, widths)
}

pub struct Markdown {
    contents: String,

    config_loader: Arc<ArcSwap<syntax::Loader>>,

    /// Cached parse result keyed by theme identity (None for unstyled).
    /// Parsing re-runs pulldown-cmark and code highlighting, so reuse the
    /// result across the many render passes of a persistent popup.
    cache: RefCell<Option<(Option<usize>, Text<'static>)>>,
}

/// Convert parsed text into an owned copy that can be cached in a
/// `Markdown` without borrowing from its contents.
fn owned_text(text: &Text<'_>) -> Text<'static> {
    Text::from(
        text.lines
            .iter()
            .map(|line| {
                Spans::from(
                    line.0
                        .iter()
                        .map(|span| Span::styled(span.content.as_ref().to_owned(), span.style))
                        .collect::<Vec<_>>(),
                )
            })
            .collect::<Vec<_>>(),
    )
}

// TODO: pre-render and self reference via Pin
// better yet, just use Tendril + subtendril for references

impl Markdown {
    const TEXT_STYLE: &'static str = "ui.text";
    const BLOCK_STYLE: &'static str = "markup.raw.inline";
    const RULE_STYLE: &'static str = "punctuation.special";
    const UNNUMBERED_LIST_STYLE: &'static str = "markup.list.unnumbered";
    const NUMBERED_LIST_STYLE: &'static str = "markup.list.numbered";
    const HEADING_STYLES: [&'static str; 6] = [
        "markup.heading.1",
        "markup.heading.2",
        "markup.heading.3",
        "markup.heading.4",
        "markup.heading.5",
        "markup.heading.6",
    ];
    const INDENT: &'static str = "  ";

    pub fn new(contents: String, config_loader: Arc<ArcSwap<syntax::Loader>>) -> Self {
        Self {
            contents,
            config_loader,
            cache: RefCell::new(None),
        }
    }

    pub fn parse(&self, theme: Option<&Theme>) -> tui::text::Text<'_> {
        let key = theme.map(|theme| theme as *const Theme as usize);
        {
            let cache = self.cache.borrow();
            if let Some((cached_key, cached_text)) = &*cache {
                if *cached_key == key {
                    return cached_text.clone();
                }
            }
        }
        let text = self.parse_uncached(theme);
        let owned = owned_text(&text);
        *self.cache.borrow_mut() = Some((key, owned.clone()));
        text
    }

    fn parse_uncached(&self, theme: Option<&Theme>) -> tui::text::Text<'_> {
        fn push_line<'a>(spans: &mut Vec<Span<'a>>, lines: &mut Vec<Spans<'a>>) {
            let spans = std::mem::take(spans);
            if !spans.is_empty() {
                lines.push(Spans::from(spans));
            }
        }

        let mut options = Options::empty();
        options.insert(
            Options::ENABLE_STRIKETHROUGH
                | Options::ENABLE_TABLES
                | Options::ENABLE_MATH
                | Options::ENABLE_TASKLISTS,
        );
        let parser = Parser::new_ext(&self.contents, options);

        // TODO: if possible, render links as terminal hyperlinks: https://gist.github.com/egmontkob/eb114294efbcd5adb1944c9f3cb5feda
        let mut tags = Vec::new();
        let mut spans = Vec::new();
        let mut lines = Vec::new();
        let mut list_stack = Vec::new();
        let mut table: Option<TableState> = None;
        let mut image_depth = 0usize;

        let get_indent = |level: usize| {
            if level < 1 {
                String::new()
            } else {
                Self::INDENT.repeat(level - 1)
            }
        };

        let get_theme = |key: &str| -> Style { theme.map(|t| t.get(key)).unwrap_or_default() };
        let text_style = get_theme(Self::TEXT_STYLE);
        let code_style = get_theme(Self::BLOCK_STYLE);
        let numbered_list_style = get_theme(Self::NUMBERED_LIST_STYLE);
        let unnumbered_list_style = get_theme(Self::UNNUMBERED_LIST_STYLE);
        let rule_style = get_theme(Self::RULE_STYLE);
        let link_style = get_theme("markup.link.text").underline_style(UnderlineStyle::Line);
        let math_style = text_style.add_modifier(Modifier::ITALIC);
        let heading_styles: Vec<Style> = Self::HEADING_STYLES
            .iter()
            .map(|key| get_theme(key))
            .collect();

        // Transform text in `<code>` blocks into `Event::Code`
        let mut in_code = false;
        let parser = parser.filter_map(|event| match event {
            Event::Html(tag)
                if tag.starts_with("<code") && matches!(tag.chars().nth(5), Some(' ' | '>')) =>
            {
                in_code = true;
                None
            }
            Event::Html(tag) if *tag == *"</code>" => {
                in_code = false;
                None
            }
            Event::Text(text) if in_code => Some(Event::Code(text)),
            _ => Some(event),
        });

        for event in parser {
            match event {
                Event::Start(Tag::List(list)) => {
                    // if the list stack is not empty this is a sub list, in that
                    // case we need to push the current line before proceeding
                    if !list_stack.is_empty() {
                        push_line(&mut spans, &mut lines);
                    }

                    list_stack.push(list);
                }
                Event::End(TagEnd::List(_)) => {
                    list_stack.pop();

                    // whenever top-level list closes, empty line
                    if list_stack.is_empty() {
                        lines.push(Spans::default());
                    }
                }
                Event::Start(Tag::Item) => {
                    if list_stack.is_empty() {
                        log::warn!("markdown parsing error, list item without list");
                    }

                    tags.push(Tag::Item);

                    // get the appropriate bullet for the current list
                    let (bullet, bullet_style) = list_stack
                        .last()
                        .unwrap_or(&None) // use the '- ' bullet in case the list stack would be empty
                        .map_or((String::from("• "), unnumbered_list_style), |number| {
                            (format!("{}. ", number), numbered_list_style)
                        });

                    // increment the current list number if there is one
                    if let Some(v) = list_stack.last_mut().unwrap_or(&mut None).as_mut() {
                        *v += 1;
                    }

                    let prefix = get_indent(list_stack.len()) + bullet.as_str();
                    spans.push(Span::styled(prefix, bullet_style));
                }
                Event::Start(Tag::Table(alignments)) => {
                    table = Some(TableState {
                        alignments: alignments.clone(),
                        header: None,
                        rows: Vec::new(),
                        current_row: Vec::new(),
                        current_cell: String::new(),
                    });
                    tags.push(Tag::Table(alignments));
                }
                Event::Start(Tag::TableHead) => {
                    tags.push(Tag::TableHead);
                }
                Event::Start(Tag::TableRow) => {
                    if let Some(state) = table.as_mut() {
                        state.current_row.clear();
                    }
                    tags.push(Tag::TableRow);
                }
                Event::Start(Tag::TableCell) => {
                    if let Some(state) = table.as_mut() {
                        state.current_cell.clear();
                    }
                    tags.push(Tag::TableCell);
                }
                Event::Start(Tag::Image {
                    link_type,
                    dest_url,
                    title,
                    id,
                }) => {
                    if image_depth == 0 {
                        spans.push(Span::styled(format!("[image: {dest_url}]"), code_style));
                    }
                    image_depth += 1;
                    tags.push(Tag::Image {
                        link_type,
                        dest_url,
                        title,
                        id,
                    });
                }
                Event::Start(tag) => {
                    tags.push(tag);
                    if spans.is_empty() && !list_stack.is_empty() {
                        // TODO: could push indent + 2 or 3 spaces to align with
                        // the rest of the list.
                        spans.push(Span::from(get_indent(list_stack.len())));
                    }
                }
                Event::End(TagEnd::TableCell) => {
                    if let Some(state) = table.as_mut() {
                        let cell = std::mem::take(&mut state.current_cell);
                        state.current_row.push(cell);
                    }
                    tags.pop();
                }
                Event::End(TagEnd::TableHead) => {
                    if let Some(state) = table.as_mut() {
                        state.header = Some(std::mem::take(&mut state.current_row));
                    }
                    tags.pop();
                }
                Event::End(TagEnd::TableRow) => {
                    if let Some(state) = table.as_mut() {
                        state.rows.push(std::mem::take(&mut state.current_row));
                    }
                    tags.pop();
                }
                Event::End(TagEnd::Table) => {
                    if let Some(state) = table.take() {
                        let (padded, widths) =
                            layout_table(state.header.as_deref(), &state.rows, &state.alignments);
                        for (index, row) in padded.iter().enumerate() {
                            let mut row_spans = Vec::new();
                            for (column, cell) in row.iter().enumerate() {
                                if column > 0 {
                                    row_spans.push(Span::styled(" │ ", rule_style));
                                }
                                let style = if state.header.is_some() && index == 0 {
                                    text_style.add_modifier(Modifier::BOLD)
                                } else {
                                    text_style
                                };
                                row_spans.push(Span::styled(cell.clone(), style));
                            }
                            lines.push(Spans::from(row_spans));
                            if state.header.is_some() && index == 0 {
                                let separator = widths
                                    .iter()
                                    .map(|width| "─".repeat(*width))
                                    .collect::<Vec<_>>()
                                    .join("─┼");
                                lines.push(Spans::from(Span::styled(separator, rule_style)));
                            }
                        }
                        lines.push(Spans::default());
                    }
                    tags.pop();
                }
                Event::End(TagEnd::Image) => {
                    image_depth = image_depth.saturating_sub(1);
                    tags.pop();
                }
                Event::End(tag) => {
                    tags.pop();
                    match tag {
                        TagEnd::Heading(_)
                        | TagEnd::Paragraph
                        | TagEnd::CodeBlock
                        | TagEnd::Item => {
                            push_line(&mut spans, &mut lines);
                        }
                        _ => (),
                    }

                    // whenever heading, code block or paragraph closes, empty line
                    match tag {
                        TagEnd::Heading(_) | TagEnd::Paragraph | TagEnd::CodeBlock => {
                            lines.push(Spans::default());
                        }
                        _ => (),
                    }
                }
                Event::Text(text) => {
                    if image_depth > 0 {
                        // Alt text of an image. The destination was already
                        // shown when the image started.
                    } else if let Some(state) = table.as_mut() {
                        state.current_cell.push_str(&text);
                    } else if let Some(Tag::CodeBlock(kind)) = tags.last() {
                        let language = match kind {
                            CodeBlockKind::Fenced(language) => language,
                            CodeBlockKind::Indented => "",
                        };
                        let tui_text = highlighted_code_block(
                            &text,
                            language,
                            theme,
                            &self.config_loader.load(),
                            None,
                        );
                        lines.extend(tui_text.lines);
                    } else {
                        let style = match tags.last() {
                            Some(Tag::Heading { level, .. }) => match level {
                                HeadingLevel::H1 => heading_styles[0],
                                HeadingLevel::H2 => heading_styles[1],
                                HeadingLevel::H3 => heading_styles[2],
                                HeadingLevel::H4 => heading_styles[3],
                                HeadingLevel::H5 => heading_styles[4],
                                HeadingLevel::H6 => heading_styles[5],
                            },
                            Some(Tag::Emphasis) => text_style.add_modifier(Modifier::ITALIC),
                            Some(Tag::Strong) => text_style.add_modifier(Modifier::BOLD),
                            Some(Tag::Strikethrough) => {
                                text_style.add_modifier(Modifier::CROSSED_OUT)
                            }
                            Some(Tag::Link { .. }) => link_style,
                            _ => text_style,
                        };
                        spans.push(Span::styled(text, style));
                    }
                }
                Event::Code(text) | Event::Html(text) => {
                    if image_depth > 0 {
                        // Alt text of an image, already skipped above.
                    } else if let Some(state) = table.as_mut() {
                        state.current_cell.push_str(&text);
                    } else {
                        spans.push(Span::styled(text, code_style));
                    }
                }
                Event::InlineMath(text) => {
                    if let Some(state) = table.as_mut() {
                        state.current_cell.push_str(&text);
                    } else if image_depth == 0 {
                        spans.push(Span::styled(format!("${text}$"), math_style));
                    }
                }
                Event::DisplayMath(text) => {
                    if let Some(state) = table.as_mut() {
                        state.current_cell.push_str(&text);
                    } else if image_depth == 0 {
                        spans.push(Span::styled(format!("$${text}$$"), math_style));
                        push_line(&mut spans, &mut lines);
                        lines.push(Spans::default());
                    }
                }
                Event::TaskListMarker(checked) => {
                    let marker = if checked { "☑ " } else { "☐ " };
                    if let Some(state) = table.as_mut() {
                        state.current_cell.push_str(marker);
                    } else {
                        spans.push(Span::styled(marker, unnumbered_list_style));
                    }
                }
                Event::SoftBreak | Event::HardBreak => {
                    push_line(&mut spans, &mut lines);
                    if !list_stack.is_empty() {
                        // TODO: could push indent + 2 or 3 spaces to align with
                        // the rest of the list.
                        spans.push(Span::from(get_indent(list_stack.len())));
                    }
                }
                Event::Rule => {
                    lines.push(Spans::from(Span::styled("───", rule_style)));
                    lines.push(Spans::default());
                }
                // TaskListMarker(bool) true if checked
                _ => {
                    log::warn!("unhandled markdown event {:?}", event);
                }
            }
            // build up a vec of Paragraph tui widgets
        }

        if !spans.is_empty() {
            lines.push(Spans::from(spans));
        }

        // if last line is empty, remove it
        if let Some(line) = lines.last() {
            if line.0.is_empty() {
                lines.pop();
            }
        }

        Text::from(lines)
    }
}

impl Component for Markdown {
    fn render(&mut self, area: Rect, surface: &mut Surface, cx: &mut Context) {
        use tui::widgets::{Paragraph, Widget, Wrap};

        let text = self.parse(Some(&cx.editor.theme));

        let par = Paragraph::new(&text)
            .wrap(Wrap { trim: false })
            .scroll((cx.scroll.unwrap_or_default() as u16, 0));

        let margin = Margin::all(1);
        par.render(area.inner(margin), surface);
    }

    fn required_size(&mut self, viewport: (u16, u16)) -> Option<(u16, u16)> {
        let padding = 2;
        let contents = self.parse(None);

        // TODO: account for tab width
        let max_text_width = (viewport.0.saturating_sub(padding)).min(120);
        let (width, height) = crate::ui::text::required_size(&contents, max_text_width);

        Some((width + padding, height + padding))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aligns_table_columns() {
        let header = vec!["Name".to_owned(), "Age".to_owned()];
        let rows = vec![vec!["Bo".to_owned(), "7".to_owned()]];

        let (padded, widths) =
            layout_table(Some(&header), &rows, &[Alignment::Left, Alignment::Right]);

        assert_eq!(widths, [4, 3]);
        assert_eq!(padded[0], ["Name", "Age"]);
        assert_eq!(padded[1], ["Bo  ", "  7"]);
    }

    #[test]
    fn center_aligns_and_pads_missing_cells() {
        let rows = vec![
            vec!["a".to_owned()],
            vec!["abcde".to_owned(), "x".to_owned()],
        ];

        let (padded, widths) = layout_table(None, &rows, &[Alignment::Center]);

        assert_eq!(widths, [5, 1]);
        assert_eq!(padded[0], ["  a  ", " "]);
        assert_eq!(padded[1], ["abcde", "x"]);
    }
}
