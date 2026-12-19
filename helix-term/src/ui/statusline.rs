use helix_core::indent::IndentStyle;
use helix_core::{coords_at_pos, encoding, unicode::width::UnicodeWidthStr, Position};
use helix_lsp::lsp::DiagnosticSeverity;
use helix_view::document::DEFAULT_LANGUAGE_NAME;
use helix_view::icons::ICONS;
use helix_view::{
    document::{Mode, SCRATCH_BUFFER_NAME},
    graphics::{Modifier, Rect},
    theme::Style,
    Document, Editor, View,
};

use crate::ui::ProgressSpinners;

use helix_view::editor::StatusLineElement as StatusLineElementID;
use tui::buffer::Buffer as Surface;
use tui::text::{Span, Spans};

pub struct RenderContext<'a> {
    pub editor: &'a Editor,
    pub doc: &'a Document,
    pub view: &'a View,
    pub focused: bool,
    pub spinners: &'a ProgressSpinners,
    pub parts: RenderBuffer<'a>,
}

impl<'a> RenderContext<'a> {
    pub fn new(
        editor: &'a Editor,
        doc: &'a Document,
        view: &'a View,
        focused: bool,
        spinners: &'a ProgressSpinners,
    ) -> Self {
        RenderContext {
            editor,
            doc,
            view,
            focused,
            spinners,
            parts: RenderBuffer::default(),
        }
    }
}

#[derive(Default)]
pub struct RenderBuffer<'a> {
    pub left: Spans<'a>,
    pub center: Spans<'a>,
    pub right: Spans<'a>,
}

pub fn render(context: &mut RenderContext, viewport: Rect, surface: &mut Surface) {
    let base_style = if context.focused {
        context.editor.theme.get("ui.statusline")
    } else {
        context.editor.theme.get("ui.statusline.inactive")
    };

    surface.set_style(viewport.with_height(1), base_style);

    let config = context.editor.config();
    let modern = config.modern_ui && context.focused;

    if modern {
        render_modern(context, viewport, surface, base_style);
        return;
    }

    for element_id in &config.statusline.left {
        let element_style = statusline_style(context, &element_id.to_string());
        let render = get_render_function(*element_id);
        (render)(context, |context, span| {
            append(&mut context.parts.left, span, element_style)
        });
    }

    surface.set_spans(
        viewport.x,
        viewport.y,
        &context.parts.left,
        context.parts.left.width() as u16,
    );

    for element_id in &config.statusline.right {
        let element_style = statusline_style(context, &element_id.to_string());
        let render = get_render_function(*element_id);
        (render)(context, |context, span| {
            append(&mut context.parts.right, span, element_style)
        })
    }

    surface.set_spans(
        viewport.x
            + viewport
                .width
                .saturating_sub(context.parts.right.width() as u16),
        viewport.y,
        &context.parts.right,
        context.parts.right.width() as u16,
    );

    for element_id in &config.statusline.center {
        let element_style = statusline_style(context, &element_id.to_string());
        let render = get_render_function(*element_id);
        (render)(context, |context, span| {
            append(&mut context.parts.center, span, element_style)
        })
    }

    let spacing = 1u16;
    let edge_width = context.parts.left.width().max(context.parts.right.width()) as u16;
    let center_max_width = viewport.width.saturating_sub(2 * edge_width + 2 * spacing);
    let center_width = center_max_width.min(context.parts.center.width() as u16);

    surface.set_spans(
        viewport.x + viewport.width / 2 - center_width / 2,
        viewport.y,
        &context.parts.center,
        center_width,
    );
}

fn collect_group<'a>(context: &mut RenderContext<'a>, element_id: StatusLineElementID) -> Spans<'a> {
    let element_style = statusline_style(context, &element_id.to_string());
    let saved = std::mem::take(&mut context.parts.left);
    let render = get_render_function(element_id);
    (render)(context, |context, span| {
        append(&mut context.parts.left, span, element_style)
    });
    std::mem::replace(&mut context.parts.left, saved)
}

fn group_bg(spans: &Spans<'_>, fallback: Style) -> Option<helix_view::graphics::Color> {
    spans
        .0
        .iter()
        .find_map(|span| span.style.bg)
        .or(fallback.bg)
}

fn push_spans<'a>(dest: &mut Spans<'a>, src: Spans<'a>) {
    dest.0.extend(src.0);
}

fn sep_style(
    fg: helix_view::graphics::Color,
    bg: Option<helix_view::graphics::Color>,
) -> Style {
    let mut style = Style::default().fg(fg);
    if let Some(bg) = bg {
        style = style.bg(bg);
    }
    style
}

/// Turn a group into a solid colored chip when it has no background that
/// differs from the bar, by swapping its foreground to background. This
/// mirrors the mode chip treatment so file name and file type read as
/// colored blocks on themes that only define foreground colors.
fn ensure_chip_bg(spans: &mut Spans<'_>, bar_bg: Option<helix_view::graphics::Color>) {
    if let Some(bg) = spans.0.iter().find_map(|span| span.style.bg) {
        if Some(bg) != bar_bg {
            return;
        }
    }
    let Some(chip) = spans.0.iter().find_map(|span| span.style.fg) else {
        return;
    };
    for span in &mut spans.0 {
        span.style.bg = Some(chip);
        span.style.fg = bar_bg;
    }
}

fn render_modern<'a>(
    context: &mut RenderContext<'a>,
    viewport: Rect,
    surface: &mut Surface,
    base_style: Style,
) {
    let config = context.editor.config();
    let bar_bg = base_style.bg;

    let mut left_groups: Vec<(StatusLineElementID, Spans<'a>)> = Vec::new();
    for element_id in &config.statusline.left {
        let group = collect_group(context, *element_id);
        if group.width() > 0 {
            left_groups.push((*element_id, group));
        }
    }

    let mut right_groups: Vec<(StatusLineElementID, Spans<'a>)> = Vec::new();
    for element_id in &config.statusline.right {
        let group = collect_group(context, *element_id);
        if group.width() > 0 {
            right_groups.push((*element_id, group));
        }
    }

    // Center elements join the left chip cluster in modern mode. The
    // classic UI centers them across the bar, which leaves a large
    // empty gap around a lone file name.
    for element_id in &config.statusline.center {
        let group = collect_group(context, *element_id);
        if group.width() > 0 {
            left_groups.push((*element_id, group));
        }
    }

    // Left: contiguous powerline segments. The separator between two
    // segments takes the left segment color as foreground and the right
    // segment color as background, so colored blocks (mode, file name)
    // flow into each other without bar-colored gaps.
    let mut prev_bg: Option<helix_view::graphics::Color> = None;
    for (element_id, mut group) in left_groups {
        if matches!(
            element_id,
            StatusLineElementID::FileName
                | StatusLineElementID::FileBaseName
                | StatusLineElementID::FileAbsolutePath
                | StatusLineElementID::LineNumbers
        ) {
            ensure_chip_bg(&mut group, bar_bg);
        }
        let bg = group_bg(&group, base_style);
        if let Some(prev) = prev_bg {
            if bg != Some(prev) {
                let sep_style = sep_style(prev, bg.or(bar_bg));
                append(
                    &mut context.parts.left,
                    Span::styled("", sep_style),
                    Style::default(),
                );
            }
        }
        push_spans(&mut context.parts.left, group);
        prev_bg = bg;
    }
    if let Some(prev) = prev_bg {
        if Some(prev) != bar_bg {
            append(
                &mut context.parts.left,
                Span::styled("", sep_style(prev, bar_bg)),
                Style::default(),
            );
        }
    }

    // Right: mirrored segments. The leading edge of the cluster uses the
    // opposite slant () to the left segments, like a chip facing inwards.
    let mut prev_bg: Option<helix_view::graphics::Color> = bar_bg;
    let mut first = true;
    for (element_id, mut group) in right_groups {
        if matches!(
            element_id,
            StatusLineElementID::FileType
                | StatusLineElementID::LineNumbers
                | StatusLineElementID::FileName
                | StatusLineElementID::FileBaseName
                | StatusLineElementID::FileAbsolutePath
        ) {
            ensure_chip_bg(&mut group, bar_bg);
        }
        let bg = group_bg(&group, base_style);
        if first {
            if let Some(cur) = bg {
                if Some(cur) != bar_bg {
                    append(
                        &mut context.parts.right,
                        Span::styled("", sep_style(cur, bar_bg)),
                        Style::default(),
                    );
                }
            }
        } else if bg != prev_bg {
            if let (Some(prev), Some(cur)) = (prev_bg, bg.or(bar_bg)) {
                if prev != cur {
                    append(
                        &mut context.parts.right,
                        Span::styled("", sep_style(prev, Some(cur))),
                        Style::default(),
                    );
                }
            }
        }
        push_spans(&mut context.parts.right, group);
        prev_bg = bg;
        first = false;
    }
    if let Some(prev) = prev_bg {
        if Some(prev) != bar_bg {
            append(
                &mut context.parts.right,
                Span::styled("", sep_style(prev, bar_bg)),
                Style::default(),
            );
        }
    }

    surface.set_spans(
        viewport.x,
        viewport.y,
        &context.parts.left,
        context.parts.left.width() as u16,
    );

    surface.set_spans(
        viewport.x
            + viewport
                .width
                .saturating_sub(context.parts.right.width() as u16),
        viewport.y,
        &context.parts.right,
        context.parts.right.width() as u16,
    );

}

fn append<'a>(buffer: &mut Spans<'a>, mut span: Span<'a>, base_style: Style) {
    span.style = base_style.patch(span.style);
    buffer.0.push(span);
}

fn get_render_function<'a, F>(element_id: StatusLineElementID) -> impl Fn(&mut RenderContext<'a>, F)
where
    F: Fn(&mut RenderContext<'a>, Span<'a>) + Copy,
{
    match element_id {
        helix_view::editor::StatusLineElement::Logo => render_logo,
        helix_view::editor::StatusLineElement::Mode => render_mode,
        helix_view::editor::StatusLineElement::Spinner => render_lsp_spinner,
        helix_view::editor::StatusLineElement::FileBaseName => render_file_base_name,
        helix_view::editor::StatusLineElement::FileName => render_file_name,
        helix_view::editor::StatusLineElement::FileAbsolutePath => render_file_absolute_path,
        helix_view::editor::StatusLineElement::FileModificationIndicator => {
            render_file_modification_indicator
        }
        helix_view::editor::StatusLineElement::ReadOnlyIndicator => render_read_only_indicator,
        helix_view::editor::StatusLineElement::FileEncoding => render_file_encoding,
        helix_view::editor::StatusLineElement::FileLineEnding => render_file_line_ending,
        helix_view::editor::StatusLineElement::FileIndentStyle => render_file_indent_style,
        helix_view::editor::StatusLineElement::FileType => render_file_type,
        helix_view::editor::StatusLineElement::Diagnostics => render_diagnostics,
        helix_view::editor::StatusLineElement::WorkspaceDiagnostics => render_workspace_diagnostics,
        helix_view::editor::StatusLineElement::Selections => render_selections,
        helix_view::editor::StatusLineElement::PrimarySelectionLength => {
            render_primary_selection_length
        }
        helix_view::editor::StatusLineElement::Position => render_position,
        helix_view::editor::StatusLineElement::PositionPercentage => render_position_percentage,
        helix_view::editor::StatusLineElement::TotalLineNumbers => render_total_line_numbers,
        helix_view::editor::StatusLineElement::LineNumbers => render_line_numbers,
        helix_view::editor::StatusLineElement::Separator => render_separator,
        helix_view::editor::StatusLineElement::Spacer => render_spacer,
        helix_view::editor::StatusLineElement::VersionControl => render_version_control,
        helix_view::editor::StatusLineElement::Register => render_register,
        helix_view::editor::StatusLineElement::CurrentWorkingDirectory => render_cwd,
        helix_view::editor::StatusLineElement::CodeActionHint => render_code_action_hint,
    }
}

fn statusline_style(context: &RenderContext, scope: &str) -> Style {
    let scope = if context.focused {
        format!("ui.statusline.{scope}")
    } else {
        format!("ui.statusline.inactive.{scope}")
    };

    let config = context.editor.config();

    if config.color_modes {
        context.editor.theme.get(&scope)
    } else {
        Style::default()
    }
}

fn render_logo<'a, F>(_context: &mut RenderContext<'a>, _write: F)
where
    F: Fn(&mut RenderContext<'a>, Span<'a>) + Copy,
{
    // The logo element is kept for config compatibility but renders
    // nothing; the mode chip alone anchors the left side.
}

fn render_mode<'a, F>(context: &mut RenderContext<'a>, write: F)
where
    F: Fn(&mut RenderContext<'a>, Span<'a>) + Copy,
{
    let visible = context.focused;
    let config = context.editor.config();
    let modenames = &config.statusline.mode;
    let mode_str = match context.editor.mode() {
        Mode::Insert => &modenames.insert,
        Mode::Select => &modenames.select,
        Mode::Normal => &modenames.normal,
    };
    let display = if config.modern_ui {
        let icon = match context.editor.mode() {
            Mode::Insert => "󰏫",
            Mode::Select => "󰒉",
            Mode::Normal => "󰋜",
        };
        format!("{icon} {mode_str}")
    } else {
        mode_str.clone()
    };
    let content = if visible {
        format!(" {display} ")
    } else {
        " ".repeat(display.width() + 2)
    };
    let mut style = if visible && (config.color_modes || config.modern_ui) {
        match context.editor.mode() {
            Mode::Insert => context.editor.theme.get("ui.statusline.insert"),
            Mode::Select => context.editor.theme.get("ui.statusline.select"),
            Mode::Normal => context.editor.theme.get("ui.statusline.normal"),
        }
    } else {
        Style::default()
    };
    if visible && config.modern_ui {
        style = style.add_modifier(Modifier::BOLD | Modifier::ITALIC);
        // The mode chip is the text with one fully colored padding cell
        // on each side, so the mode reads as a colored block even when
        // the theme style has no distinct background. Swap foreground
        // and background when it does not.
        let bar_bg = context.editor.theme.get("ui.statusline").bg;
        let chip_style = if style.bg.is_some() && style.bg != bar_bg {
            style
        } else if let Some(fg) = style.fg {
            Style {
                fg: bar_bg,
                bg: Some(fg),
                ..style
            }
        } else {
            style
        };
        write(context, Span::styled(format!(" {mode_str} "), chip_style));
        return;
    }
    write(context, Span::styled(content, style));
}

fn render_lsp_spinner<'a, F>(context: &mut RenderContext<'a>, write: F)
where
    F: Fn(&mut RenderContext<'a>, Span<'a>) + Copy,
{
    write(
        context,
        context
            .doc
            .language_servers()
            .find_map(|srv| {
                context
                    .spinners
                    .get(srv.id())
                    .and_then(|spinner| spinner.frame())
            })
            // Even if there's no spinner; reserve its space to avoid elements frequently shifting.
            .unwrap_or(" ")
            .into(),
    );
}

fn render_diagnostics<'a, F>(context: &mut RenderContext<'a>, write: F)
where
    F: Fn(&mut RenderContext<'a>, Span<'a>) + Copy,
{
    use helix_core::diagnostic::Severity;
    let _doc = context.doc;
    let (hints, info, warnings, errors) =
        context
            .doc
            .diagnostics()
            .iter()
            .fold((0, 0, 0, 0), |mut counts, diag| {
                match diag.severity {
                    Some(Severity::Hint) | None => counts.0 += 1,
                    Some(Severity::Info) => counts.1 += 1,
                    Some(Severity::Warning) => counts.2 += 1,
                    Some(Severity::Error) => counts.3 += 1,
                }
                counts
            });

    let icons = ICONS.load();

    for severity in &context.editor.config().statusline.diagnostics {
        match severity {
            Severity::Hint if hints > 0 => {
                write(
                    context,
                    Span::styled(
                        icons.diagnostic().hint().to_string(),
                        context.editor.theme.get("hint"),
                    ),
                );
                write(context, Span::raw(format!(" {hints}")));
            }
            Severity::Info if info > 0 => {
                write(
                    context,
                    Span::styled(
                        icons.diagnostic().info().to_string(),
                        context.editor.theme.get("info"),
                    ),
                );
                write(context, Span::raw(format!(" {info}")));
            }
            Severity::Warning if warnings > 0 => {
                write(
                    context,
                    Span::styled(
                        icons.diagnostic().warning().to_string(),
                        context.editor.theme.get("warning"),
                    ),
                );
                write(context, Span::raw(format!(" {warnings}")));
            }
            Severity::Error if errors > 0 => {
                write(
                    context,
                    Span::styled(
                        icons.diagnostic().error().to_string(),
                        context.editor.theme.get("error"),
                    ),
                );
                write(context, Span::raw(format!(" {errors}")));
            }
            _ => {}
        }
    }
}

fn render_workspace_diagnostics<'a, F>(context: &mut RenderContext<'a>, write: F)
where
    F: Fn(&mut RenderContext<'a>, Span<'a>) + Copy,
{
    use helix_core::diagnostic::Severity;

    let (hint, info, warning, error) = context.editor.diagnostics.values().flatten().fold(
        (0u32, 0u32, 0u32, 0u32),
        |mut counts, (diagnostic, _)| {
            match diagnostic.severity {
                // PERF:
                // For large workspace diagnostics, this loop can be very tight.
                //
                // Most often the diagnostics will be for warnings and errors.
                // Errors should tend to be fixed fast, leaving warnings as the
                // most common.
                Some(DiagnosticSeverity::WARNING) => counts.2 += 1,
                Some(DiagnosticSeverity::ERROR) => counts.3 += 1,
                Some(DiagnosticSeverity::HINT) => counts.0 += 1,
                Some(DiagnosticSeverity::INFORMATION) => counts.1 += 1,
                // Fallback to `hint`.
                _ => counts.0 += 1,
            }
            counts
        },
    );

    let config = context.editor.config();

    let diagnostics = config.statusline.workspace_diagnostics.as_slice();

    // Avoid showing the ` W ` if no diagnostic counts will be shown.
    if !diagnostics.iter().any(|severity| match severity {
        Severity::Hint => hint != 0,
        Severity::Info => info != 0,
        Severity::Warning => warning != 0,
        Severity::Error => error != 0,
    }) {
        return;
    }

    let icons = ICONS.load();

    let icon = icons.ui().workspace();
    // Special case when the `workspace` is set to `""`:
    //     - This will remove the default ` W ` so that the rest of the icons are spaced correctly.
    if !icon.is_empty() {
        write(context, Span::from(icon));
    }

    for severity in diagnostics {
        match severity {
            Severity::Hint if hint > 0 => {
                write(
                    context,
                    Span::styled(
                        icons.diagnostic().hint().to_string(),
                        context.editor.theme.get("hint"),
                    ),
                );
                write(context, Span::raw(format!(" {hint}")));
            }
            Severity::Info if info > 0 => {
                write(
                    context,
                    Span::styled(
                        icons.diagnostic().info().to_string(),
                        context.editor.theme.get("info"),
                    ),
                );
                write(context, Span::raw(format!(" {info}")));
            }
            Severity::Warning if warning > 0 => {
                write(
                    context,
                    Span::styled(
                        icons.diagnostic().warning().to_string(),
                        context.editor.theme.get("warning"),
                    ),
                );
                write(context, Span::raw(format!(" {warning}")));
            }
            Severity::Error if error > 0 => {
                write(
                    context,
                    Span::styled(
                        icons.diagnostic().error().to_string(),
                        context.editor.theme.get("error"),
                    ),
                );
                write(context, Span::raw(format!(" {error}")));
            }
            _ => {}
        }
    }
}

fn render_selections<'a, F>(context: &mut RenderContext<'a>, write: F)
where
    F: Fn(&mut RenderContext<'a>, Span<'a>) + Copy,
{
    let selection = context.doc.selection(context.view.id);
    let count = selection.len();
    write(
        context,
        if count == 1 {
            " 1 sel ".into()
        } else {
            format!(" {}/{count} sels ", selection.primary_index() + 1).into()
        },
    );
}

fn render_primary_selection_length<'a, F>(context: &mut RenderContext<'a>, write: F)
where
    F: Fn(&mut RenderContext<'a>, Span<'a>) + Copy,
{
    let tot_sel = context.doc.selection(context.view.id).primary().len();
    write(
        context,
        format!(" {} char{} ", tot_sel, if tot_sel == 1 { "" } else { "s" }).into(),
    );
}

fn get_position(context: &RenderContext) -> Position {
    coords_at_pos(
        context.doc.text().slice(..),
        context
            .doc
            .selection(context.view.id)
            .primary()
            .cursor(context.doc.text().slice(..)),
    )
}

fn render_position<'a, F>(context: &mut RenderContext<'a>, write: F)
where
    F: Fn(&mut RenderContext<'a>, Span<'a>) + Copy,
{
    let position = get_position(context);
    write(
        context,
        format!(" {}:{} ", position.row + 1, position.col + 1).into(),
    );
}

fn render_total_line_numbers<'a, F>(context: &mut RenderContext<'a>, write: F)
where
    F: Fn(&mut RenderContext<'a>, Span<'a>) + Copy,
{
    let total_line_numbers = context.doc.text().len_lines();

    write(context, format!(" {} ", total_line_numbers).into());
}

fn render_line_numbers<'a, F>(context: &mut RenderContext<'a>, write: F)
where
    F: Fn(&mut RenderContext<'a>, Span<'a>) + Copy,
{
    let position = get_position(context);
    let total = context.doc.text().len_lines();
    write(context, format!(" {}/{} ", position.row + 1, total).into());
}

fn render_position_percentage<'a, F>(context: &mut RenderContext<'a>, write: F)
where
    F: Fn(&mut RenderContext<'a>, Span<'a>) + Copy,
{
    let position = get_position(context);
    let maxrows = context.doc.text().len_lines();
    write(
        context,
        format!(" {}% ", (position.row + 1) * 100 / maxrows).into(),
    );
}

fn render_file_encoding<'a, F>(context: &mut RenderContext<'a>, write: F)
where
    F: Fn(&mut RenderContext<'a>, Span<'a>) + Copy,
{
    let enc = context.doc.encoding();

    if enc != encoding::UTF_8 {
        write(context, format!(" {} ", enc.name()).into());
    }
}

fn render_file_line_ending<'a, F>(context: &mut RenderContext<'a>, write: F)
where
    F: Fn(&mut RenderContext<'a>, Span<'a>) + Copy,
{
    use helix_core::LineEnding::*;
    let line_ending = match context.doc.line_ending {
        Crlf => "CRLF",
        LF => "LF",
        #[cfg(feature = "unicode-lines")]
        VT => "VT", // U+000B -- VerticalTab
        #[cfg(feature = "unicode-lines")]
        FF => "FF", // U+000C -- FormFeed
        #[cfg(feature = "unicode-lines")]
        CR => "CR", // U+000D -- CarriageReturn
        #[cfg(feature = "unicode-lines")]
        Nel => "NEL", // U+0085 -- NextLine
        #[cfg(feature = "unicode-lines")]
        LS => "LS", // U+2028 -- Line Separator
        #[cfg(feature = "unicode-lines")]
        PS => "PS", // U+2029 -- ParagraphSeparator
    };

    write(context, format!(" {} ", line_ending).into());
}

fn render_file_type<'a, F>(context: &mut RenderContext<'a>, write: F)
where
    F: Fn(&mut RenderContext<'a>, Span<'a>) + Copy,
{
    let theme = context.editor.theme.clone();
    let icons = ICONS.load();

    let doc = context.doc;
    let lang = doc
        .language_name()
        .unwrap_or(DEFAULT_LANGUAGE_NAME)
        .to_string();
    let path = doc.path().map(|p| p.to_path_buf());

    if let Some(file) = icons.fs().file() {
        if let Some(path) = &path {
            let icon = file.get_with_style_or_default(path, &theme);
            write(context, Span::from(icon));
        }
    } else {
        write(context, Span::from(format!(" {lang} ")));
    }
}

fn render_file_name<'a, F>(context: &mut RenderContext<'a>, write: F)
where
    F: Fn(&mut RenderContext<'a>, Span<'a>) + Copy,
{
    let title = {
        let rel_path = context.doc.relative_path();
        let path = rel_path
            .as_ref()
            .map(|p| p.to_string_lossy())
            .unwrap_or_else(|| SCRATCH_BUFFER_NAME.into());
        format!(" {} ", path)
    };

    write(context, title.into());
}

fn render_file_absolute_path<'a, F>(context: &mut RenderContext<'a>, write: F)
where
    F: Fn(&mut RenderContext<'a>, Span<'a>) + Copy,
{
    let title = {
        let path = context
            .doc
            .path()
            .as_ref()
            .map_or_else(|| SCRATCH_BUFFER_NAME.into(), |p| p.to_string_lossy());
        format!(" {} ", path)
    };

    write(context, title.into());
}

fn render_file_modification_indicator<'a, F>(context: &mut RenderContext<'a>, write: F)
where
    F: Fn(&mut RenderContext<'a>, Span<'a>) + Copy,
{
    if context.doc.is_modified() {
        let icons = ICONS.load();
        let icon = icons.ui().indicator().modified();
        write(context, Span::from(icon));
    } else {
        write(context, Span::from("   "));
    }
}

fn render_read_only_indicator<'a, F>(context: &mut RenderContext<'a>, write: F)
where
    F: Fn(&mut RenderContext<'a>, Span<'a>) + Copy,
{
    if context.doc.readonly {
        let icons = ICONS.load();
        let icon = icons.ui().indicator().readonly();
        write(context, Span::from(icon));
    } else {
        write(context, Span::from(""));
    }
}

fn render_file_base_name<'a, F>(context: &mut RenderContext<'a>, write: F)
where
    F: Fn(&mut RenderContext<'a>, Span<'a>) + Copy,
{
    let title = {
        let rel_path = context.doc.relative_path();
        let path = rel_path
            .as_ref()
            .and_then(|p| p.file_name().map(|s| s.to_string_lossy()))
            .unwrap_or_else(|| SCRATCH_BUFFER_NAME.into());
        format!(" {} ", path)
    };

    write(context, title.into());
}

fn render_separator<'a, F>(context: &mut RenderContext<'a>, write: F)
where
    F: Fn(&mut RenderContext<'a>, Span<'a>) + Copy,
{
    let style = context.editor.theme.get("ui.statusline.separator");
    let icons = ICONS.load();
    let icon = icons.ui().statusline().separator();
    write(context, Span::styled(icon.to_string(), style));
}

fn render_spacer<'a, F>(context: &mut RenderContext<'a>, write: F)
where
    F: Fn(&mut RenderContext<'a>, Span<'a>) + Copy,
{
    write(context, " ".into());
}

fn render_version_control<'a, F>(context: &mut RenderContext<'a>, write: F)
where
    F: Fn(&mut RenderContext<'a>, Span<'a>) + Copy,
{
    let head = context.doc.version_control_head().unwrap_or_default();
    if !head.is_empty() {
        let icons = ICONS.load();

        let theme = context.editor.theme.as_ref();
        let style = theme
            .try_get_exact("ui.statusline.version-control")
            .unwrap_or_default();

        if let Some(icon) = icons.vcs().branch() {
            let base = theme
                .try_get_exact("ui.statusline.version-control.branch")
                .unwrap_or(style);

            write(
                context,
                Span::styled(icon.to_string(), base.patch(icon.style())),
            );

            write(context, Span::styled(format!("{head} "), style));
        } else {
            write(context, Span::styled(format!(" {head} "), style));
        }
    }
}

fn render_register<'a, F>(context: &mut RenderContext<'a>, write: F)
where
    F: Fn(&mut RenderContext<'a>, Span<'a>) + Copy,
{
    if let Some(reg) = context.editor.selected_register {
        write(context, format!(" reg={} ", reg).into())
    }
}

fn render_file_indent_style<'a, F>(context: &mut RenderContext<'a>, write: F)
where
    F: Fn(&mut RenderContext<'a>, Span<'a>) + Copy,
{
    let style = context.doc.indent_style;

    write(
        context,
        match style {
            IndentStyle::Tabs => " tabs ".into(),
            IndentStyle::Spaces(indent) => {
                format!(" {} space{} ", indent, if indent == 1 { "" } else { "s" }).into()
            }
        },
    );
}

fn render_cwd<'a, F>(context: &mut RenderContext<'a>, write: F)
where
    F: Fn(&mut RenderContext<'a>, Span<'a>) + Copy,
{
    let cwd = helix_stdx::env::current_working_dir();
    let cwd = cwd
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .to_string();
    write(context, cwd.into())
}

fn render_code_action_hint<'a, F>(context: &mut RenderContext<'a>, write: F)
where
    F: Fn(&mut RenderContext<'a>, Span<'a>) + Copy,
{
    if context.focused && context.doc.code_action_hints(context.view.id) {
        write(context, " ⋮ ".into())
    }
}
