use crate::{
    commands::{self, OnKeyCallback, OnKeyCallbackKind},
    compositor::{Component, Context, Event, EventResult},
    events::{OnModeSwitch, PostCommand},
    handlers::completion::CompletionItem,
    key,
    keymap::{KeymapResult, Keymaps},
    ui::{
        document::{render_document, LinePos, TextRenderer},
        statusline,
        text_decorations::{
            self, Decoration, DecorationManager, InlineCompletionDecoration, InlineDiagnostics,
        },
        Completion, ProgressSpinners,
    },
};

use helix_core::{
    diagnostic::NumberOrString,
    graphemes::{next_grapheme_boundary, prev_grapheme_boundary},
    movement::Direction,
    syntax::{self, OverlayHighlights},
    text_annotations::TextAnnotations,
    unicode::width::UnicodeWidthStr,
    visual_offset_from_block, Change, Position, Range, Selection, Transaction,
};
use helix_loader::VERSION_AND_GIT_HASH;
use helix_view::DocumentId;
use helix_view::{
    annotations::diagnostics::DiagnosticFilter,
    document::{Mode, SCRATCH_BUFFER_NAME},
    editor::{CompleteAction, CursorShapeConfig, GutterType},
    graphics::{Color, CursorKind, Margin, Modifier, Rect, Style},
    icons::ICONS,
    input::{KeyEvent, MouseButton, MouseEvent, MouseEventKind},
    keyboard::{KeyCode, KeyModifiers},
    Document, Editor, Theme, View, ViewId,
};
use std::{
    collections::HashMap,
    mem::take,
    num::NonZeroUsize,
    ops,
    path::PathBuf,
    rc::Rc,
    sync::LazyLock,
    time::{Duration, Instant},
};

use tui::{
    buffer::Buffer as Surface,
    text::{Span, Spans},
};

pub struct EditorView {
    pub keymaps: Keymaps,
    on_next_key: Option<(OnKeyCallback, OnKeyCallbackKind)>,
    pseudo_pending: Vec<KeyEvent>,
    pub(crate) last_insert: (commands::MappableCommand, Vec<InsertEvent>),
    pub(crate) completion: Option<Completion>,
    spinners: ProgressSpinners,
    bufferline_info: BufferLineInfo,
    /// Tracks if the terminal window is focused by reaction to terminal focus events
    terminal_focused: bool,
    pub sidebar: super::sidebar::Sidebar,
    indent_anims: HashMap<ViewId, ((usize, usize, usize), Instant)>,
}

#[derive(Debug, Clone)]
pub enum InsertEvent {
    Key(KeyEvent),
    CompletionApply {
        trigger_offset: usize,
        changes: Vec<Change>,
    },
    TriggerCompletion,
    RequestCompletion,
}

impl EditorView {
    pub fn new(keymaps: Keymaps) -> Self {
        Self {
            keymaps,
            on_next_key: None,
            pseudo_pending: Vec::new(),
            last_insert: (commands::MappableCommand::normal_mode, Vec::new()),
            completion: None,
            spinners: ProgressSpinners::default(),
            bufferline_info: BufferLineInfo::default(),
            terminal_focused: true,
            sidebar: super::sidebar::Sidebar::new(std::env::current_dir().unwrap_or_else(|_| std::path::PathBuf::from("."))),
            indent_anims: HashMap::new(),
        }
    }

    /// Eased animation progress for an indent scope. Restarts when the
    /// scope range or column changes, and runs for 400 ms.
    fn scope_progress(
        &mut self,
        view_id: ViewId,
        scope: Option<helix_view::document::IndentScope>,
        animate: bool,
    ) -> f32 {
        let Some(scope) = scope else {
            self.indent_anims.remove(&view_id);
            return 1.0;
        };
        if !animate {
            self.indent_anims.remove(&view_id);
            return 1.0;
        }
        let key = (scope.start_line, scope.end_line, scope.indent_level);
        let now = Instant::now();
        let entry = self.indent_anims.entry(view_id).or_insert((key, now));
        if entry.0 != key {
            *entry = (key, now);
        }
        const TOTAL: Duration = Duration::from_millis(400);
        let elapsed = entry.1.elapsed();
        if elapsed >= TOTAL {
            self.indent_anims.remove(&view_id);
            return 1.0;
        }
        let p = (elapsed.as_secs_f32() / TOTAL.as_secs_f32()).clamp(0.0, 1.0);
        1.0 - (1.0 - p) * (1.0 - p)
    }

    pub fn spinners_mut(&mut self) -> &mut ProgressSpinners {
        &mut self.spinners
    }

    pub fn render_welcome(theme: &Theme, view: &View, surface: &mut Surface, is_colorful: bool) {
        /// Logo for Helix
        const LOGO_STR: &str = "\
**
*****        ::
 ******** :::::
     **:::::::
   ::::::::***=
:::::::    ====
::::    =======
:---========
 =======--
===== --------
==        -----
             --";

        /// Size of the maximum line of the logo
        static LOGO_WIDTH: LazyLock<u16> = LazyLock::new(|| {
            LOGO_STR
                .lines()
                .max_by(|line, other| line.len().cmp(&other.len()))
                .unwrap_or("")
                .len() as u16
        });

        /// Use when true color is not supported
        static LOGO_NO_COLOR: LazyLock<Vec<Spans>> = LazyLock::new(|| {
            LOGO_STR
                .lines()
                .map(|line| Spans(vec![Span::raw(line)]))
                .collect()
        });

        /// The logo is colored using Helix's colors
        static LOGO_WITH_COLOR: LazyLock<Vec<Spans>> = LazyLock::new(|| {
            LOGO_STR
                .lines()
                .map(|line| {
                    line.chars()
                        .map(|ch| match ch {
                            '*' | ':' | '=' | '-' => Span::styled(
                                ch.to_string(),
                                Style::new().fg(match ch {
                                    // Dark purple
                                    '*' => Color::Rgb(112, 107, 200),
                                    // Dark blue
                                    ':' => Color::Rgb(132, 221, 234),
                                    // Bright purple
                                    '=' => Color::Rgb(153, 123, 200),
                                    // Bright blue
                                    '-' => Color::Rgb(85, 197, 228),
                                    _ => unreachable!(),
                                }),
                            ),
                            ' ' => Span::raw(" "),
                            _ => unreachable!("logo should only contain '*', ':', '=', '-' or ' '"),
                        })
                        .collect()
                })
                .collect()
        });

        /// How much space to put between the help text and the logo
        const LOGO_LEFT_PADDING: u16 = 6;

        // Shift the help text to the right by this amount, to add space
        // for the logo
        static HELP_X_LOGO_OFFSET: LazyLock<u16> =
            LazyLock::new(|| *LOGO_WIDTH / 2 + LOGO_LEFT_PADDING / 2);

        #[derive(PartialEq, PartialOrd, Eq, Ord)]
        enum AlignLine {
            Left,
            Center,
        }
        use AlignLine::*;

        let logo = if is_colorful {
            &LOGO_WITH_COLOR
        } else {
            &LOGO_NO_COLOR
        };

        let empty_line = || (Spans::from(""), Left);

        let raw_help_lines: [(Spans, AlignLine); 12] = [
            (
                vec![
                    Span::raw("helix "),
                    Span::styled(VERSION_AND_GIT_HASH, theme.get("comment")),
                ]
                .into(),
                Center,
            ),
            empty_line(),
            (
                vec![
                    Span::raw("A "),
                    Span::styled(
                        "post-modern",
                        theme.get("ui.text").add_modifier(Modifier::ITALIC),
                    ),
                    Span::raw(" modal text editor"),
                ]
                .into(),
                Center,
            ),
            empty_line(),
            (
                vec![
                    Span::raw(""),
                    Span::styled(":scooter", theme.get("markup.raw")),
                    Span::raw(" │ start scooter"),
                ]
                .into(),
                Left,
            ),
            (
                vec![
                    Span::raw("     "),
                    Span::styled("wai", theme.get("markup.raw")),
                    Span::raw(" │ start opencode"),
                ]
                .into(),
                Left,
            ),
            (
                vec![
                    Span::raw(""),
                    Span::styled("<space>f", theme.get("markup.raw")),
                    Span::raw(" │ file explorer"),
                ]
                .into(),
                Left,
            ),
            (
                vec![
                    Span::raw(""),
                    Span::styled("<space>?", theme.get("markup.raw")),
                    Span::raw(" │ search commands"),
                ]
                .into(),
                Left,
            ),
            (
                vec![
                    Span::raw("   "),
                    Span::styled(":quit", theme.get("markup.raw")),
                    Span::raw(" │ quit helix"),
                ]
                .into(),
                Left,
            ),
            empty_line(),
            (
                vec![
                    Span::styled("docs: ", theme.get("ui.text")),
                    Span::styled("docs.helix-editor.com", theme.get("markup.link.url")),
                ]
                .into(),
                Center,
            ),
            empty_line(),
        ];

        debug_assert!(
            raw_help_lines.len() >= LOGO_STR.lines().count(),
            "help lines get chained with lines of logo. if there are not \
             enough help lines, logo will be cut off. add `empty_line()`s if necessary"
        );

        let mut help_lines = Vec::with_capacity(raw_help_lines.len());
        let mut len_of_longest_left_align = 0;
        let mut len_of_longest_center_align = 0;

        for (spans, align) in raw_help_lines {
            let width = spans.width();
            match align {
                Left => len_of_longest_left_align = len_of_longest_left_align.max(width),
                Center => len_of_longest_center_align = len_of_longest_center_align.max(width),
            }
            help_lines.push((spans, align));
        }

        let len_of_longest_left_align = len_of_longest_left_align as u16;

        // the y-coordinate where we start drawing the welcome screen
        let start_drawing_at_y =
            view.area.y + (view.area.height / 2).saturating_sub(help_lines.len() as u16 / 2);

        // x-coordinate of the center of the viewport
        let x_view_center = view.area.x + view.area.width / 2;

        // the x-coordinate where we start drawing the `AlignLine::Left` lines
        // +2 to make the text look like more balanced relative to the center of the help
        let start_drawing_left_align_at_x =
            view.area.x + (view.area.width / 2).saturating_sub(len_of_longest_left_align / 2) + 2;

        let are_any_left_aligned_lines_overflowing_x =
            (start_drawing_left_align_at_x + len_of_longest_left_align) > view.area.width;

        let are_any_center_aligned_lines_overflowing_x =
            len_of_longest_center_align as u16 > view.area.width;

        let is_help_x_overflowing =
            are_any_left_aligned_lines_overflowing_x || are_any_center_aligned_lines_overflowing_x;

        // we want `>=` so it does not get drawn over the status line
        // (essentially, it WON'T be marked as "overflowing" if the help
        // fully fits vertically in the viewport without touching the status line)
        let is_help_y_overflowing = (help_lines.len() as u16) >= view.area.height;

        // Not enough space to render the help text even without the logo. Render nothing.
        if is_help_x_overflowing || is_help_y_overflowing {
            return;
        }

        // At this point we know that there is enough vertical
        // and horizontal space to render the help text

        let width_of_help_with_logo = *LOGO_WIDTH + LOGO_LEFT_PADDING + len_of_longest_left_align;

        // If there is not enough space to show LOGO + HELP, then don't show the logo at all
        //
        // If we get here we know that there IS enough space to show just the help
        let show_logo = width_of_help_with_logo <= view.area.width;

        // Each "help" line is effectively "chained" with a line of the logo (if present).
        for (lines_drawn, (line, align)) in help_lines.iter().enumerate() {
            // Where to start drawing `AlignLine::Left` rows
            let x_start_left_help =
                start_drawing_left_align_at_x + if show_logo { *HELP_X_LOGO_OFFSET } else { 0 };

            // Where to start drawing `AlignLine::Center` rows
            let x_start_center_help = x_view_center - line.width() as u16 / 2
                + if show_logo { *HELP_X_LOGO_OFFSET } else { 0 };

            // Where to start drawing rows for the "help" section
            // Includes tips about commands. Excludes the logo.
            let x_start_help = match align {
                Left => x_start_left_help,
                Center => x_start_center_help,
            };

            let y = start_drawing_at_y + lines_drawn as u16;

            // Draw a single line of the help text
            surface.set_spans(x_start_help, y, line, line.width() as u16);

            if show_logo {
                // Draw a single line of the logo
                surface.set_spans(
                    x_start_left_help - LOGO_LEFT_PADDING - *LOGO_WIDTH,
                    y,
                    &logo[lines_drawn],
                    *LOGO_WIDTH,
                );
            }
        }
    }

    pub fn render_view(
        &self,
        editor: &Editor,
        doc: &Document,
        view: &View,
        viewport: Rect,
        surface: &mut Surface,
        is_focused: bool,
        indent_scope: Option<helix_view::document::IndentScope>,
        scope_progress: f32,
    ) {
        let inner = view.inner_area(doc);
        let area = view.area;
        let theme = &editor.theme;
        let config = editor.config();
        let loader = editor.syn_loader.load();

        let view_offset = doc.view_offset(view.id);

        let text_annotations = view.text_annotations(doc, Some(theme));
        let mut decorations = DecorationManager::default();

        if is_focused && config.cursorline.highlight_line() {
            decorations.add_decoration(Self::cursorline(doc, view, theme));
        }

        if is_focused && config.cursorcolumn {
            Self::highlight_cursorcolumn(doc, view, surface, theme, inner, &text_annotations);
        }

        // Set DAP highlights, if needed.
        if let Some(frame) = editor.current_stack_frame() {
            let dap_line = frame.line.saturating_sub(1);
            let style = theme.get("ui.highlight.frameline");
            let line_decoration = move |renderer: &mut TextRenderer, pos: LinePos| {
                if pos.doc_line != dap_line {
                    return;
                }
                renderer.set_style(Rect::new(inner.x, pos.visual_line, inner.width, 1), style);
            };

            decorations.add_decoration(line_decoration);
        }

        // Lines concealed by folds take no visual rows, so the document
        // lines visible in the viewport can exceed its height. Span the
        // highlight ranges over all of them or text below a fold loses
        // its syntax highlighting.
        let doc_height = view
            .doc_line_count_for_visual_height(doc, view_offset.anchor, inner.height as usize)
            .min(u16::MAX as usize) as u16;

        let syntax_highlighter =
            Self::doc_syntax_highlighter(doc, view_offset.anchor, doc_height, &loader);
        let mut overlays = Vec::new();

        overlays.push(Self::overlay_syntax_highlights(
            doc,
            view_offset.anchor,
            doc_height,
            &text_annotations,
        ));

        if doc
            .language_config()
            .and_then(|config| config.rainbow_brackets)
            .unwrap_or(config.rainbow_brackets)
        {
            if let Some(overlay) =
                Self::doc_rainbow_highlights(doc, view_offset.anchor, doc_height, theme, &loader)
            {
                overlays.push(overlay);
            }
        }

        if let Some(overlay) = Self::doc_document_link_highlights(doc, theme) {
            overlays.push(overlay);
        }

        Self::doc_diagnostics_highlights_into(doc, theme, &mut overlays);

        if let Some(overlay) = Self::doc_spellcheck_highlights(doc, theme) {
            overlays.push(overlay);
        }

        if is_focused {
            if config.lsp.auto_document_highlight {
                if let Some(overlay) = Self::doc_document_highlights(doc, view, theme) {
                    overlays.push(overlay);
                }
            }
            if let Some(tabstops) = Self::tabstop_highlights(doc, theme) {
                overlays.push(tabstops);
            }
            overlays.push(Self::doc_selection_highlights(
                editor.mode(),
                doc,
                view,
                theme,
                &config.cursor_shape,
                self.terminal_focused,
            ));

            if config.welcome_screen && doc.path().is_none() && doc.version() == 0 && editor.documents.len() == 1 {
                Self::render_welcome(
                    theme,
                    view,
                    surface,
                    config.true_color || crate::true_color(),
                );
            }

            let primary_cursor = doc
                .selection(view.id)
                .primary()
                .cursor(doc.text().slice(..));
            // Add inline completion decoration (renders EOL ghost text, overflow, and additional lines)
            if let Some(completion) = doc.inline_completions.current() {
                let has_eol = completion.eol_ghost_text.is_some();
                let has_overflow = completion.overflow_text.is_some();
                let has_additional = !completion.additional_lines.is_empty();
                if has_eol || has_overflow || has_additional {
                    let cursor_line = doc.text().char_to_line(primary_cursor);
                    let style = theme.get("ui.virtual.inline-completion");

                    // Get cursor style for EOL first char overlay effect (mode-dependent)
                    let cursor_style = match editor.mode() {
                        Mode::Insert => theme
                            .try_get("ui.cursor.primary.insert")
                            .or_else(|| theme.try_get("ui.cursor.insert"))
                            .or_else(|| theme.try_get("ui.cursor.primary"))
                            .unwrap_or_else(|| theme.get("ui.cursor")),
                        Mode::Select => theme
                            .try_get("ui.cursor.primary.select")
                            .or_else(|| theme.try_get("ui.cursor.select"))
                            .or_else(|| theme.try_get("ui.cursor.primary"))
                            .unwrap_or_else(|| theme.get("ui.cursor")),
                        Mode::Normal => theme
                            .try_get("ui.cursor.primary.normal")
                            .or_else(|| theme.try_get("ui.cursor.normal"))
                            .or_else(|| theme.try_get("ui.cursor.primary"))
                            .unwrap_or_else(|| theme.get("ui.cursor")),
                    };

                    decorations.add_decoration(InlineCompletionDecoration::new(
                        cursor_line,
                        completion.eol_ghost_text.as_deref(),
                        completion.overflow_text.as_deref(),
                        &completion.additional_lines,
                        style,
                        Some(cursor_style),
                    ));
                }
            }
            if let Some(overlay) = Self::highlight_focused_view_elements(view, doc, theme) {
                overlays.push(overlay);
            }
        }

        let gutter_overflow = view.gutter_offset(doc) == 0;
        if !gutter_overflow {
            Self::render_gutter(
                editor,
                doc,
                view,
                view.area,
                theme,
                is_focused & self.terminal_focused,
                &mut decorations,
            );
        }

        Self::render_rulers(editor, doc, view, inner, surface, theme);

        let primary_cursor = doc
            .selection(view.id)
            .primary()
            .cursor(doc.text().slice(..));
        if is_focused {
            decorations.add_decoration(text_decorations::Cursor {
                cache: &editor.cursor_cache,
                primary_cursor,
            });
        }
        let width = view.inner_width(doc);
        let config = doc.config.load();
        let enable_cursor_line = view
            .diagnostics_handler
            .show_cursorline_diagnostics(doc, view.id);
        let inline_diagnostic_config = config.inline_diagnostics.prepare(width, enable_cursor_line);
        decorations.add_decoration(InlineDiagnostics::new(
            doc,
            theme,
            primary_cursor,
            inline_diagnostic_config,
            config.end_of_line_diagnostics,
        ));
        render_document(
            surface,
            inner,
            doc,
            view_offset,
            &text_annotations,
            syntax_highlighter,
            overlays,
            theme,
            decorations,
            indent_scope,
            scope_progress,
        );

        // if we're not at the edge of the screen, draw a right border
        if viewport.right() != view.area.right() {
            let x = area.right();
            let border_style = theme.get("ui.window");
            for y in area.top()..area.bottom() {
                surface[(x, y)]
                    .set_symbol(tui::symbols::line::VERTICAL)
                    //.set_symbol(" ")
                    .set_style(border_style);
            }
        }

        if config.inline_diagnostics.disabled()
            && config.end_of_line_diagnostics == DiagnosticFilter::Disable
        {
            Self::render_diagnostics(doc, view, inner, surface, theme);
        }

        // Sticky scroll lines pinned above the text area.
        let sticky_lines = doc.sticky_scroll_lines(view.id);
        let sticky_count = inner.y.saturating_sub(area.y) as usize;
        if !sticky_lines.is_empty() && sticky_count > 0 {
            let style = theme.get("ui.virtual");
            let text = doc.text().slice(..);
            let visible: Vec<usize> = sticky_lines
                .iter()
                .rev()
                .take(sticky_count)
                .rev()
                .copied()
                .collect();
            for (index, line) in visible.iter().enumerate() {
                let y = inner.y - sticky_count as u16 + index as u16;
                let raw: std::borrow::Cow<str> = text.line(*line).into();
                let display = raw.trim_end_matches(['\n', '\r']).replace('\t', "    ");
                surface.set_stringn(inner.x, y, &display, inner.width as usize, style);
            }
        }

        let statusline_area = view
            .area
            .clip_top(view.area.height.saturating_sub(1))
            .clip_bottom(1); // -1 from bottom to remove commandline

        let mut context =
            statusline::RenderContext::new(editor, doc, view, is_focused, &self.spinners);

        statusline::render(&mut context, statusline_area, surface);
    }

    pub fn render_rulers(
        editor: &Editor,
        doc: &Document,
        view: &View,
        viewport: Rect,
        surface: &mut Surface,
        theme: &Theme,
    ) {
        let config = editor.config();

        let style = theme
            .try_get("ui.virtual.ruler")
            .unwrap_or_else(|| Style::default().bg(Color::Red));

        let rulers = doc
            .language_config()
            .and_then(|config| config.rulers.as_deref())
            .unwrap_or_else(|| config.rulers.as_slice());

        let view_offset = doc.view_offset(view.id);

        rulers
            .iter()
            // View might be horizontally scrolled, convert from absolute distance
            // from the 1st column to relative distance from left of viewport
            .filter_map(|ruler| ruler.checked_sub(1 + view_offset.horizontal_offset as u16))
            .filter(|ruler| ruler < &viewport.width)
            .map(|ruler| viewport.clip_left(ruler).with_width(1))
            .for_each(|area| {
                let icons = ICONS.load();
                for y in area.top()..area.bottom() {
                    surface.set_string(
                        area.x,
                        y,
                        &icons.ui().r#virtual().ruler().to_string(),
                        style,
                    );
                }
            });
    }

    fn viewport_byte_range(
        text: helix_core::RopeSlice,
        row: usize,
        height: u16,
    ) -> std::ops::Range<usize> {
        // Calculate viewport byte ranges:
        // Saturating subs to make it inclusive zero indexing.
        let last_line = text.len_lines().saturating_sub(1);
        let last_visible_line = (row + height as usize).saturating_sub(1).min(last_line);
        let start = text.line_to_byte(row.min(last_line));
        let end = text.line_to_byte(last_visible_line + 1);

        start..end
    }

    /// Get the syntax highlighter for a document in a view represented by the first line
    /// and column (`offset`) and the last line. This is done instead of using a view
    /// directly to enable rendering syntax highlighted docs anywhere (eg. picker preview)
    pub fn doc_syntax_highlighter<'editor>(
        doc: &'editor Document,
        anchor: usize,
        height: u16,
        loader: &'editor syntax::Loader,
    ) -> Option<syntax::Highlighter<'editor>> {
        let syntax = doc.syntax()?;
        let text = doc.text().slice(..);
        let row = text.char_to_line(anchor.min(text.len_chars()));
        let range = Self::viewport_byte_range(text, row, height);
        let range = range.start as u32..range.end as u32;

        let highlighter = syntax.highlighter(text, loader, range);
        Some(highlighter)
    }

    pub fn overlay_syntax_highlights(
        doc: &Document,
        anchor: usize,
        height: u16,
        text_annotations: &TextAnnotations,
    ) -> OverlayHighlights {
        let text = doc.text().slice(..);
        let row = text.char_to_line(anchor.min(text.len_chars()));

        let mut range = Self::viewport_byte_range(text, row, height);
        range = text.byte_to_char(range.start)..text.byte_to_char(range.end);

        text_annotations.collect_overlay_highlights(range)
    }

    pub fn doc_rainbow_highlights(
        doc: &Document,
        anchor: usize,
        height: u16,
        theme: &Theme,
        loader: &syntax::Loader,
    ) -> Option<OverlayHighlights> {
        let syntax = doc.syntax()?;
        let text = doc.text().slice(..);
        let row = text.char_to_line(anchor.min(text.len_chars()));
        let visible_range = Self::viewport_byte_range(text, row, height);
        let start = syntax::child_for_byte_range(
            &syntax.tree().root_node(),
            visible_range.start as u32..visible_range.end as u32,
        )
        .map_or(visible_range.start as u32, |node| node.start_byte());
        let range = start..visible_range.end as u32;

        Some(syntax.rainbow_highlights(text, theme.rainbow_bracket_length(), loader, range))
    }

    /// Get highlight spans for document diagnostics
    pub fn doc_diagnostics_highlights_into(
        doc: &Document,
        theme: &Theme,
        overlay_highlights: &mut Vec<OverlayHighlights>,
    ) {
        // Skip redundant work if no diagnostics.
        if doc.diagnostics().is_empty() {
            return;
        }

        use helix_core::diagnostic::{DiagnosticTag, Range, Severity};
        let get_scope_of = |scope| {
            theme
                .find_highlight_exact(scope)
                // get one of the themes below as fallback values
                .or_else(|| theme.find_highlight_exact("diagnostic"))
                .or_else(|| theme.find_highlight_exact("ui.cursor"))
                .or_else(|| theme.find_highlight_exact("ui.selection"))
                .expect(
                    "at least one of the following scopes must be defined in the theme: `diagnostic`, `ui.cursor`, or `ui.selection`",
                )
        };

        // Diagnostic tags
        let unnecessary = theme.find_highlight_exact("diagnostic.unnecessary");
        let deprecated = theme.find_highlight_exact("diagnostic.deprecated");

        let mut default_vec = Vec::new();
        let mut info_vec = Vec::new();
        let mut hint_vec = Vec::new();
        let mut warning_vec = Vec::new();
        let mut error_vec = Vec::new();
        let mut unnecessary_vec = Vec::new();
        let mut deprecated_vec = Vec::new();

        let push_diagnostic = |vec: &mut Vec<ops::Range<usize>>, range: Range| {
            // If any diagnostic overlaps ranges with the prior diagnostic,
            // merge the two together. Otherwise push a new span.
            match vec.last_mut() {
                Some(existing_range) if range.start <= existing_range.end => {
                    // This branch merges overlapping diagnostics, assuming that the current
                    // diagnostic starts on range.start or later. If this assertion fails,
                    // we will discard some part of `diagnostic`. This implies that
                    // `doc.diagnostics()` is not sorted by `diagnostic.range`.
                    debug_assert!(existing_range.start <= range.start);
                    existing_range.end = range.end.max(existing_range.end)
                }
                _ => vec.push(range.start..range.end),
            }
        };

        for diagnostic in doc.diagnostics() {
            // Separate diagnostics into different Vecs by severity.
            let vec = match diagnostic.severity {
                Some(Severity::Info) => &mut info_vec,
                Some(Severity::Hint) => &mut hint_vec,
                Some(Severity::Warning) => &mut warning_vec,
                Some(Severity::Error) => &mut error_vec,
                _ => &mut default_vec,
            };

            // If the diagnostic has tags and a non-warning/error severity, skip rendering
            // the diagnostic as info/hint/default and only render it as unnecessary/deprecated
            // instead. For warning/error diagnostics, render both the severity highlight and
            // the tag highlight.
            if diagnostic.tags.is_empty()
                || matches!(
                    diagnostic.severity,
                    Some(Severity::Warning | Severity::Error)
                )
            {
                push_diagnostic(vec, diagnostic.range);
            }

            for tag in &diagnostic.tags {
                match tag {
                    DiagnosticTag::Unnecessary => {
                        if unnecessary.is_some() {
                            push_diagnostic(&mut unnecessary_vec, diagnostic.range)
                        }
                    }
                    DiagnosticTag::Deprecated => {
                        if deprecated.is_some() {
                            push_diagnostic(&mut deprecated_vec, diagnostic.range)
                        }
                    }
                }
            }
        }

        overlay_highlights.push(OverlayHighlights::Homogeneous {
            highlight: get_scope_of("diagnostic"),
            ranges: default_vec,
        });
        if let Some(highlight) = unnecessary {
            overlay_highlights.push(OverlayHighlights::Homogeneous {
                highlight,
                ranges: unnecessary_vec,
            });
        }
        if let Some(highlight) = deprecated {
            overlay_highlights.push(OverlayHighlights::Homogeneous {
                highlight,
                ranges: deprecated_vec,
            });
        }
        overlay_highlights.extend([
            OverlayHighlights::Homogeneous {
                highlight: get_scope_of("diagnostic.info"),
                ranges: info_vec,
            },
            OverlayHighlights::Homogeneous {
                highlight: get_scope_of("diagnostic.hint"),
                ranges: hint_vec,
            },
            OverlayHighlights::Homogeneous {
                highlight: get_scope_of("diagnostic.warning"),
                ranges: warning_vec,
            },
            OverlayHighlights::Homogeneous {
                highlight: get_scope_of("diagnostic.error"),
                ranges: error_vec,
            },
        ]);
    }

    /// Get highlight spans for spelling mistakes in the document.
    pub fn doc_spellcheck_highlights(doc: &Document, theme: &Theme) -> Option<OverlayHighlights> {
        if !doc.spellcheck_enabled() {
            return None;
        }
        let ranges: Vec<ops::Range<usize>> = doc
            .spellcheck_typos()
            .iter()
            .map(|typo| typo.range.clone())
            .collect();
        if ranges.is_empty() {
            return None;
        }

        let highlight = theme
            .find_highlight_exact("spellcheck")
            .or_else(|| theme.find_highlight_exact("diagnostic.warning"))
            .or_else(|| theme.find_highlight_exact("diagnostic"))?;

        Some(OverlayHighlights::Homogeneous { highlight, ranges })
    }

    pub fn doc_document_highlights(
        doc: &Document,
        view: &View,
        theme: &Theme,
    ) -> Option<OverlayHighlights> {
        let ranges = doc.document_highlights(view.id)?;
        if ranges.is_empty() {
            return None;
        }

        let highlight = theme
            .find_highlight_exact("ui.highlight")
            .or_else(|| theme.find_highlight_exact("ui.selection"))
            .or_else(|| theme.find_highlight_exact("ui.cursor"))?;

        Some(OverlayHighlights::Homogeneous {
            highlight,
            ranges: ranges.to_vec(),
        })
    }

    pub fn doc_document_link_highlights(
        doc: &Document,
        theme: &Theme,
    ) -> Option<OverlayHighlights> {
        let highlight = theme
            .find_highlight_exact("markup.link.url")
            .or_else(|| theme.find_highlight_exact("markup.link"))?;

        if doc.document_links.is_empty() {
            return None;
        }

        let mut ranges: Vec<ops::Range<usize>> = Vec::new();
        for link in &doc.document_links {
            if link.start >= link.end {
                continue;
            }

            match ranges.last_mut() {
                Some(existing_range) if link.start <= existing_range.end => {
                    existing_range.end = existing_range.end.max(link.end);
                }
                _ => ranges.push(link.start..link.end),
            }
        }

        if ranges.is_empty() {
            return None;
        }

        Some(OverlayHighlights::Homogeneous { highlight, ranges })
    }

    /// Get highlight spans for selections in a document view.
    pub fn doc_selection_highlights(
        mode: Mode,
        doc: &Document,
        view: &View,
        theme: &Theme,
        cursor_shape_config: &CursorShapeConfig,
        is_terminal_focused: bool,
    ) -> OverlayHighlights {
        let text = doc.text().slice(..);
        let selection = doc.selection(view.id);
        let primary_idx = selection.primary_index();

        let cursorkind = cursor_shape_config.from_mode(mode);
        let cursor_is_block = cursorkind == CursorKind::Block;

        let selection_scope = theme
            .find_highlight_exact("ui.selection")
            .expect("could not find `ui.selection` scope in the theme!");
        let primary_selection_scope = theme
            .find_highlight_exact("ui.selection.primary")
            .unwrap_or(selection_scope);

        let base_cursor_scope = theme
            .find_highlight_exact("ui.cursor")
            .unwrap_or(selection_scope);
        let base_primary_cursor_scope = theme
            .find_highlight("ui.cursor.primary")
            .unwrap_or(base_cursor_scope);

        let cursor_scope = match mode {
            Mode::Insert => theme.find_highlight_exact("ui.cursor.insert"),
            Mode::Select => theme.find_highlight_exact("ui.cursor.select"),
            Mode::Normal => theme.find_highlight_exact("ui.cursor.normal"),
        }
        .unwrap_or(base_cursor_scope);

        let primary_cursor_scope = match mode {
            Mode::Insert => theme.find_highlight_exact("ui.cursor.primary.insert"),
            Mode::Select => theme.find_highlight_exact("ui.cursor.primary.select"),
            Mode::Normal => theme.find_highlight_exact("ui.cursor.primary.normal"),
        }
        .unwrap_or(base_primary_cursor_scope);

        let mut spans = Vec::new();
        for (i, range) in selection.iter().enumerate() {
            let selection_is_primary = i == primary_idx;
            let (cursor_scope, selection_scope) = if selection_is_primary {
                (primary_cursor_scope, primary_selection_scope)
            } else {
                (cursor_scope, selection_scope)
            };

            // Special-case: cursor at end of the rope.
            if range.head == range.anchor && range.head == text.len_chars() {
                if !selection_is_primary || (cursor_is_block && is_terminal_focused) {
                    // Bar and underline cursors are drawn by the terminal
                    // BUG: If the editor area loses focus while having a bar or
                    // underline cursor (eg. when a regex prompt has focus) then
                    // the primary cursor will be invisible. This doesn't happen
                    // with block cursors since we manually draw *all* cursors.
                    spans.push((cursor_scope, range.head..range.head + 1));
                }
                continue;
            }

            let range = range.min_width_1(text);
            if range.head > range.anchor {
                // Standard case.
                let cursor_start = prev_grapheme_boundary(text, range.head);
                // non block cursors look like they exclude the cursor
                let selection_end =
                    if selection_is_primary && !cursor_is_block && mode != Mode::Insert {
                        range.head
                    } else {
                        cursor_start
                    };
                spans.push((selection_scope, range.anchor..selection_end));
                // add block cursors
                // skip primary cursor if terminal is unfocused - terminal cursor is used in that case
                if !selection_is_primary || (cursor_is_block && is_terminal_focused) {
                    spans.push((cursor_scope, cursor_start..range.head));
                }
            } else {
                // Reverse case.
                let cursor_end = next_grapheme_boundary(text, range.head);
                // add block cursors
                // skip primary cursor if terminal is unfocused - terminal cursor is used in that case
                if !selection_is_primary || (cursor_is_block && is_terminal_focused) {
                    spans.push((cursor_scope, range.head..cursor_end));
                }
                // non block cursors look like they exclude the cursor
                let selection_start = if selection_is_primary
                    && !cursor_is_block
                    && !(mode == Mode::Insert && cursor_end == range.anchor)
                {
                    range.head
                } else {
                    cursor_end
                };
                spans.push((selection_scope, selection_start..range.anchor));
            }
        }

        OverlayHighlights::Heterogenous { highlights: spans }
    }

    /// Render brace match, etc (meant for the focused view only)
    pub fn highlight_focused_view_elements(
        view: &View,
        doc: &Document,
        theme: &Theme,
    ) -> Option<OverlayHighlights> {
        // Highlight matching braces
        let syntax = doc.syntax()?;
        let highlight = theme.find_highlight_exact("ui.cursor.match")?;
        let text = doc.text().slice(..);
        let pos = doc.selection(view.id).primary().cursor(text);
        let pos = helix_core::match_brackets::find_matching_bracket(syntax, text, pos)?;
        Some(OverlayHighlights::single(highlight, pos..pos + 1))
    }

    pub fn tabstop_highlights(doc: &Document, theme: &Theme) -> Option<OverlayHighlights> {
        let snippet = doc.active_snippet.as_ref()?;
        let highlight = theme.find_highlight_exact("tabstop")?;
        let mut ranges = Vec::new();
        for tabstop in snippet.tabstops() {
            ranges.extend(tabstop.ranges.iter().map(|range| range.start..range.end));
        }
        Some(OverlayHighlights::Homogeneous { highlight, ranges })
    }

    /// Draw a small incline-style label at the top-right of a view.
    pub fn render_modern_view_label(
        editor: &Editor,
        doc: &Document,
        view: &View,
        is_focused: bool,
        surface: &mut Surface,
    ) {
        let area = view.area;
        if area.width < 10 || area.height < 2 {
            return;
        }

        // Left breadcrumb (path)
        let base_bg = helix_view::graphics::Color::Rgb(19, 19, 23);
        let dim = Style::default()
            .fg(helix_view::graphics::Color::Rgb(88, 91, 112))
            .bg(base_bg);
        if let Some(path) = doc.path() {
            let display = path
                .strip_prefix(doc.workspace_root())
                .unwrap_or(path)
                .to_string_lossy()
                .to_string();
            if !display.is_empty() {
                let max = (area.width / 2).saturating_sub(2) as usize;
                let x = area.x.saturating_add(1);
                let y = area.y;
                surface.set_stringn(x, y, " ", 1, dim);
                let text = if display.width() > max && max > 1 {
                    let tail: String = display.chars().rev().take(max.saturating_sub(1)).collect::<String>().chars().rev().collect();
                    format!("…{tail}")
                } else {
                    display
                };
                surface.set_stringn(x + 1, y, &text, max, dim);
            }
        }

        let icons = ICONS.load();
        let mut parts: Vec<(String, Style)> = Vec::new();

        // Diagnostics
        let mut errors = 0usize;
        let mut warnings = 0usize;
        let mut hints = 0usize;
        let mut infos = 0usize;
        for d in doc.diagnostics() {
            match d.severity {
                Some(helix_core::diagnostic::Severity::Error) => errors += 1,
                Some(helix_core::diagnostic::Severity::Warning) => warnings += 1,
                Some(helix_core::diagnostic::Severity::Hint) => hints += 1,
                Some(helix_core::diagnostic::Severity::Info) => infos += 1,
                None => {}
            }
        }
        if errors > 0 {
            let style = if is_focused { editor.theme.get("error").bg(base_bg) } else { dim };
            parts.push((format!(" {} ", errors), style));
        }
        if warnings > 0 {
            let style = if is_focused { editor.theme.get("warning").bg(base_bg) } else { dim };
            parts.push((format!(" {} ", warnings), style));
        }
        if infos > 0 {
            let style = if is_focused { editor.theme.get("info").bg(base_bg) } else { dim };
            parts.push((format!(" {} ", infos), style));
        }
        if hints > 0 {
            let style = if is_focused { editor.theme.get("hint").bg(base_bg) } else { dim };
            parts.push((format!(" {} ", hints), style));
        }
        if !parts.is_empty() {
            parts.push(("┊ ".to_string(), dim));
        }

        // File icon + name
        let path = doc.path();
        let name = path
            .and_then(|p| p.file_name())
            .and_then(|n| n.to_str())
            .unwrap_or(SCRATCH_BUFFER_NAME);

        if let (Some(path), Some(file_icon)) = (path, icons.fs().file()) {
            let icon = file_icon.get_with_active_style_or_default(path, &editor.theme, dim);
            parts.push((format!("{} ", icon.glyph()), icon.style()));
        } else {
            parts.push((" ".to_string(), dim));
        }

        let name_style = if !is_focused {
            dim
        } else if doc.is_modified() {
            Style::default()
                .fg(helix_view::graphics::Color::Rgb(249, 226, 175))
                .bg(base_bg)
                .add_modifier(Modifier::BOLD | Modifier::ITALIC)
        } else {
            Style::default()
                .fg(helix_view::graphics::Color::Rgb(205, 214, 244))
                .bg(base_bg)
                .add_modifier(Modifier::BOLD)
        };
        parts.push((format!("{} ", name), name_style));

        // Focus marker
        if is_focused {
            parts.push((
                "┊ ● ".to_string(),
                Style::default()
                    .fg(helix_view::graphics::Color::Rgb(137, 180, 250))
                    .bg(base_bg),
            ));
        }

        let width: usize = parts.iter().map(|(t, _)| t.width()).sum();
        let mut x = area.right().saturating_sub(width as u16 + 1);
        let y = area.y;
        if x <= area.x + 1 {
            return;
        }

        // small left padding
        if let Some(cell) = surface.get_mut(x.saturating_sub(1), y) {
            cell.set_symbol(" ").set_style(Style::default().bg(base_bg));
        }

        for (text, style) in parts {
            x = surface.set_stringn(x, y, &text, text.width(), style).0;
            if x >= area.right() {
                break;
            }
        }
    }

    /// Draw the rounded frame used by the modern UI around the editor area.
    pub fn render_modern_frame(frame: Rect, surface: &mut Surface, style: Style) {
        if frame.width < 2 || frame.height < 2 {
            return;
        }
        let left = frame.left();
        let top = frame.top();
        let right = frame.right().saturating_sub(1);
        let bottom = frame.bottom().saturating_sub(1);

        for (x, y, symbol) in [
            (left, top, "╭"),
            (right, top, "╮"),
            (left, bottom, "╰"),
            (right, bottom, "╯"),
        ] {
            if let Some(cell) = surface.get_mut(x, y) {
                cell.set_symbol(symbol).set_style(style);
            }
        }
        for x in left + 1..right {
            for y in [top, bottom] {
                if let Some(cell) = surface.get_mut(x, y) {
                    cell.set_symbol("─").set_style(style);
                }
            }
        }
        for y in top + 1..bottom {
            for x in [left, right] {
                if let Some(cell) = surface.get_mut(x, y) {
                    cell.set_symbol("│").set_style(style);
                }
            }
        }
    }

    /// Render bufferline at the top
    #[allow(clippy::too_many_lines)]
    pub fn render_bufferline(&mut self, editor: &Editor, viewport: Rect, surface: &mut Surface) {
        let theme = editor.theme.as_ref();

        let scratch = PathBuf::from(SCRATCH_BUFFER_NAME); // default filename to use for scratch buffer

        surface.clear_with(
            viewport,
            theme
                .try_get("ui.bufferline.background")
                .unwrap_or_else(|| theme.get("ui.statusline")),
        );

        let bufferline_active = theme
            .try_get("ui.bufferline.active")
            .unwrap_or_else(|| theme.get("ui.statusline.active"));

        let bufferline_inactive = theme
            .try_get("ui.bufferline.inactive")
            .or_else(|| theme.try_get("ui.bufferline"))
            .unwrap_or_else(|| theme.get("ui.statusline.inactive"));

        let mut x = viewport.x;
        let current_doc = view!(editor).doc;

        self.bufferline_info.clear();

        if editor.config().modern_ui {
            self.render_modern_topbar(
                editor,
                viewport,
                surface,
                bufferline_active,
                bufferline_inactive,
            );
            return;
        }

        for doc in editor.documents() {
            let name = doc
                .path()
                .unwrap_or(&scratch)
                .file_name()
                .unwrap_or_default()
                .to_str()
                .unwrap_or_default();

            let is_active = current_doc == doc.id();

            let base = if is_active {
                bufferline_active
            } else {
                bufferline_inactive
            };

            let path = doc.path();

            let start_x = x;
            let icons = ICONS.load();

            if let Some(path) = path {
                if let Some(file) = icons.fs().file() {
                    let icon = file.get_with_active_style_or_default(path, theme, base);

                    let used = viewport.x.saturating_sub(x);
                    let remaining = surface.area.width.saturating_sub(used);

                    x = surface
                        .set_stringn(
                            x,
                            viewport.y,
                            &icon.glyph(),
                            remaining as usize,
                            icon.style(),
                        )
                        .0;

                    if x >= surface.area.right() {
                        break;
                    }
                }
            }

            // PERF:
            // Rather than using `format!{"{name}  "}`, we can save an allocation.
            for element in [" ", name, " "] {
                let used = viewport.x.saturating_sub(x);
                let remaining = surface.area.width.saturating_sub(used);

                x = surface
                    .set_stringn(x, viewport.y, element, remaining as usize, base)
                    .0;

                if x >= surface.area.right() {
                    break;
                }
            }

            if doc.is_modified() {
                let modified = icons.ui().indicator().modified();
                // PERF:
                // Rather than using `format!{"{name} "}`, we can save an allocation.
                for element in [modified.glyph().as_str(), " "] {
                    let used = viewport.x.saturating_sub(x);
                    let remaining = surface.area.width.saturating_sub(used);

                    x = surface
                        .set_stringn(x, viewport.y, element, remaining as usize, base)
                        .0;

                    if x >= surface.area.right() {
                        break;
                    }
                }
            }

            let end_x = x.min(surface.area.right());
            self.bufferline_info
                .add_buffer_info(doc.id(), start_x..end_x);
        }
    }

    /// Render the top bar used by the modern UI in the bufferline row.
    ///
    /// Mode, project and branch chips sit on the left, the active buffer is
    /// centered with the other open buffers as smaller tabs next to it, and
    /// the file type with the diagnostic count and the clock sit on the
    /// right.
    pub fn render_modern_topbar(
        &mut self,
        editor: &Editor,
        viewport: Rect,
        surface: &mut Surface,
        active_style: Style,
        inactive_style: Style,
    ) {
        let current_doc = view!(editor).doc;
        let Some(doc) = editor.document(current_doc) else {
            return;
        };

        let config = editor.config();
        let mode_name = match editor.mode() {
            Mode::Insert => &config.statusline.mode.insert,
            Mode::Select => &config.statusline.mode.select,
            Mode::Normal => &config.statusline.mode.normal,
        };
        let mode_style = match editor.mode() {
            Mode::Insert => editor.theme.get("ui.statusline.insert"),
            Mode::Select => editor.theme.get("ui.statusline.select"),
            Mode::Normal => editor.theme.get("ui.statusline.normal"),
        }
        .add_modifier(Modifier::BOLD | Modifier::ITALIC);

        let root = doc.workspace_root();
        let project = root
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|| root.display().to_string());
        let project_chip = project;
        let branch_chip = doc
            .version_control_head()
            .filter(|head| !head.is_empty())
            .map(|head| head.to_string());

        let scratch = PathBuf::from(SCRATCH_BUFFER_NAME);
        let fname = doc
            .path()
            .unwrap_or(&scratch)
            .file_name()
            .unwrap_or_default()
            .to_str()
            .unwrap_or_default();
        let index = editor
            .documents()
            .position(|doc| doc.id() == current_doc)
            .map(|index| index + 1)
            .unwrap_or(1);
        let center_chip = format!(
            "[{index}] {}{}",
            fname,
            if doc.is_modified() { "[+]" } else { "" }
        );

        // Tabs for the other open buffers, shown next to the centered chip
        // in buffer order. A tab carries a diagnostic count when the buffer
        // has diagnostics, otherwise a modified marker.
        let mut before_tabs: Vec<(DocumentId, String)> = Vec::new();
        let mut after_tabs: Vec<(DocumentId, String)> = Vec::new();
        for (position, other) in editor.documents().enumerate() {
            if other.id() == current_doc {
                continue;
            }
            let diagnostics = other.diagnostics().len();
            let marker = if diagnostics > 0 {
                format!("● {diagnostics}")
            } else if other.is_modified() {
                "[+]".to_owned()
            } else {
                String::new()
            };
            let other_name = other
                .path()
                .unwrap_or(&scratch)
                .file_name()
                .unwrap_or_default()
                .to_str()
                .unwrap_or_default();
            let chip = format!(" {other_name}{marker} ");
            if position + 1 < index {
                before_tabs.push((other.id(), chip));
            } else {
                after_tabs.push((other.id(), chip));
            }
        }

        let language = doc
            .language_name()
            .unwrap_or(helix_view::document::DEFAULT_LANGUAGE_NAME);
        let diagnostics = doc.diagnostics().len();
        let right_chip = if diagnostics > 0 {
            format!("{language} ● {diagnostics}")
        } else {
            language.to_owned()
        };

        // Chip styles: ensure every chip has a background that differs
        // from the bar background, swapping foreground and background
        // when the theme style has none, so chips read as colored blocks
        // even on themes that only define foreground colors for these
        // scopes.
        let bar_style = editor
            .theme
            .try_get("ui.bufferline.background")
            .unwrap_or_else(|| editor.theme.get("ui.statusline"));
        let bar_bg = bar_style.bg;
        let ensure_chip_bg = |style: Style| -> Style {
            if style.bg.is_some() && style.bg != bar_bg {
                style
            } else if let Some(fg) = style.fg {
                Style {
                    fg: bar_bg,
                    bg: Some(fg),
                    ..style
                }
            } else {
                style
            }
        };
        let mode_style = ensure_chip_bg(mode_style);
        let active_chip_style = ensure_chip_bg(active_style);
        let inactive_chip_style = ensure_chip_bg(inactive_style);

        // Chips are the text with one fully colored padding cell on each
        // side. The padding cells take the place of the former slanted
        // edge glyphs, so the colored box covers the whole chip width.
        let draw_chip = |surface: &mut Surface, x: u16, y: u16, text: &str, style: Style| -> u16 {
            let x = surface.set_stringn(x, y, " ", 1, style).0;
            let x = surface.set_stringn(x, y, text, text.width(), style).0;
            surface.set_stringn(x, y, " ", 1, style).0
        };

        // Left chips: mode, project and branch.
        let mut left_parts: Vec<(&str, Style)> = vec![
            (mode_name.as_str(), mode_style),
            (project_chip.as_str(), inactive_chip_style),
        ];
        if let Some(branch_chip) = branch_chip.as_ref() {
            left_parts.push((branch_chip.as_str(), inactive_chip_style));
        }
        let mut x = viewport.x;
        for (text, style) in left_parts {
            let chip_width = text.width() + 2;
            let remaining = viewport.right().saturating_sub(x) as usize;
            if remaining < chip_width + 1 {
                break;
            }
            x = draw_chip(surface, x, viewport.y, text, style);
            x = x.saturating_add(1);
            if x >= viewport.right() {
                break;
            }
        }

        // Right chips: file type with diagnostic count, then the clock.
        // Cache the formatted clock: Local::now plus formatting every
        // frame is wasted work for a value that changes once a minute.
        thread_local! {
            static TOPBAR_CLOCK_CACHE: std::cell::RefCell<Option<(std::time::Instant, String)>> =
                const { std::cell::RefCell::new(None) };
        }
        let clock_chip = TOPBAR_CLOCK_CACHE.with(|cache| {
            let mut cache = cache.borrow_mut();
            let expired = cache.as_ref().map_or(true, |(at, _)| {
                at.elapsed() >= std::time::Duration::from_secs(30)
            });
            if expired {
                *cache = Some((
                    std::time::Instant::now(),
                    chrono::Local::now().format("%Y-%m-%d %H:%M").to_string(),
                ));
            }
            cache.as_ref().unwrap().1.clone()
        });
        let right_width = (right_chip.width() + 2).min(u16::MAX as usize) as u16;
        let clock_width = (clock_chip.width() + 2).min(u16::MAX as usize) as u16;
        let right_cluster_width = right_width.saturating_add(1).saturating_add(clock_width);
        let right_start = viewport.right().saturating_sub(right_cluster_width);
        if (right_cluster_width as usize) <= viewport.width as usize {
            let rx = draw_chip(
                surface,
                right_start,
                viewport.y,
                &right_chip,
                inactive_chip_style,
            );
            draw_chip(
                surface,
                rx.saturating_add(1),
                viewport.y,
                &clock_chip,
                inactive_chip_style,
            );
        }

        // Center chip: the active buffer, with the other buffers as tabs
        // next to it.
        let center_width = (center_chip.width() + 2).min(u16::MAX as usize) as u16;
        let mut center_x = viewport.x + (viewport.width / 2).saturating_sub(center_width / 2);
        if center_x < x.saturating_add(1) {
            center_x = x.saturating_add(1);
        }

        // Tabs before the active buffer, right aligned against it. Tabs
        // that do not fully fit between the left chips and the center chip
        // are skipped.
        let mut tab_end = center_x;
        for (doc_id, chip) in before_tabs.iter().rev() {
            let width = chip.width().min(u16::MAX as usize) as u16;
            if width == 0 || tab_end < x.saturating_add(1).saturating_add(width) {
                break;
            }
            let start = tab_end - width;
            surface.set_stringn(start, viewport.y, chip, width as usize, inactive_style);
            self.bufferline_info
                .add_buffer_info(*doc_id, start..tab_end);
            tab_end = start;
        }

        // Tabs after the active buffer.
        let mut tab_start = center_x.saturating_add(center_width).saturating_add(1);
        for (doc_id, chip) in &after_tabs {
            let width = chip.width().min(u16::MAX as usize) as u16;
            if width == 0 || tab_start.saturating_add(width) > right_start {
                break;
            }
            surface.set_stringn(tab_start, viewport.y, chip, width as usize, inactive_style);
            self.bufferline_info
                .add_buffer_info(*doc_id, tab_start..tab_start.saturating_add(width));
            tab_start = tab_start.saturating_add(width);
        }

        let center_limit = right_start.saturating_sub(center_x) as usize;
        if center_limit > 0 {
            self.bufferline_info.add_buffer_info(
                current_doc,
                center_x..center_x
                    .saturating_add((center_limit as u16).min(center_width)),
            );
        }
        if center_limit >= center_width as usize {
            draw_chip(
                surface,
                center_x,
                viewport.y,
                &center_chip,
                active_chip_style,
            );
        } else if center_limit > 0 {
            let clipped = format!(" {center_chip} ");
            surface.set_stringn(center_x, viewport.y, &clipped, center_limit, active_style);
        }
    }

    pub fn render_gutter<'d>(
        editor: &'d Editor,
        doc: &'d Document,
        view: &View,
        viewport: Rect,
        theme: &Theme,
        is_focused: bool,
        decoration_manager: &mut DecorationManager<'d>,
    ) {
        let text = doc.text().slice(..);
        let cursors: Rc<[_]> = doc
            .selection(view.id)
            .iter()
            .map(|range| range.cursor_line(text))
            .collect();

        let mut offset = 0;

        let gutter_style = theme.get("ui.gutter");
        let gutter_selected_style = theme.get("ui.gutter.selected");
        let gutter_style_virtual = theme.get("ui.gutter.virtual");
        let gutter_selected_style_virtual = theme.get("ui.gutter.selected.virtual");

        for gutter_type in view.gutters() {
            let mut gutter = gutter_type.style(editor, doc, view, theme, is_focused);
            let width = gutter_type.width(view, doc);
            // avoid lots of small allocations by reusing a text buffer for each line
            let mut text = String::with_capacity(width);
            let cursors = cursors.clone();
            let gutter_decoration = move |renderer: &mut TextRenderer, pos: LinePos| {
                // TODO handle softwrap in gutters
                let selected = cursors.contains(&pos.doc_line);
                let x = viewport.x + offset;
                let y = pos.visual_line;

                let gutter_style = match (selected, pos.first_visual_line) {
                    (false, true) => gutter_style,
                    (true, true) => gutter_selected_style,
                    (false, false) => gutter_style_virtual,
                    (true, false) => gutter_selected_style_virtual,
                };

                if let Some(style) =
                    gutter(pos.doc_line, selected, pos.first_visual_line, &mut text)
                {
                    renderer.set_stringn(x, y, &text, width, gutter_style.patch(style));
                } else {
                    renderer.set_style(
                        Rect {
                            x,
                            y,
                            width: width as u16,
                            height: 1,
                        },
                        gutter_style,
                    );
                }
                text.clear();
            };
            decoration_manager.add_decoration(gutter_decoration);

            offset += width as u16;
        }
    }

    pub fn render_diagnostics(
        doc: &Document,
        view: &View,
        viewport: Rect,
        surface: &mut Surface,
        theme: &Theme,
    ) {
        use helix_core::diagnostic::Severity;
        use tui::{
            layout::Alignment,
            text::Text,
            widgets::{Paragraph, Widget, Wrap},
        };

        let cursor = doc
            .selection(view.id)
            .primary()
            .cursor(doc.text().slice(..));

        let diagnostics = doc.diagnostics().iter().filter(|diagnostic| {
            diagnostic.range.start <= cursor && diagnostic.range.end >= cursor
        });

        let warning = theme.get("warning");
        let error = theme.get("error");
        let info = theme.get("info");
        let hint = theme.get("hint");

        let mut lines = Vec::new();
        let background_style = theme.get("ui.background");
        for diagnostic in diagnostics {
            let style = Style::reset()
                .patch(background_style)
                .patch(match diagnostic.severity {
                    Some(Severity::Error) => error,
                    Some(Severity::Warning) | None => warning,
                    Some(Severity::Info) => info,
                    Some(Severity::Hint) => hint,
                });
            let text = Text::styled(&diagnostic.message, style);
            lines.extend(text.lines);
            let code = diagnostic.code.as_ref().map(|x| match x {
                NumberOrString::Number(n) => format!("({n})"),
                NumberOrString::String(s) => format!("({s})"),
            });
            if let Some(code) = code {
                let span = Span::styled(code, style);
                lines.push(span.into());
            }
        }

        let text = Text::from(lines);
        let paragraph = Paragraph::new(&text)
            .alignment(Alignment::Right)
            .wrap(Wrap { trim: true });
        let width = 100.min(viewport.width);
        let height = 15.min(viewport.height);
        paragraph.render(
            Rect::new(viewport.right() - width, viewport.y + 1, width, height),
            surface,
        );
    }

    /// Apply the highlighting on the lines where a cursor is active
    pub fn cursorline(doc: &Document, view: &View, theme: &Theme) -> impl Decoration {
        let text = doc.text().slice(..);
        // TODO only highlight the visual line that contains the cursor instead of the full visual line
        let primary_line = doc.selection(view.id).primary().cursor_line(text);

        // The secondary_lines do contain the primary_line, it doesn't matter
        // as the else-if clause in the loop later won't test for the
        // secondary_lines if primary_line == line.
        // It's used inside a loop so the collect isn't needless:
        // https://github.com/rust-lang/rust-clippy/issues/6164
        #[allow(clippy::needless_collect)]
        let secondary_lines: Vec<_> = doc
            .selection(view.id)
            .iter()
            .map(|range| range.cursor_line(text))
            .collect();

        let primary_style = theme.get("ui.cursorline.primary");
        let secondary_style = theme.get("ui.cursorline.secondary");
        let viewport = view.area;

        move |renderer: &mut TextRenderer, pos: LinePos| {
            let area = Rect::new(viewport.x, pos.visual_line, viewport.width, 1);
            if primary_line == pos.doc_line {
                renderer.set_style(area, primary_style);
            } else if secondary_lines.binary_search(&pos.doc_line).is_ok() {
                renderer.set_style(area, secondary_style);
            }
        }
    }

    /// Apply the highlighting on the columns where a cursor is active
    pub fn highlight_cursorcolumn(
        doc: &Document,
        view: &View,
        surface: &mut Surface,
        theme: &Theme,
        viewport: Rect,
        text_annotations: &TextAnnotations,
    ) {
        let text = doc.text().slice(..);

        // Manual fallback behaviour:
        // ui.cursorcolumn.{p/s} -> ui.cursorcolumn -> ui.cursorline.{p/s}
        let primary_style = theme
            .try_get_exact("ui.cursorcolumn.primary")
            .or_else(|| theme.try_get_exact("ui.cursorcolumn"))
            .unwrap_or_else(|| theme.get("ui.cursorline.primary"));
        let secondary_style = theme
            .try_get_exact("ui.cursorcolumn.secondary")
            .or_else(|| theme.try_get_exact("ui.cursorcolumn"))
            .unwrap_or_else(|| theme.get("ui.cursorline.secondary"));

        let inner_area = view.inner_area(doc);

        let selection = doc.selection(view.id);
        let view_offset = doc.view_offset(view.id);
        let primary = selection.primary();
        let text_format = doc.text_format(viewport.width, None);
        for range in selection.iter() {
            let is_primary = primary == *range;
            let cursor = range.cursor(text);

            let Position { col, .. } =
                visual_offset_from_block(text, cursor, cursor, &text_format, text_annotations).0;

            // if the cursor is horizontally in the view
            if col >= view_offset.horizontal_offset
                && inner_area.width > (col - view_offset.horizontal_offset) as u16
            {
                let area = Rect::new(
                    inner_area.x + (col - view_offset.horizontal_offset) as u16,
                    view.area.y,
                    1,
                    view.area.height,
                );
                if is_primary {
                    surface.set_style(area, primary_style)
                } else {
                    surface.set_style(area, secondary_style)
                }
            }
        }
    }

    /// Handle events by looking them up in `self.keymaps`. Returns None
    /// if event was handled (a command was executed or a subkeymap was
    /// activated). Only KeymapResult::{NotFound, Cancelled} is returned
    /// otherwise.
    fn handle_keymap_event(
        &mut self,
        mode: Mode,
        cxt: &mut commands::Context,
        event: KeyEvent,
    ) -> Option<KeymapResult> {
        let mut last_mode = mode;
        self.pseudo_pending.extend(self.keymaps.pending());
        let key_result = self.keymaps.get(mode, event);
        cxt.editor.autoinfo = self.keymaps.sticky().map(|node| node.infobox());

        let mut execute_command = |command: &commands::MappableCommand| {
            command.execute(cxt);
            helix_event::dispatch(PostCommand { command, cx: cxt });

            let current_mode = cxt.editor.mode();
            if current_mode != last_mode {
                helix_event::dispatch(OnModeSwitch {
                    old_mode: last_mode,
                    new_mode: current_mode,
                    cx: cxt,
                });

                // HAXX: if we just entered insert mode from normal, clear key buf
                // and record the command that got us into this mode.
                if current_mode == Mode::Insert {
                    // how we entered insert mode is important, and we should track that so
                    // we can repeat the side effect.
                    self.last_insert.0 = command.clone();
                    self.last_insert.1.clear();
                }
            }

            last_mode = current_mode;
        };

        match &key_result {
            KeymapResult::Matched(command) => {
                execute_command(command);
            }
            KeymapResult::Pending(node) => cxt.editor.autoinfo = Some(node.infobox()),
            KeymapResult::MatchedSequence(commands) => {
                for command in commands {
                    execute_command(command);
                }
            }
            KeymapResult::NotFound | KeymapResult::Cancelled(_) => return Some(key_result),
        }
        None
    }

    fn insert_mode(&mut self, cx: &mut commands::Context, event: KeyEvent) {
        if let Some(keyresult) = self.handle_keymap_event(Mode::Insert, cx, event) {
            match keyresult {
                KeymapResult::NotFound => {
                    if !self.on_next_key(OnKeyCallbackKind::Fallback, cx, event) {
                        if let Some(ch) = event.char() {
                            commands::insert::insert_char(cx, ch)
                        }
                    }
                }
                KeymapResult::Cancelled(pending) => {
                    for ev in pending {
                        match ev.char() {
                            Some(ch) => commands::insert::insert_char(cx, ch),
                            None => {
                                if let KeymapResult::Matched(command) =
                                    self.keymaps.get(Mode::Insert, ev)
                                {
                                    command.execute(cx);
                                }
                            }
                        }
                    }
                }
                _ => unreachable!(),
            }
        }
    }

    fn command_mode(&mut self, mode: Mode, cxt: &mut commands::Context, event: KeyEvent) {
        match (event, cxt.editor.count) {
            // If the count is already started and the input is a number, always continue the count.
            (key!(i @ '0'..='9'), Some(count)) => {
                let i = i.to_digit(10).unwrap() as usize;
                let count = count.get() * 10 + i;
                if count > 100_000_000 {
                    return;
                }
                cxt.editor.count = NonZeroUsize::new(count);
            }
            // A non-zero digit will start the count if that number isn't used by a keymap.
            (key!(i @ '1'..='9'), None) if !self.keymaps.contains_key(mode, event) => {
                let i = i.to_digit(10).unwrap() as usize;
                cxt.editor.count = NonZeroUsize::new(i);
            }
            // special handling for repeat operator
            (key!('.'), _) if self.keymaps.pending().is_empty() => {
                for _ in 0..cxt.editor.count.map_or(1, NonZeroUsize::into) {
                    // first execute whatever put us into insert mode
                    self.last_insert.0.execute(cxt);
                    let mut last_savepoint = None;
                    let mut last_request_savepoint = None;
                    // then replay the inputs
                    for key in self.last_insert.1.clone() {
                        match key {
                            InsertEvent::Key(key) => self.insert_mode(cxt, key),
                            InsertEvent::CompletionApply {
                                trigger_offset,
                                changes,
                            } => {
                                let (view, doc) = current!(cxt.editor);

                                if let Some(last_savepoint) = last_savepoint.as_deref() {
                                    doc.restore(view, last_savepoint, true);
                                }

                                let text = doc.text().slice(..);
                                let cursor = doc.selection(view.id).primary().cursor(text);

                                let shift_position = |pos: usize| -> usize {
                                    (pos + cursor).saturating_sub(trigger_offset)
                                };

                                let tx = Transaction::change(
                                    doc.text(),
                                    changes.iter().cloned().map(|(start, end, t)| {
                                        (shift_position(start), shift_position(end), t)
                                    }),
                                );
                                doc.apply(&tx, view.id);
                            }
                            InsertEvent::TriggerCompletion => {
                                last_savepoint = take(&mut last_request_savepoint);
                            }
                            InsertEvent::RequestCompletion => {
                                let (view, doc) = current!(cxt.editor);
                                last_request_savepoint = Some(doc.savepoint(view));
                            }
                        }
                    }
                }
                cxt.editor.count = None;
            }
            _ => {
                // set the count
                cxt.count = cxt.editor.count;
                // TODO: edge case: 0j -> reset to 1
                // if this fails, count was Some(0)
                // debug_assert!(cxt.count != 0);

                // set the register
                cxt.register = cxt.editor.selected_register.take();

                let res = self.handle_keymap_event(mode, cxt, event);
                if matches!(&res, Some(KeymapResult::NotFound)) {
                    self.on_next_key(OnKeyCallbackKind::Fallback, cxt, event);
                }
                if self.keymaps.pending().is_empty() {
                    cxt.editor.count = None
                } else {
                    cxt.editor.selected_register = cxt.register.take();
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn set_completion(
        &mut self,
        editor: &mut Editor,
        items: Vec<CompletionItem>,
        trigger_offset: usize,
        size: Rect,
    ) -> Option<Rect> {
        let mut completion = Completion::new(editor, items, trigger_offset);

        if completion.is_empty() {
            // skip if we got no completion results
            return None;
        }

        let area = completion.area(size, editor);
        editor.last_completion = Some(CompleteAction::Triggered);
        self.last_insert.1.push(InsertEvent::TriggerCompletion);

        // TODO : propagate required size on resize to completion too
        self.completion = Some(completion);
        Some(area)
    }

    pub fn clear_completion(&mut self, editor: &mut Editor) -> Option<OnKeyCallback> {
        self.completion = None;
        let mut on_next_key: Option<OnKeyCallback> = None;
        editor.handlers.completions.request_controller.restart();
        editor.handlers.completions.active_completions.clear();
        if let Some(last_completion) = editor.last_completion.take() {
            match last_completion {
                CompleteAction::Triggered => (),
                CompleteAction::Applied {
                    trigger_offset,
                    changes,
                    placeholder,
                } => {
                    self.last_insert.1.push(InsertEvent::CompletionApply {
                        trigger_offset,
                        changes,
                    });
                    on_next_key = placeholder.then_some(Box::new(|cx, key| {
                        if let Some(c) = key.char() {
                            let (view, doc) = current!(cx.editor);
                            if let Some(snippet) = &doc.active_snippet {
                                doc.apply(&snippet.delete_placeholder(doc.text()), view.id);
                            }
                            commands::insert::insert_char(cx, c);
                        }
                    }))
                }
                CompleteAction::Selected { savepoint } => {
                    let (view, doc) = current!(editor);
                    doc.restore(view, &savepoint, false);
                }
            }
        }
        on_next_key
    }

    fn focus_view(&mut self, editor: &mut Editor, view_id: ViewId) {
        // Clear the completion first: `focus` commits the old view's changes, which
        // invalidates the completion's savepoint.
        if editor.tree.focus != view_id {
            self.clear_completion(editor);
        }
        editor.focus(view_id);
    }

    pub fn handle_idle_timeout(&mut self, cx: &mut commands::Context) -> EventResult {
        commands::compute_inlay_hints_for_all_views(cx.editor, cx.jobs);

        EventResult::Ignored(None)
    }
}

/// Whether the focused doc's workspace is in restricted mode and running `trust` would
/// change something visible at the workspace level.
fn workspace_trust_indicator_visible(editor: &Editor) -> bool {
    let (_, doc) = helix_view::current_ref!(editor);
    editor
        .workspace_trust
        .restricted_for_doc(doc.workspace_root(), doc.servers_to_load())
}

impl EditorView {
    /// must be called whenever the editor processed input that
    /// is not a `KeyEvent`. In these cases any pending keys/on next
    /// key callbacks must be canceled.
    fn handle_non_key_input(&mut self, cxt: &mut commands::Context) {
        cxt.editor.status_msg = None;
        cxt.editor.reset_idle_timer();
        // HACKS: create a fake key event that will never trigger any actual map
        // and therefore simply acts as "dismiss"
        let null_key_event = KeyEvent {
            code: KeyCode::Null,
            modifiers: KeyModifiers::empty(),
        };
        // dismiss any pending keys
        if let Some((on_next_key, _)) = self.on_next_key.take() {
            on_next_key(cxt, null_key_event);
        }
        self.handle_keymap_event(cxt.editor.mode, cxt, null_key_event);
        self.pseudo_pending.clear();
    }

    /// Handle a key while the sidebar has focus. Returns true when the
    /// key was consumed by the sidebar.
    fn handle_sidebar_key(&mut self, cx: &mut commands::Context, key: KeyEvent) -> bool {
        use super::sidebar::PromptKind;

        if self.sidebar.prompt_active() {
            let is_delete = matches!(self.sidebar.prompt, PromptKind::Delete { .. });
            match key.code {
                KeyCode::Esc => self.sidebar.cancel_prompt(),
                KeyCode::Enter => {
                    if let Some(msg) = self.sidebar.submit_prompt() {
                        cx.editor.set_status(msg);
                    }
                }
                KeyCode::Char('y' | 'Y') if is_delete => {
                    if let Some(msg) = self.sidebar.submit_prompt() {
                        cx.editor.set_status(msg);
                    }
                }
                KeyCode::Char('n' | 'N' | 'q') if is_delete => self.sidebar.cancel_prompt(),
                KeyCode::Backspace if !is_delete => {
                    self.sidebar.input.pop();
                }
                KeyCode::Char(ch) if !is_delete && !key.modifiers.contains(KeyModifiers::CONTROL) => {
                    self.sidebar.input.push(ch);
                }
                _ => {}
            }
            return true;
        }

        if key.modifiers.contains(KeyModifiers::CONTROL) {
            match key.code {
                KeyCode::Char('d') => self.sidebar.page_down(),
                KeyCode::Char('u') => self.sidebar.page_up(),
                _ => {}
            }
            return true;
        }

        match key.code {
            KeyCode::Char('j') | KeyCode::Down => self.sidebar.move_down(),
            KeyCode::Char('k') | KeyCode::Up => self.sidebar.move_up(),
            KeyCode::Char('g') => self.sidebar.goto_top(),
            KeyCode::Char('G') => self.sidebar.goto_bottom(),
            KeyCode::Char('J') => self.sidebar.page_down(),
            KeyCode::Char('K') => self.sidebar.page_up(),
            KeyCode::PageDown => self.sidebar.page_down(),
            KeyCode::PageUp => self.sidebar.page_up(),
            KeyCode::Char('l') | KeyCode::Right | KeyCode::Enter => {
                self.sidebar.activate_selected(cx.editor);
            }
            KeyCode::Char('h') | KeyCode::Left => self.sidebar.collapse_or_parent(),
            KeyCode::Char('a') => self.sidebar.start_create_file(),
            KeyCode::Char('A') => self.sidebar.start_create_dir(),
            KeyCode::Char('r') => self.sidebar.start_rename(),
            KeyCode::Char('d') => self.sidebar.start_delete(),
            KeyCode::Char('R') => {
                self.sidebar.reload_preserving();
                self.sidebar.message = Some(("Refreshed".to_string(), false));
                cx.editor.set_status("Refreshed");
            }
            KeyCode::Char('q') | KeyCode::Esc => {
                self.sidebar.focused = false;
            }
            _ => {}
        }
        true
    }

    fn handle_mouse_event(
        &mut self,
        event: &MouseEvent,
        cxt: &mut commands::Context,
    ) -> EventResult {
        if event.kind != MouseEventKind::Moved {
            self.handle_non_key_input(cxt)
        }

        let config = cxt.editor.config();
        let MouseEvent {
            kind,
            row,
            column,
            modifiers,
            ..
        } = *event;

        let pos_and_view = |editor: &Editor, row, column, ignore_virtual_text| {
            editor.tree.views().find_map(|(view, _focus)| {
                view.pos_at_screen_coords(
                    &editor.documents[&view.doc],
                    row,
                    column,
                    ignore_virtual_text,
                )
                .map(|pos| (pos, view.id))
            })
        };

        let gutter_coords_and_view = |editor: &Editor, row, column| {
            editor.tree.views().find_map(|(view, _focus)| {
                view.gutter_coords_at_screen_coords(row, column)
                    .map(|coords| (coords, view.id))
            })
        };

        match kind {
            MouseEventKind::Down(MouseButton::Left) => {
                // Sidebar clicks select, expand, or open entries and
                // take focus. Clicks in the editor return focus to it.
                if self.sidebar.is_open() && column < self.sidebar.width {
                    self.sidebar.focused = true;
                    if row >= 1 {
                        if let Some(pos) = self.sidebar.index_at_row(row) {
                            self.sidebar.select_index(pos);
                            self.sidebar.activate_selected(cxt.editor);
                        }
                    }
                    return EventResult::Consumed(None);
                }
                self.sidebar.focused = false;

                let editor = &mut cxt.editor;

                if is_bufferline_visible(editor) && row == 0 {
                    if let Some(buffer_info) = self.bufferline_info.get_clicked_buffer(column) {
                        editor.switch(buffer_info.document_id, helix_view::editor::Action::Replace);
                    }

                    return EventResult::Consumed(None);
                }

                if let Some((pos, view_id)) = pos_and_view(editor, row, column, true) {
                    self.focus_view(editor, view_id);

                    let doc = doc_mut!(editor, &view!(editor, view_id).doc);

                    if modifiers == KeyModifiers::ALT {
                        let selection = doc.selection(view_id).clone();
                        doc.set_selection(view_id, selection.push(Range::point(pos)));
                    } else if editor.mode == Mode::Select {
                        // Discards non-primary selections for consistent UX with normal mode
                        let primary = doc.selection(view_id).primary().put_cursor(
                            doc.text().slice(..),
                            pos,
                            true,
                        );
                        editor.mouse_down_range = Some(primary);
                        doc.set_selection(view_id, Selection::single(primary.anchor, primary.head));
                    } else {
                        doc.set_selection(view_id, Selection::point(pos));
                    }

                    editor.ensure_cursor_in_view(view_id);

                    return EventResult::Consumed(None);
                }

                if let Some((coords, view_id)) = gutter_coords_and_view(editor, row, column) {
                    self.focus_view(editor, view_id);

                    let (view, doc) = current!(cxt.editor);

                    // Gutter coordinates are relative to the view area,
                    // while text coordinates are relative to the inner
                    // area. With sticky scroll pinned lines the two
                    // differ by the sticky line count, which previously
                    // made fold clicks toggle the wrong line (or nothing).
                    let inner = view.inner_area(doc);
                    let text_row = row.checked_sub(inner.y);
                    if let Some(char_idx) = text_row
                        .filter(|r| *r < inner.height)
                        .and_then(|r| view.pos_at_visual_coords(doc, r, 0, true))
                    {
                        let line = doc.text().char_to_line(char_idx);
                        let path = doc.path().map(ToOwned::to_owned);

                        // Clicks on the fold gutter toggle the fold
                        // starting on that line. Other gutter clicks keep
                        // the breakpoint behavior below.
                        let mut gutter_x = 0usize;
                        let mut clicked_fold_gutter = false;
                        for gutter in view.gutters() {
                            let width = gutter.width(view, doc);
                            if coords.col >= gutter_x && coords.col < gutter_x + width {
                                clicked_fold_gutter = *gutter == GutterType::Fold;
                                break;
                            }
                            gutter_x += width;
                        }

                        if clicked_fold_gutter
                            && commands::toggle_fold_at_line_impl(cxt.editor, line)
                        {
                            return EventResult::Consumed(None);
                        }

                        let Some(path) = path else {
                            return EventResult::Ignored(None);
                        };
                        commands::dap_toggle_breakpoint_impl(cxt, path, line);
                        return EventResult::Consumed(None);
                    }
                }

                EventResult::Ignored(None)
            }

            MouseEventKind::Drag(MouseButton::Left) => {
                let (view, doc) = current!(cxt.editor);

                let pos = match view.pos_at_screen_coords(doc, row, column, true) {
                    Some(pos) => pos,
                    None => return EventResult::Ignored(None),
                };

                let mut selection = doc.selection(view.id).clone();
                let primary = selection.primary_mut();
                *primary = primary.put_cursor(doc.text().slice(..), pos, true);
                doc.set_selection(view.id, selection);
                let view_id = view.id;
                cxt.editor.ensure_cursor_in_view(view_id);
                EventResult::Consumed(None)
            }

            MouseEventKind::ScrollUp | MouseEventKind::ScrollDown => {
                let current_view = cxt.editor.tree.focus;

                let direction = match event.kind {
                    MouseEventKind::ScrollUp => Direction::Backward,
                    MouseEventKind::ScrollDown => Direction::Forward,
                    _ => unreachable!(),
                };

                if self.sidebar.is_open() && column < self.sidebar.width {
                    self.sidebar.focused = true;
                    let delta = config.scroll_lines.unsigned_abs();
                    match direction {
                        Direction::Forward => self.sidebar.move_selection(delta as isize),
                        Direction::Backward => self.sidebar.move_selection(-(delta as isize)),
                    }
                    return EventResult::Consumed(None);
                }

                match pos_and_view(cxt.editor, row, column, false) {
                    Some((_, view_id)) => cxt.editor.tree.focus = view_id,
                    None => return EventResult::Ignored(None),
                }

                let offset = config.scroll_lines.unsigned_abs();
                commands::scroll(cxt, offset, direction, false);

                cxt.editor.tree.focus = current_view;
                cxt.editor.ensure_cursor_in_view(current_view);

                EventResult::Consumed(None)
            }

            MouseEventKind::Up(MouseButton::Left) => {
                if !config.middle_click_paste {
                    return EventResult::Ignored(None);
                }

                let (view, doc) = current!(cxt.editor);

                let should_yank = match cxt.editor.mouse_down_range.take() {
                    Some(down_range) => doc.selection(view.id).primary() != down_range,
                    None => {
                        // This should not happen under normal cases. We fall back to the original
                        // behavior of yanking on non-single-char selections.
                        doc.selection(view.id)
                            .primary()
                            .slice(doc.text().slice(..))
                            .len_chars()
                            > 1
                    }
                };

                if should_yank {
                    commands::yank_main_selection_to_register(
                        cxt.editor,
                        config.mouse_yank_register,
                    );
                    EventResult::Consumed(None)
                } else {
                    EventResult::Ignored(None)
                }
            }

            MouseEventKind::Up(MouseButton::Right) => {
                if let Some((pos, view_id)) = gutter_coords_and_view(cxt.editor, row, column) {
                    self.focus_view(cxt.editor, view_id);

                    if let Some((pos, _)) = pos_and_view(cxt.editor, row, column, true) {
                        doc_mut!(cxt.editor).set_selection(view_id, Selection::point(pos));
                    } else {
                        let (view, doc) = current!(cxt.editor);

                        if let Some(pos) = view.pos_at_visual_coords(doc, pos.row as u16, 0, true) {
                            doc.set_selection(view_id, Selection::point(pos));
                            match modifiers {
                                KeyModifiers::ALT => {
                                    commands::MappableCommand::dap_edit_log.execute(cxt)
                                }
                                _ => commands::MappableCommand::dap_edit_condition.execute(cxt),
                            };
                        }
                    }

                    cxt.editor.ensure_cursor_in_view(view_id);
                    return EventResult::Consumed(None);
                }
                EventResult::Ignored(None)
            }

            MouseEventKind::Up(MouseButton::Middle) => {
                let editor = &mut cxt.editor;
                if !config.middle_click_paste {
                    return EventResult::Ignored(None);
                }

                if modifiers == KeyModifiers::ALT {
                    commands::replace_selections_with_register(
                        cxt.editor,
                        config.mouse_yank_register,
                        cxt.count(),
                    );

                    return EventResult::Consumed(None);
                }

                if let Some((pos, view_id)) = pos_and_view(editor, row, column, true) {
                    let doc = doc_mut!(editor, &view!(editor, view_id).doc);
                    doc.set_selection(view_id, Selection::point(pos));
                    self.focus_view(cxt.editor, view_id);

                    commands::paste(
                        cxt.editor,
                        config.mouse_yank_register,
                        commands::Paste::Before,
                        cxt.count(),
                    );

                    return EventResult::Consumed(None);
                }

                EventResult::Ignored(None)
            }

            _ => EventResult::Ignored(None),
        }
    }
    fn on_next_key(
        &mut self,
        kind: OnKeyCallbackKind,
        ctx: &mut commands::Context,
        event: KeyEvent,
    ) -> bool {
        if let Some((on_next_key, kind_)) = self.on_next_key.take() {
            if kind == kind_ {
                on_next_key(ctx, event);
                true
            } else {
                self.on_next_key = Some((on_next_key, kind_));
                false
            }
        } else {
            false
        }
    }
}

impl Component for EditorView {
    fn handle_event(
        &mut self,
        event: &Event,
        context: &mut crate::compositor::Context,
    ) -> EventResult {
        let mut cx = commands::Context {
            editor: context.editor,
            count: None,
            register: None,
            callback: Vec::new(),
            on_next_key_callback: None,
            jobs: context.jobs,
        };

        match event {
            Event::Paste(contents) => {
                self.handle_non_key_input(&mut cx);
                cx.count = cx.editor.count;
                commands::paste_bracketed_value(&mut cx, contents.clone());
                cx.editor.count = None;

                let config = cx.editor.config();
                let mode = cx.editor.mode();
                let (view, doc) = current!(cx.editor);
                view.ensure_cursor_in_view(doc, config.scrolloff);

                // Store a history state if not in insert mode. Otherwise wait till we exit insert
                // to include any edits to the paste in the history state.
                if mode != Mode::Insert {
                    doc.append_changes_to_history(view);
                }

                EventResult::Consumed(None)
            }
            Event::Resize(_width, _height) => {
                // Ignore this event, we handle resizing just before rendering to screen.
                // Handling it here but not re-rendering will cause flashing
                EventResult::Consumed(None)
            }
            Event::Key(mut key) => {
                cx.editor.reset_idle_timer();
                canonicalize_key(&mut key);

                // clear status
                cx.editor.status_msg = None;

                if self.sidebar.focused
                    && self.sidebar.is_open()
                    && self.handle_sidebar_key(&mut cx, key)
                {
                    return EventResult::Consumed(None);
                }

                let mode = cx.editor.mode();

                if !self.on_next_key(OnKeyCallbackKind::PseudoPending, &mut cx, key) {
                    match mode {
                        Mode::Insert => {
                            // let completion swallow the event if necessary
                            let mut consumed = false;
                            if let Some(completion) = &mut self.completion {
                                let res = {
                                    // use a fake context here
                                    let mut cx = Context {
                                        editor: cx.editor,
                                        jobs: cx.jobs,
                                        scroll: None,
                                    };

                                    if let EventResult::Consumed(callback) =
                                        completion.handle_event(event, &mut cx)
                                    {
                                        consumed = true;
                                        Some(callback)
                                    } else if let EventResult::Consumed(callback) =
                                        completion.handle_event(&Event::Key(key!(Enter)), &mut cx)
                                    {
                                        Some(callback)
                                    } else {
                                        None
                                    }
                                };

                                if let Some(callback) = res {
                                    if callback.is_some() {
                                        // assume close_fn
                                        if let Some(cb) = self.clear_completion(cx.editor) {
                                            if consumed {
                                                cx.on_next_key_callback =
                                                    Some((cb, OnKeyCallbackKind::Fallback))
                                            } else {
                                                self.on_next_key =
                                                    Some((cb, OnKeyCallbackKind::Fallback));
                                            }
                                        }
                                    }
                                }
                            }

                            // if completion didn't take the event, we pass it onto commands
                            if !consumed {
                                self.insert_mode(&mut cx, key);

                                // record last_insert key
                                self.last_insert.1.push(InsertEvent::Key(key));
                            }
                        }
                        mode => self.command_mode(mode, &mut cx, key),
                    }
                }

                self.on_next_key = cx.on_next_key_callback.take();
                match self.on_next_key {
                    Some((_, OnKeyCallbackKind::PseudoPending)) => self.pseudo_pending.push(key),
                    _ => self.pseudo_pending.clear(),
                }

                // appease borrowck
                let callbacks = take(&mut cx.callback);

                // if the command consumed the last view, skip the render.
                // on the next loop cycle the Application will then terminate.
                if cx.editor.should_close() {
                    return EventResult::Ignored(None);
                }

                let config = cx.editor.config();
                let mode = cx.editor.mode();
                let (view, doc) = current!(cx.editor);

                view.ensure_cursor_in_view(doc, config.scrolloff);

                // Store a history state if not in insert mode. This also takes care of
                // committing changes when leaving insert mode.
                if mode != Mode::Insert {
                    doc.append_changes_to_history(view);
                }
                let callback = if callbacks.is_empty() {
                    None
                } else {
                    let callback: crate::compositor::Callback = Box::new(move |compositor, cx| {
                        for callback in callbacks {
                            callback(compositor, cx)
                        }
                    });
                    Some(callback)
                };

                EventResult::Consumed(callback)
            }

            Event::Mouse(event) => self.handle_mouse_event(event, &mut cx),
            Event::IdleTimeout => self.handle_idle_timeout(&mut cx),
            Event::FocusGained => {
                self.terminal_focused = true;
                EventResult::Consumed(None)
            }
            Event::FocusLost => {
                if context.editor.config().auto_save.focus_lost {
                    let options = commands::WriteAllOptions {
                        force: false,
                        write_scratch: false,
                        auto_format: false,
                        code_actions: false,
                    };
                    if let Err(e) = commands::typed::write_all_impl(context, options) {
                        context.editor.set_error(format!("{}", e));
                    }
                }
                self.terminal_focused = false;
                EventResult::Consumed(None)
            }
        }
    }

    fn render(&mut self, area: Rect, surface: &mut Surface, cx: &mut Context) {
        // clear with background color
        surface.set_style(area, cx.editor.theme.get("ui.background"));
        let config = cx.editor.config();

        let mut area = area;
        // Visibility follows `editor.sidebar`, but only reacts to
        // changes in it so a focus set by a command in the same frame
        // the config update lands is not lost.
        let open_cfg = config.sidebar;
        let should_open = match self.sidebar.config_open {
            None => {
                self.sidebar.config_open = Some(open_cfg);
                self.sidebar.visible_panel = open_cfg;
                open_cfg
            }
            Some(prev) if prev != open_cfg => {
                self.sidebar.config_open = Some(open_cfg);
                self.sidebar.visible_panel = open_cfg;
                if !open_cfg {
                    self.sidebar.focused = false;
                }
                open_cfg
            }
            Some(_) => self.sidebar.visible_panel,
        };
        if should_open {
            let root = helix_loader::find_workspace().0;
            if self.sidebar.root != root {
                self.sidebar.set_root(root);
            }
            let width = self.sidebar.width.min(area.width.saturating_sub(20));
            let sidebar_area = Rect::new(area.x, area.y, width, area.height);
            let sidebar = &mut self.sidebar;
            sidebar.render(sidebar_area, surface, cx.editor);
            area = Rect::new(area.x + width, area.y, area.width.saturating_sub(width), area.height);
        } else {
            self.sidebar.focused = false;
        }

        let use_bufferline = is_bufferline_visible(cx.editor);

        // The modern UI reserves a one cell margin around the editor area
        // for a rounded frame, so the frame never overwrites text. It
        // also keeps the statusline directly above the frame bottom
        // border instead of reserving a separate commandline row below
        // it. The prompt row then overlays the border row while active.
        let modern_ui = config.modern_ui && area.width > 4 && area.height > 4;
        let mut editor_area = if modern_ui {
            area
        } else {
            // -1 for commandline
            area.clip_bottom(1)
        };
        if use_bufferline {
            editor_area = editor_area.clip_top(1);
        }

        if modern_ui {
            editor_area = editor_area.inner(Margin::all(1));
        }
        let modern_frame = modern_ui.then(|| {
            Rect::new(
                editor_area.x.saturating_sub(1),
                editor_area.y.saturating_sub(1),
                editor_area.width.saturating_add(2),
                editor_area.height.saturating_add(2),
            )
        });

        // if the terminal size suddenly changed, we need to trigger a resize
        cx.editor.resize(editor_area);

        if use_bufferline {
            self.render_bufferline(cx.editor, area.with_height(1), surface);
        }

        let (indent_scopes, animate_indent): (
            Vec<(ViewId, Option<helix_view::document::IndentScope>)>,
            bool,
        ) = {
            let guides = &config.indent_guides;
            if guides.render && (guides.scope || guides.chunk) {
                (
                    cx.editor
                        .tree
                        .views()
                        .map(|(view, _)| {
                            let doc = cx.editor.document(view.doc).unwrap();
                            (view.id, doc.indent_scope(view.id))
                        })
                        .collect(),
                    guides.animate,
                )
            } else {
                (Vec::new(), false)
            }
        };

        let mut indent_animating = false;
        for (index, (view, is_focused)) in cx.editor.tree.views().enumerate() {
            let doc = cx.editor.document(view.doc).unwrap();
            let (scope_view, indent_scope) = indent_scopes
                .get(index)
                .copied()
                .unwrap_or((view.id, None));
            let progress = self.scope_progress(scope_view, indent_scope, animate_indent);
            indent_animating |= progress < 1.0;
            self.render_view(
                cx.editor,
                doc,
                view,
                area,
                surface,
                is_focused,
                indent_scope,
                progress,
            );
            if modern_ui {
                Self::render_modern_view_label(cx.editor, doc, view, is_focused, surface);
            }
        }

        if indent_animating {
            helix_event::request_redraw();
        }

        if let Some(frame) = modern_frame {
            let style = cx
                .editor
                .theme
                .try_get_exact("ui.modern-frame")
                .unwrap_or_else(|| cx.editor.theme.get("ui.window"));
            Self::render_modern_frame(frame, surface, style);
        }

        if config.auto_info {
            if let Some(mut info) = cx.editor.autoinfo.take() {
                info.render(area, surface, cx);
                cx.editor.autoinfo = Some(info)
            }
        }

        let key_width = 15u16; // for showing pending keys
        let mut status_msg_width = 0;

        // render status msg
        if let Some((status_msg, severity)) = &cx.editor.status_msg {
            status_msg_width = status_msg.width();
            use helix_view::editor::Severity;
            let style = if *severity == Severity::Error {
                cx.editor.theme.get("error")
            } else {
                cx.editor.theme.get("ui.text")
            };

            if modern_ui {
                // The status message row is the frame bottom border row
                // in modern mode. Clear it first so the text does not
                // land on top of the border dashes.
                surface.clear_with(
                    Rect::new(
                        area.x,
                        area.y + area.height.saturating_sub(1),
                        area.width,
                        1,
                    ),
                    cx.editor.theme.get("ui.background"),
                );
            }
            surface.set_string(
                area.x,
                area.y + area.height.saturating_sub(1),
                status_msg,
                style,
            );
        }

        if area.width.saturating_sub(status_msg_width as u16) > key_width {
            let mut disp = String::new();
            if let Some(count) = cx.editor.count {
                disp.push_str(&count.to_string())
            }
            for key in self.keymaps.pending() {
                disp.push_str(&key.key_sequence_format());
            }
            for key in &self.pseudo_pending {
                disp.push_str(&key.key_sequence_format());
            }
            let style = cx.editor.theme.get("ui.text");
            let macro_width = if cx.editor.macro_recording.is_some() {
                3
            } else {
                0
            };
            let restricted = workspace_trust_indicator_visible(cx.editor);
            let trust_width = if restricted { 3 } else { 0 };
            surface.set_string(
                area.x
                    + area
                        .width
                        .saturating_sub(key_width + macro_width + trust_width),
                area.y + area.height.saturating_sub(1),
                disp.get(disp.len().saturating_sub(key_width as usize)..)
                    .unwrap_or(&disp),
                style,
            );
            if restricted {
                let style = style
                    .fg(helix_view::graphics::Color::Yellow)
                    .add_modifier(Modifier::BOLD);
                surface.set_string(
                    area.x
                        .saturating_add(area.width.saturating_sub(3 + macro_width)),
                    area.y + area.height.saturating_sub(1),
                    "[⚠]",
                    style,
                );
            }
            if let Some((reg, _)) = cx.editor.macro_recording {
                let disp = format!("[{}]", reg);
                let style = style
                    .fg(helix_view::graphics::Color::Yellow)
                    .add_modifier(Modifier::BOLD);
                surface.set_string(
                    area.x + area.width.saturating_sub(3),
                    area.y + area.height.saturating_sub(1),
                    &disp,
                    style,
                );
            }
        }

        if let Some(completion) = self.completion.as_mut() {
            completion.render(area, surface, cx);
        }
    }

    fn cursor(&self, _area: Rect, editor: &Editor) -> (Option<Position>, CursorKind) {
        match editor.cursor() {
            // all block cursors are drawn manually
            (pos, CursorKind::Block) => {
                if self.terminal_focused {
                    (pos, CursorKind::Hidden)
                } else {
                    // use terminal cursor when terminal loses focus
                    (pos, CursorKind::Underline)
                }
            }
            cursor => cursor,
        }
    }
}

#[derive(Debug, Default)]
struct BufferLineInfo {
    visible_buffers: Vec<BufferInfo>,
}

impl BufferLineInfo {
    fn clear(&mut self) {
        self.visible_buffers.clear();
    }

    fn add_buffer_info(&mut self, document_id: DocumentId, columns: std::ops::Range<u16>) {
        self.visible_buffers.push(BufferInfo {
            document_id,
            columns,
        });
    }

    fn get_clicked_buffer(&self, column: u16) -> Option<&BufferInfo> {
        self.visible_buffers
            .iter()
            .find(|cell| cell.columns.contains(&column))
    }
}

#[derive(Debug)]
struct BufferInfo {
    document_id: DocumentId,
    // The bufferline column span used to show the document name
    columns: std::ops::Range<u16>,
}

fn is_bufferline_visible(editor: &Editor) -> bool {
    use helix_view::editor::BufferLine;
    let config = editor.config();

    match config.bufferline {
        BufferLine::Always => true,
        BufferLine::Multiple => editor.documents.len() > 1,
        BufferLine::Never => false,
    }
}

fn canonicalize_key(key: &mut KeyEvent) {
    if let KeyEvent {
        code: KeyCode::Char(_),
        modifiers: _,
    } = key
    {
        key.modifiers.remove(KeyModifiers::SHIFT)
    }
}
