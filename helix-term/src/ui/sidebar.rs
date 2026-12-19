use std::collections::HashSet;
use std::path::{Path, PathBuf};

use helix_core::unicode::width::{UnicodeWidthChar, UnicodeWidthStr};
use helix_view::{
    graphics::{Modifier, Rect, Style},
    icons::ICONS,
    Editor,
};
use tui::buffer::Buffer as Surface;

#[derive(Debug, Clone)]
struct Entry {
    path: PathBuf,
    name: String,
    depth: usize,
    is_dir: bool,
    expanded: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PromptKind {
    None,
    CreateFile { dir: PathBuf },
    CreateDir { dir: PathBuf },
    Rename { path: PathBuf },
    Delete { path: PathBuf },
}

#[derive(Debug)]
pub struct Sidebar {
    pub root: PathBuf,
    entries: Vec<Entry>,
    visible: Vec<usize>,
    selected: usize,
    scroll: usize,
    pub width: u16,
    pub visible_panel: bool,
    pub config_open: Option<bool>,
    pub focused: bool,
    pub prompt: PromptKind,
    pub input: String,
    pub message: Option<(String, bool)>,
    last_height: usize,
    frame_count: u64,
    dot_modified: HashSet<PathBuf>,
    dot_broken: HashSet<PathBuf>,
}

impl Sidebar {
    pub fn new(root: PathBuf) -> Self {
        let mut sidebar = Self {
            root,
            entries: Vec::new(),
            visible: Vec::new(),
            selected: 0,
            scroll: 0,
            width: 32,
            visible_panel: false,
            config_open: None,
            focused: false,
            prompt: PromptKind::None,
            input: String::new(),
            message: None,
            last_height: 10,
            frame_count: 0,
            dot_modified: HashSet::new(),
            dot_broken: HashSet::new(),
        };
        sidebar.reload();
        sidebar
    }

    pub fn is_open(&self) -> bool {
        self.visible_panel
    }

    pub fn prompt_active(&self) -> bool {
        self.prompt != PromptKind::None
    }

    pub fn toggle(&mut self) {
        self.visible_panel = !self.visible_panel;
        if !self.visible_panel {
            self.focused = false;
            self.cancel_prompt();
        }
        if self.visible_panel && self.entries.is_empty() {
            self.reload();
        }
    }

    pub fn set_root(&mut self, root: PathBuf) {
        if root != self.root {
            self.root = root;
            self.reload();
        }
    }

    pub fn reload(&mut self) {
        self.entries.clear();
        self.visible.clear();
        let root = self.root.clone();
        self.load_dir(&root, 0);
        self.rebuild_visible();
        if self.selected >= self.visible.len() {
            self.selected = self.visible.len().saturating_sub(1);
        }
    }

    /// Reload from disk keeping expanded directories and the selection.
    pub fn reload_preserving(&mut self) {
        let expanded: HashSet<PathBuf> = self
            .entries
            .iter()
            .filter(|e| e.is_dir && e.expanded)
            .map(|e| e.path.clone())
            .collect();
        let selected_path = self.selected_path();
        self.reload();
        let mut dirs: Vec<PathBuf> = expanded.into_iter().collect();
        dirs.sort_by_key(|p| p.components().count());
        for dir in dirs {
            if let Some(idx) = self.entries.iter().position(|e| e.path == dir && e.is_dir && !e.expanded) {
                self.expand_at(idx);
            }
        }
        self.rebuild_visible();
        if let Some(path) = selected_path {
            self.select_path(&path);
        }
    }

    fn load_dir(&mut self, dir: &Path, depth: usize) {
        for (path, is_dir) in read_dir_items(dir) {
            let name = path
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default();
            self.entries.push(Entry {
                path,
                name,
                depth,
                is_dir,
                expanded: false,
            });
        }
        self.rebuild_visible();
    }

    fn rebuild_visible(&mut self) {
        self.visible.clear();
        let mut i = 0;
        while i < self.entries.len() {
            let depth = self.entries[i].depth;
            self.visible.push(i);
            i += 1;
            if !(self.entries[i - 1].is_dir && self.entries[i - 1].expanded) {
                while i < self.entries.len() && self.entries[i].depth > depth {
                    i += 1;
                }
            }
        }
        if self.selected >= self.visible.len() {
            self.selected = self.visible.len().saturating_sub(1);
        }
    }

    pub fn selected_path(&self) -> Option<PathBuf> {
        self.visible
            .get(self.selected)
            .and_then(|&i| self.entries.get(i))
            .map(|e| e.path.clone())
    }

    fn selected_entry(&self) -> Option<&Entry> {
        self.visible
            .get(self.selected)
            .and_then(|&i| self.entries.get(i))
    }

    pub fn select_path(&mut self, path: &Path) {
        for (pos, &idx) in self.visible.iter().enumerate() {
            if self.entries[idx].path == path {
                self.selected = pos;
                return;
            }
        }
    }

    pub fn move_selection(&mut self, delta: isize) {
        if self.visible.is_empty() {
            return;
        }
        let next = self.selected as isize + delta;
        self.selected = next.clamp(0, self.visible.len() as isize - 1) as usize;
    }

    pub fn move_down(&mut self) {
        self.move_selection(1);
    }

    pub fn move_up(&mut self) {
        self.move_selection(-1);
    }

    pub fn goto_top(&mut self) {
        self.selected = 0;
    }

    pub fn goto_bottom(&mut self) {
        self.selected = self.visible.len().saturating_sub(1);
    }

    pub fn page_down(&mut self) {
        let by = (self.last_height / 2).max(1) as isize;
        self.move_selection(by);
    }

    pub fn page_up(&mut self) {
        let by = (self.last_height / 2).max(1) as isize;
        self.move_selection(-by);
    }

    pub fn collapse_or_parent(&mut self) {
        let Some(&idx) = self.visible.get(self.selected) else {
            return;
        };
        if self.entries[idx].is_dir && self.entries[idx].expanded {
            self.entries[idx].expanded = false;
            self.remove_children(idx);
            self.rebuild_visible();
            return;
        }
        let depth = self.entries[idx].depth;
        if depth == 0 {
            return;
        }
        if let Some((pos, _)) = self
            .visible
            .iter()
            .enumerate()
            .take(self.selected)
            .rev()
            .find(|(_, &i)| self.entries[i].depth < depth && self.entries[i].is_dir)
        {
            self.selected = pos;
        }
    }

    fn remove_children(&mut self, parent_idx: usize) {
        let depth = self.entries[parent_idx].depth;
        let mut end = parent_idx + 1;
        while end < self.entries.len() && self.entries[end].depth > depth {
            end += 1;
        }
        if end > parent_idx + 1 {
            self.entries.drain(parent_idx + 1..end);
        }
    }

    fn expand_at(&mut self, idx: usize) {
        if !self.entries[idx].is_dir || self.entries[idx].expanded {
            return;
        }
        let path = self.entries[idx].path.clone();
        let depth = self.entries[idx].depth + 1;
        self.entries[idx].expanded = true;
        let children = read_dir_entries(&path, depth);
        let insert_at = idx + 1;
        self.entries.splice(insert_at..insert_at, children);
    }

    pub fn toggle_selected(&mut self) {
        let Some(&idx) = self.visible.get(self.selected) else {
            return;
        };
        if !self.entries[idx].is_dir {
            return;
        }
        if self.entries[idx].expanded {
            self.entries[idx].expanded = false;
            self.remove_children(idx);
        } else {
            self.expand_at(idx);
        }
        self.rebuild_visible();
    }

    /// Expand a directory or open a file. Returns true when a file was opened.
    pub fn activate_selected(&mut self, editor: &mut Editor) -> bool {
        let Some(&idx) = self.visible.get(self.selected) else {
            return false;
        };
        if self.entries[idx].is_dir {
            self.toggle_selected();
            false
        } else {
            let path = self.entries[idx].path.clone();
            match editor.open(&path, helix_view::editor::Action::Replace) {
                Ok(_) => {
                    self.focused = false;
                    true
                }
                Err(err) => {
                    self.message = Some((format!("{err}"), true));
                    false
                }
            }
        }
    }

    fn new_entry_dir(&self) -> PathBuf {
        match self.selected_entry() {
            Some(entry) if entry.is_dir => entry.path.clone(),
            Some(entry) => entry
                .path
                .parent()
                .map(|p| p.to_path_buf())
                .unwrap_or_else(|| self.root.clone()),
            None => self.root.clone(),
        }
    }

    fn dir_context(&self, dir: &Path) -> String {
        match dir.strip_prefix(&self.root) {
            Ok(rel) if !rel.as_os_str().is_empty() => rel.display().to_string(),
            _ if dir == self.root => ".".to_string(),
            _ => dir.display().to_string(),
        }
    }

    pub fn start_create_file(&mut self) {
        let dir = self.new_entry_dir();
        self.message = Some((format!("in {}", self.dir_context(&dir)), false));
        self.prompt = PromptKind::CreateFile { dir };
        self.input.clear();
    }

    pub fn start_create_dir(&mut self) {
        let dir = self.new_entry_dir();
        self.message = Some((format!("in {}", self.dir_context(&dir)), false));
        self.prompt = PromptKind::CreateDir { dir };
        self.input.clear();
    }

    pub fn start_rename(&mut self) {
        let Some((path, name)) = self
            .selected_entry()
            .map(|e| (e.path.clone(), e.name.clone()))
        else {
            return;
        };
        self.prompt = PromptKind::Rename { path };
        self.input = name;
        self.message = None;
    }

    pub fn start_delete(&mut self) {
        let Some(entry) = self.selected_entry() else {
            return;
        };
        if entry.path == self.root {
            self.message = Some(("Cannot delete the workspace root".to_string(), true));
            return;
        }
        self.prompt = PromptKind::Delete {
            path: entry.path.clone(),
        };
        self.input.clear();
        self.message = None;
    }

    pub fn cancel_prompt(&mut self) {
        self.prompt = PromptKind::None;
        self.input.clear();
    }

    fn prompt_label(&self) -> String {
        match &self.prompt {
            PromptKind::None => String::new(),
            PromptKind::CreateFile { .. } => "New file: ".to_string(),
            PromptKind::CreateDir { .. } => "New folder: ".to_string(),
            PromptKind::Rename { .. } => "Rename: ".to_string(),
            PromptKind::Delete { path } => {
                let name = path
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_else(|| path.display().to_string());
                format!("Delete {name}? (y/n) ")
            }
        }
    }

    /// Submit the active prompt. Returns a status message for the editor.
    pub fn submit_prompt(&mut self) -> Option<String> {
        let prompt = std::mem::replace(&mut self.prompt, PromptKind::None);
        let input = std::mem::take(&mut self.input);
        let result: Result<Option<PathBuf>, String> = match prompt {
            PromptKind::None => return None,
            PromptKind::CreateFile { dir } => create_file(&dir, input.trim()).map(Some),
            PromptKind::CreateDir { dir } => create_dir(&dir, input.trim()).map(Some),
            PromptKind::Rename { path } => rename_entry(&path, input.trim()).map(Some),
            PromptKind::Delete { path } => delete_entry(&path).map(|_| None),
        };
        match result {
            Ok(Some(created)) => {
                let msg = format!("Created {}", created.display());
                self.message = Some((msg.clone(), false));
                self.reload_preserving();
                if let Some(parent) = created.parent() {
                    let mut ancestors: Vec<PathBuf> = Vec::new();
                    let mut cur = Some(parent);
                    while let Some(p) = cur {
                        if p == self.root {
                            break;
                        }
                        ancestors.push(p.to_path_buf());
                        cur = p.parent();
                    }
                    ancestors.reverse();
                    for anc in ancestors {
                        self.ensure_expanded(&anc);
                    }
                }
                self.select_path(&created);
                Some(msg)
            }
            Ok(None) => {
                self.message = Some(("Deleted".to_string(), false));
                self.reload_preserving();
                Some("Deleted".to_string())
            }
            Err(err) => {
                self.message = Some((err.clone(), true));
                Some(err)
            }
        }
    }

    fn ensure_expanded(&mut self, dir: &Path) {
        if let Some(idx) = self
            .entries
            .iter()
            .position(|e| e.path == dir && e.is_dir && !e.expanded)
        {
            self.expand_at(idx);
            self.rebuild_visible();
        }
    }

    pub fn index_at_row(&self, screen_row: u16) -> Option<usize> {
        let pos = self.scroll + screen_row.saturating_sub(1) as usize;
        if pos < self.visible.len() {
            Some(pos)
        } else {
            None
        }
    }

    pub fn select_index(&mut self, pos: usize) {
        if pos < self.visible.len() {
            self.selected = pos;
        }
    }

    pub fn render(&mut self, area: Rect, surface: &mut Surface, editor: &Editor) {
        let theme = &editor.theme;
        let bg_style = theme
            .try_get("ui.sidebar")
            .or_else(|| theme.try_get("ui.statusline"))
            .unwrap_or_else(|| theme.get("ui.background"));
        surface.clear_with(area, bg_style);
        self.last_height = area.height.saturating_sub(1) as usize;

        let item_style = theme
            .try_get("ui.sidebar.item")
            .unwrap_or(bg_style);
        let dir_style = theme
            .try_get("ui.sidebar.directory")
            .unwrap_or(item_style);
        let title_style = bg_style.patch(
            theme
                .try_get("ui.sidebar.title")
                .unwrap_or(bg_style),
        );
        let selected_style = theme
            .try_get("ui.sidebar.selected")
            .unwrap_or_else(|| theme.get("ui.menu.selected"));

        // Title row. A filled marker shows focus.
        let root_name = self
            .root
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("workspace");
        let focus_marker = if self.focused { "▸" } else { " " };
        let title = format!("{} {} ", focus_marker, root_name);
        surface.clear_with(Rect::new(area.x, area.y, area.width, 1), title_style);
        surface.set_stringn(area.x, area.y, &title, area.width as usize, title_style);

        let footer_height: u16 = if self.prompt_active() { 2 } else { 1 };
        let list_area_height = area.height.saturating_sub(1 + footer_height);
        let list_height = list_area_height as usize;
        self.last_height = list_height.max(1);

        if self.selected < self.scroll {
            self.scroll = self.selected;
        } else if list_height > 0 && self.selected >= self.scroll + list_height {
            self.scroll = self.selected + 1 - list_height;
        }

        // Modified / diagnostic state per open document path. Cached
        // across frames and refreshed while focused or every 30 frames.
        self.frame_count += 1;
        if self.focused || self.frame_count % 30 == 1 {
            self.dot_modified.clear();
            self.dot_broken.clear();
            for doc in editor.documents() {
                if let Some(p) = doc.path() {
                    if doc.is_modified() {
                        self.dot_modified.insert(p.to_path_buf());
                    }
                    if doc.diagnostics().iter().any(|d| {
                        matches!(
                            d.severity,
                            Some(helix_core::diagnostic::Severity::Error)
                        )
                    }) {
                        self.dot_broken.insert(p.to_path_buf());
                    }
                }
            }
        }
        let warning_style = theme.get("warning");
        let error_style = theme.get("error");

        let icons = ICONS.load();
        for (row, &entry_idx) in self
            .visible
            .iter()
            .skip(self.scroll)
            .take(list_height)
            .enumerate()
        {
            let entry = &self.entries[entry_idx];
            let y = area.y + 1 + row as u16;
            let is_selected = self.scroll + row == self.selected;
            let mut style = if is_selected {
                if self.focused {
                    selected_style
                } else {
                    selected_style.patch(
                        theme
                            .try_get("ui.text.inactive")
                            .unwrap_or_else(|| theme.get("ui.text.inactive")),
                    )
                }
            } else if entry.is_dir {
                dir_style
            } else {
                item_style
            };
            if is_selected {
                if style.bg.is_none() {
                    style = bg_style.patch(style);
                }
                surface.clear_with(Rect::new(area.x, y, area.width, 1), style);
            }
            let indent = "  ".repeat(entry.depth);
            let marker = if entry.is_dir {
                if entry.expanded { " " } else { " " }
            } else {
                "  "
            };
            let row_bg = style.bg.or(bg_style.bg);
            let on_row_bg = |icon_style: Style| -> Style {
                let mut base = Style::default();
                if let Some(bg) = row_bg {
                    base = base.bg(bg);
                }
                base.patch(icon_style)
            };
            let mut x = area.x;
            let right = area.right();
            let mut put = |text: &str, st: Style| {
                if x < right {
                    x = surface.set_stringn(x, y, text, (right - x) as usize, st).0;
                }
            };
            put(" ", style);
            put(indent.as_str(), style);
            put(marker, style);
            if entry.is_dir {
                match icons.fs().directory() {
                    Some(d) => {
                        let icon = d.get_with_style_or_default(
                            &entry.name,
                            entry.expanded,
                            theme,
                            style,
                        );
                        let txt = format!("{} ", icon.glyph());
                        put(txt.as_str(), on_row_bg(icon.style()));
                    }
                    None => put("󰉋 ", dir_style),
                }
            } else {
                match icons.fs().file() {
                    Some(f) => {
                        let icon = f.get_with_active_style_or_default(
                            &entry.path,
                            theme,
                            style,
                        );
                        let txt = format!("{} ", icon.glyph());
                        put(txt.as_str(), on_row_bg(icon.style()));
                    }
                    None => put(" ", style),
                }
            }
            let name_text = if entry.is_dir {
                format!("{}/", entry.name)
            } else {
                entry.name.clone()
            };
            put(name_text.as_str(), style);
            let dot = if self.dot_broken.contains(&entry.path) {
                Some(error_style)
            } else if self.dot_modified.contains(&entry.path) {
                Some(warning_style)
            } else {
                None
            };
            if let Some(mut dot_style) = dot {
                if let Some(bg) = row_bg {
                    dot_style = dot_style.bg(bg);
                }
                put(" ", style);
                put("●", dot_style);
            }
        }

        // Footer: message, prompt, or key hints.
        let footer_y = area.bottom().saturating_sub(footer_height);
        if self.prompt_active() {
            let input_style = theme
                .try_get("ui.sidebar.input")
                .unwrap_or(title_style);
            let msg_style = if self
                .message
                .as_ref()
                .is_some_and(|(_, is_error)| *is_error)
            {
                bg_style.patch(
                    theme
                        .try_get("ui.sidebar.error")
                        .unwrap_or_else(|| theme.get("error")),
                )
            } else {
                item_style
            };
            let msg_text = self
                .message
                .as_ref()
                .map(|(m, _)| m.clone())
                .unwrap_or_default();
            surface.set_stringn(
                area.x,
                footer_y,
                &msg_text,
                area.width as usize,
                msg_style,
            );
            let label = self.prompt_label();
            let full = format!(" {}{}▏", label, self.input);
            let width = area.width as usize;
            let prompt_text = if full.width() <= width {
                full
            } else {
                let mut tail = String::new();
                let mut w = 0usize;
                for ch in full.chars().rev() {
                    let cw = ch.width().unwrap_or(0);
                    if w + cw > width {
                        break;
                    }
                    w += cw;
                    tail.push(ch);
                }
                tail.chars().rev().collect()
            };
            surface.clear_with(
                Rect::new(area.x, footer_y + 1, area.width, 1),
                input_style,
            );
            surface.set_stringn(
                area.x,
                footer_y + 1,
                &prompt_text,
                area.width as usize,
                input_style,
            );
        } else if let Some((msg, is_error)) = &self.message {
            let style = if *is_error {
                bg_style.patch(
                    theme
                        .try_get("ui.sidebar.error")
                        .unwrap_or_else(|| theme.get("error")),
                )
            } else {
                item_style
            };
            surface.set_stringn(area.x, footer_y, msg, area.width as usize, style);
        } else if self.focused {
            let hint = " j/k move · enter open · a new · A folder · r rename · d delete · q back";
            let style = item_style.patch(Style::default().add_modifier(Modifier::DIM));
            surface.set_stringn(area.x, footer_y, hint, area.width as usize, style);
        }
    }
}

fn read_dir_items(dir: &Path) -> Vec<(PathBuf, bool)> {
    let mut items: Vec<(PathBuf, bool)> = std::fs::read_dir(dir)
        .ok()
        .into_iter()
        .flatten()
        .filter_map(|e| e.ok())
        .filter_map(|e| {
            let path = e.path();
            let name = path.file_name()?.to_string_lossy().to_string();
            if name.starts_with('.') || name == "target" || name == "node_modules" {
                return None;
            }
            let is_dir = e.file_type().ok()?.is_dir();
            Some((path, is_dir))
        })
        .collect();
    items.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    items
}

fn read_dir_entries(dir: &Path, depth: usize) -> Vec<Entry> {
    read_dir_items(dir)
        .into_iter()
        .map(|(path, is_dir)| Entry {
            name: path
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default(),
            path,
            depth,
            is_dir,
            expanded: false,
        })
        .collect()
}

fn checked_join(dir: &Path, name: &str) -> Result<PathBuf, String> {
    let trimmed = name.trim().trim_matches('/');
    if trimmed.is_empty() {
        return Err("Name is empty".to_string());
    }
    let rel = Path::new(trimmed);
    if rel.is_absolute()
        || rel
            .components()
            .any(|c| matches!(c, std::path::Component::ParentDir))
    {
        return Err("Path must stay inside the selected folder".to_string());
    }
    Ok(dir.join(rel))
}

fn create_file(dir: &Path, name: &str) -> Result<PathBuf, String> {
    let path = checked_join(dir, name)?;
    if path.exists() {
        return Err(format!("{} already exists", path.display()));
    }
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    std::fs::write(&path, b"").map_err(|e| e.to_string())?;
    Ok(path)
}

fn create_dir(dir: &Path, name: &str) -> Result<PathBuf, String> {
    let path = checked_join(dir, name)?;
    if path.exists() {
        return Err(format!("{} already exists", path.display()));
    }
    std::fs::create_dir_all(&path).map_err(|e| e.to_string())?;
    Ok(path)
}

fn rename_entry(path: &Path, name: &str) -> Result<PathBuf, String> {
    let trimmed = name.trim();
    if trimmed.is_empty() || trimmed.contains('/') || trimmed.contains('\\') {
        return Err("New name must be a single name without slashes".to_string());
    }
    let parent = path.parent().ok_or("Cannot rename this entry")?;
    let dest = parent.join(trimmed);
    if dest.exists() {
        return Err(format!("{} already exists", dest.display()));
    }
    std::fs::rename(path, &dest).map_err(|e| e.to_string())?;
    Ok(dest)
}

fn delete_entry(path: &Path) -> Result<(), String> {
    if path.is_dir() {
        std::fs::remove_dir_all(path)
    } else {
        std::fs::remove_file(path)
    }
    .map_err(|e| e.to_string())
}
