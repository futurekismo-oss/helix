use std::path::{Path, PathBuf};

use helix_core::unicode::width::UnicodeWidthStr;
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

#[derive(Debug)]
pub struct Sidebar {
    pub root: PathBuf,
    entries: Vec<Entry>,
    visible: Vec<usize>,
    selected: usize,
    scroll: usize,
    pub width: u16,
    pub visible_panel: bool,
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
        };
        sidebar.reload();
        sidebar
    }

    pub fn toggle(&mut self) {
        self.visible_panel = !self.visible_panel;
        if self.visible_panel && self.entries.is_empty() {
            self.reload();
        }
    }

    pub fn is_open(&self) -> bool {
        self.visible_panel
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

    fn load_dir(&mut self, dir: &Path, depth: usize) {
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

        for (path, is_dir) in items {
            let name = path
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default();
            let entry = Entry {
                path,
                name,
                depth,
                is_dir,
                expanded: false,
            };
            let idx = self.entries.len();
            self.entries.push(entry);
            if depth == 0 {
                self.visible.push(idx);
            }
        }
    }

    fn rebuild_visible(&mut self) {
        self.visible.clear();
        let mut i = 0;
        while i < self.entries.len() {
            let depth = self.entries[i].depth;
            self.visible.push(i);
            if self.entries[i].is_dir && self.entries[i].expanded {
                i += 1;
                continue;
            }
            i += 1;
            while i < self.entries.len() && self.entries[i].depth > depth {
                i += 1;
            }
        }
        if self.selected >= self.visible.len() {
            self.selected = self.visible.len().saturating_sub(1);
        }
    }

    fn selected_entry(&self) -> Option<&Entry> {
        self.visible.get(self.selected).and_then(|&i| self.entries.get(i))
    }

    pub fn move_down(&mut self) {
        if self.selected + 1 < self.visible.len() {
            self.selected += 1;
        }
    }

    pub fn move_up(&mut self) {
        self.selected = self.selected.saturating_sub(1);
    }

    pub fn collapse_or_parent(&mut self) {
        let Some(&idx) = self.visible.get(self.selected) else { return };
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
        if let Some((pos, _)) = self.visible.iter().enumerate().take(self.selected).rev().find(|(_, &i)| self.entries[i].depth < depth && self.entries[i].is_dir) {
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

    pub fn toggle_selected(&mut self) {
        let Some(&idx) = self.visible.get(self.selected) else { return };
        if !self.entries[idx].is_dir {
            return;
        }
        if self.entries[idx].expanded {
            self.entries[idx].expanded = false;
            self.remove_children(idx);
        } else {
            let path = self.entries[idx].path.clone();
            let depth = self.entries[idx].depth + 1;
            self.entries[idx].expanded = true;
            let children = read_dir_entries(&path, depth);
            let insert_at = idx + 1;
            self.entries.splice(insert_at..insert_at, children);
        }
        self.rebuild_visible();
    }

    pub fn render(&mut self, area: Rect, surface: &mut Surface, editor: &Editor) {
        let bg = Style::default().bg(helix_view::graphics::Color::Rgb(16, 16, 19));
        let fg = Style::default()
            .fg(helix_view::graphics::Color::Rgb(166, 173, 200))
            .bg(helix_view::graphics::Color::Rgb(16, 16, 19));
        surface.clear_with(area, bg);

        let title_style = Style::default()
            .fg(helix_view::graphics::Color::Rgb(205, 214, 244))
            .bg(helix_view::graphics::Color::Rgb(16, 16, 19))
            .add_modifier(Modifier::BOLD);
        let root_name = self.root.file_name().and_then(|n| n.to_str()).unwrap_or("workspace");
        let title = format!("  {} ", root_name);
        surface.set_stringn(area.x, area.y, &title, area.width as usize, title_style);

        let list_height = area.height.saturating_sub(1) as usize;
        if self.selected < self.scroll {
            self.scroll = self.selected;
        } else if self.selected >= self.scroll + list_height {
            self.scroll = self.selected + 1 - list_height;
        }

        let icons = ICONS.load();
        for (row, &entry_idx) in self.visible.iter().skip(self.scroll).take(list_height).enumerate() {
            let entry = &self.entries[entry_idx];
            let y = area.y + 1 + row as u16;
            let is_selected = self.scroll + row == self.selected;
            let style = if is_selected {
                Style::default()
                    .fg(helix_view::graphics::Color::Rgb(205, 214, 244))
                    .bg(helix_view::graphics::Color::Rgb(49, 50, 68))
                    .add_modifier(Modifier::BOLD)
            } else {
                fg
            };
            if is_selected {
                surface.set_style(Rect::new(area.x, y, area.width, 1), style);
            }
            let indent = "  ".repeat(entry.depth);
            let marker = if entry.is_dir {
                if entry.expanded { " " } else { " " }
            } else {
                "  "
            };
            let icon = if entry.is_dir {
                "󰉋 ".to_string()
            } else {
                icons.fs().file().map(|f| {
                    let icon = f.get_with_active_style_or_default(&entry.path, &editor.theme, style);
                    format!("{} ", icon.glyph())
                }).unwrap_or_else(|| "  ".to_string())
            };
            let mut text = format!(" {}{}{}{}", indent, marker, icon, entry.name);
            if text.width() > area.width as usize {
                text = text.chars().take(area.width as usize).collect();
            }
            surface.set_stringn(area.x, y, &text, area.width as usize, style);
        }
    }
}

fn read_dir_entries(dir: &Path, depth: usize) -> Vec<Entry> {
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
