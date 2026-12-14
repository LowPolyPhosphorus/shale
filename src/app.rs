use crate::*;
use std::time::Instant;

impl App {
    pub(crate) fn new(vault: &Path) -> Self {

        let mut notes: Vec<Note> = WalkDir::new(vault)
            .into_iter()
            .filter_entry(|e| e.depth() == 0 || !e.file_name().to_string_lossy().starts_with('.'))
            .filter_map(|e| e.ok())
            .filter(|e| e.path().extension().map_or(false, |ext| ext == "md"))
            .map(|e| {
                let path = e.path().to_path_buf();
                let content = fs::read_to_string(&path).unwrap_or_default();
                let links: Vec<String> = parse_links(&content);
                Note {
                    name: path
                        .file_stem()
                        .map(|s| s.to_string_lossy().to_string())
                        .unwrap_or_default(),
                    modified: fs::metadata(&path)
                        .and_then(|m| m.modified())
                        .unwrap_or(std::time::UNIX_EPOCH),
                    rel: path
                        .strip_prefix(vault)
                        .unwrap_or(path.as_path())
                        .with_extension("")
                        .to_string_lossy()
                        .replace('\\', "/"),
                    path,
                    content,
                    links,
                }
            })
            .collect();

        notes.sort_by_key(|n| n.rel.to_lowercase());

        let mut list_state = ListState::default();
        if !notes.is_empty() {
            list_state.select(Some(0));
        }

        let mut app = App {
            notes,
            list_state,
            rows: Vec::new(),
            collapsed: std::collections::HashSet::new(),
            link_state: ListState::default(),
            back_state: ListState::default(),
            focus: Focus::Notes,
            clickable_links: Vec::new(),
            clickable_tasks: Vec::new(),
            clickable_images: Vec::new(),
            clickable_tags: Vec::new(),
            should_quit: false,
            preview_scroll: 0,
            scroll_memo: std::collections::HashMap::new(),
            cursor_memo: std::collections::HashMap::new(),
            last_preview_note: None,
            cursor_row: 0,
            history: Vec::new(),
            forward: Vec::new(),
            tabs: Vec::new(),
            active_tab: 0,
            tab_scroll: 0,
            split: false,
            split_idx: None,
            split_scroll: 0,
            split_cursor: 0,
            split_tabs: Vec::new(),
            split_active_tab: 0,
            split_tab_scroll: 0,
            split_history: Vec::new(),
            split_forward: Vec::new(),
            split_note: None,
            pane_focus: 0,
            notes_area: Rect::default(),
            tabs_area: Rect::default(),
            preview_width: 80,
            links_rect: Rect::default(),
            back_rect: Rect::default(),
            vault: vault.to_path_buf(),
            switcher_open: false,
            query: String::new(),
            matches: Vec::new(),
            switcher_state: ListState::default(),
            edit_requested: false,
            prompt_open: false,
            prompt_text: String::new(),
            editor: None,
            editor_dirty: false,
            discard_warned: false,
            search_open: false,
            search_query: String::new(),
            search_results: Vec::new(),
            search_state: ListState::default(),
            replace_text: String::new(),
            replace_focus: false,
            tag_open: false,
            tag_list: Vec::new(),
            tag_stage: None,
            tag_state: ListState::default(),
            graph_open: false,
            graph_center: 0,
            graph_global: false,
            graph_adj: Vec::new(),
            graph_depth: 2,
            graph_sel: 0,
            graph_hit: Vec::new(),
            help_open: false,
            ac_open: false,
            ac_query: String::new(),
            ac_matches: Vec::new(),
            ac_state: ListState::default(),
            status: String::new(),
            confirm_delete: false,
            prompt_rename: false,
            prompt_move: false,
            prompt_tag: false,
            tag_rename_from: String::new(),
            calendar_open: false,
            calendar_sel: chrono::Local::now().date_naive(),
            hints_open: true,
            props_open: false,
            props_items: Vec::new(),
            props_state: ListState::default(),
            prompt_prop: false,
            prompt_prop_new: false,
            tasks_open: false,
            tasks: Vec::new(),
            task_state: ListState::default(),
            tasks_show_done: false,
            recent: Vec::new(),
            recent_items: Vec::new(),
            recent_open: false,
            recent_state: ListState::default(),
            trash_open: false,
            trash_items: Vec::new(),
            trash_state: ListState::default(),
            health_open: false,
            health_items: Vec::new(),
            health_state: ListState::default(),
            dwell_path: None,
            dwell_since: Instant::now(),
            stamp: vault_stamp(vault),
            last_check: Instant::now(),
            sort_modified: false,
            outline_open: false,
            outline_items: Vec::new(),
            outline_state: ListState::default(),
            show_left: true,
            show_links: true,
            vault_open: false,
            vault_items: Vec::new(),
            vault_state: ListState::default(),
            help_scroll: 0,
            keymap: load_keymap(),
            palette_open: false,
            palette_query: String::new(),
            palette_matches: Vec::new(),
            palette_state: ListState::default(),
            find_open: false,
            find_query: String::new(),
            find_matches: Vec::new(),
            find_state: ListState::default(),
            bookmarks: read_config()
                .get("bookmarks")
                .map(|s| {
                    s.split(';')
                        .map(|p| p.trim().to_string())
                        .filter(|p| !p.is_empty())
                        .map(PathBuf::from)
                        .collect()
                })
                .unwrap_or_default(),
            bookmarks_open: false,
            bookmark_items: Vec::new(),
            bookmark_state: ListState::default(),
        };
        app.rebuild_rows();
        app.reset_link_selection();
        let cfg = read_config();
        let saved_tabs: Vec<usize> = cfg
            .get("tabs")
            .map(|s| {
                s.split(';')
                    .map(|p| p.trim().to_string())
                    .filter(|p| !p.is_empty())
                    .filter_map(|p| app.notes.iter().position(|n| n.path == PathBuf::from(&p)))
                    .collect()
            })
            .unwrap_or_default();
        if !saved_tabs.is_empty() {
            app.tabs = saved_tabs;
            let at = cfg
                .get("active_tab")
                .and_then(|v| v.parse::<usize>().ok())
                .unwrap_or(0);
            app.active_tab = at.min(app.tabs.len().saturating_sub(1));
            app.sync_active_tab();
        } else if let Some(i) = app.selected_note_idx() {
            app.tabs.push(i);
            app.active_tab = 0;
        }
        app
    }
    
    pub(crate) fn rebuild_rows(&mut self) {
        let mut rows: Vec<TreeRow> = Vec::new();
        let mut last = String::new();
        for (i, n) in self.notes.iter().enumerate() {
            let folder = n.rel.rsplit_once('/').map(|(p, _)| p.to_string()).unwrap_or_default();
            if folder != last {
                if !folder.is_empty() {
                    rows.push(TreeRow::Folder(folder.clone()));
                }
                last = folder.clone();
            }
            if folder.is_empty() || !self.collapsed.contains(&folder) {
                rows.push(TreeRow::Note(i));
            }
        }
        self.rows = rows;
        let valid = self.list_state.selected().and_then(|r| self.rows.get(r))
            .and_then(|row| match row { TreeRow::Note(i) => Some(*i), _ => None });
        if valid.is_none() {
            self.list_state.select(self.rows.iter().position(|r| matches!(r, TreeRow::Note(_))));
        }
    }

    pub(crate) fn selected_note_idx(&self) -> Option<usize> {
        self.list_state.selected()
            .and_then(|r| self.rows.get(r))
            .and_then(|row| match row { TreeRow::Note(i) => Some(*i), _ => None })
    }

    #[allow(dead_code)]
    pub(crate) fn focused_note_idx(&self) -> Option<usize> {
        if self.split && self.pane_focus == 1 { self.split_note } else { self.selected_note_idx() }
    }

    pub(crate) fn select_note(&mut self, i: usize) {
        if let Some(r) = self.rows.iter().position(|row| matches!(row, TreeRow::Note(n) if *n == i)) {
            self.list_state.select(Some(r));
        }
    }

    pub(crate) fn toggle_folder(&mut self) {
        let Some(r) = self.list_state.selected() else { return };
        let Some(TreeRow::Folder(path)) = self.rows.get(r).cloned() else {return };
        if !self.collapsed.remove(&path) {
            self.collapsed.insert(path);
        }
        self.rebuild_rows();
        self.reset_link_selection();
    }

    pub(crate) fn selected_note(&self) -> Option<&Note> {
        self.selected_note_idx().and_then(|i| self.notes.get(i))
    }

    pub(crate) fn note_exists(&self, lowercase_name: &str) -> bool {
        resolve_link(&self.notes, lowercase_name).is_some()
    }

    pub(crate) fn reset_link_selection(&mut self) {
        let has_links = self.selected_note().map_or(false, |n| !n.links.is_empty());
        self.link_state.select(if has_links { Some(0) } else { None });
        let has_backs = !self.backlinks().is_empty();
        self.back_state.select(if has_backs { Some(0) } else { None });
        self.preview_scroll = 0;
        self.cursor_row = 0;
    }

    pub(crate) fn move_view_cursor(&mut self, delta: i32) {
        self.cursor_row = (self.cursor_row as i32 + delta).max(0) as usize;
    }

    pub(crate) fn scroll_to_line(&mut self, idx: usize, ln: usize) {
        let prefix: String = self.notes[idx]
            .content
            .lines()
            .take(ln)
            .collect::<Vec<_>>()
            .join("\n");
        let dir = self.notes[idx]
            .path
            .parent()
            .map(|p| p.to_path_buf())
            .unwrap_or_else(|| self.vault.clone());
        let scroll = render_markdown(
            &prefix,
            self.preview_width,
            &self.notes,
            &dir,
            &self.vault,
        )
        .len() as u16;
        if self.split && self.pane_focus == 1 {
            self.split_scroll = scroll;
        } else {
            self.preview_scroll = scroll;
            let path = self.notes[idx].path.clone();
            self.scroll_memo.insert(path, scroll);
        }
    }

    pub(crate) fn scroll_preview(&mut self, delta: i32) {
        self.preview_scroll = (self.preview_scroll as i32 + delta).max(0) as u16;
        if self.editor.is_some() || self.any_popup() {
            return;
        }
    }

    pub(crate) fn wheel(&mut self, dir: i32) {
        if self.graph_open {
            if self.graph_open {
                let d = (self.graph_depth as i32 - dir).clamp(1, 3) as u8;
                if d != self.graph_depth {
                    self.graph_depth = d;
                    self.graph_sel = 0;
                }
                return;
            }
        }
        if self.editor.is_some() || self.any_popup() {
            return;
        }
        if self.split && self.pane_focus == 1 {
            self.split_scroll = (self.split_scroll as i32 + dir * 3).max(0) as u16;
        } else if self.focus == Focus::Notes {
            self.move_note_selection(dir);
        } else {
            self.scroll_preview(dir * 3);
        }
    }

    pub(crate) fn reload(&mut self) {
        let keep = self.selected_note().map(|n| n.path.clone());
        let fresh = App::new(&self.vault);
        self.notes = fresh.notes;
        self.stamp = fresh.stamp;
        if self.sort_modified {
            self.notes.sort_by(|a, b| b.modified.cmp(&a.modified));
        }
        let idx = keep
            .and_then(|p| self.notes.iter().position(|n| n.path == p))
            .or(if self.notes.is_empty() { None } else { Some(0) });
        self.rebuild_rows();
        if let Some(i) = idx {
            self.select_note(i);
        }
        self.history.clear();
        self.forward.clear();
        self.reset_link_selection();
    }

    pub(crate) fn refresh_after_edit(&mut self) {
        let tab_paths: Vec<PathBuf> = self
            .tabs
            .iter()
            .filter_map(|&i| self.notes.get(i))
            .map(|n| n.path.clone())
            .collect();
        let hist: Vec<PathBuf> = self
            .history
            .iter()
            .filter_map(|&i| self.notes.get(i))
            .map(|n| n.path.clone())
            .collect();
        let fwd: Vec<PathBuf> = self
            .forward
            .iter()
            .filter_map(|&i| self.notes.get(i))
            .map(|n| n.path.clone())
            .collect();
        self.tabs = tab_paths
            .iter()
            .filter_map(|p| self.notes.iter().position(|n| n.path == *p))
            .collect();
        if self.tabs.is_empty() {
            if let Some(i) = self.selected_note_idx() {
                self.tabs.push(i);
                self.active_tab = 0;
            }
        } else if self.active_tab >= self.tabs.len() {
            self.active_tab = self.tabs.len() - 1;
        }
        let split_path = self.split_idx.and_then(|i| self.notes.get(i)).map(|n| n.path.clone());
        let split_tab_paths: Vec<PathBuf> = self.split_tabs.iter().filter_map(|&i| self.notes.get(i)).map(|n| n.path.clone()).collect();
        let split_hist: Vec<PathBuf> = self.split_history.iter().filter_map(|&i| self.notes.get(i)).map(|n| n.path.clone()).collect();
        let split_fwd: Vec<PathBuf> = self.split_forward.iter().filter_map(|&i| self.notes.get(i)).map(|n| n.path.clone()).collect();
        self.reload();
        self.history = hist
            .iter()
            .filter_map(|p| self.notes.iter().position(|n| n.path == *p))
            .collect();
        self.forward = fwd
            .iter()
            .filter_map(|p| self.notes.iter().position(|n| n.path == *p))
            .collect();
        self.split_idx = split_path.and_then(|p| self.notes.iter().position(|n| n.path == *p));
        self.split_tabs = split_tab_paths.iter().filter_map(|p| self.notes.iter().position(|n| n.path == *p)).collect();
        self.split_history = split_hist.iter().filter_map(|p| self.notes.iter().position(|n| n.path == *p)).collect();
        self.split_forward = split_fwd.iter().filter_map(|p| self.notes.iter().position(|n| n.path == *p)).collect();
        if self.split_idx.is_none() { self.pane_focus = 0; }
    }

    pub(crate) fn current_dir(&self) -> PathBuf {
        self.selected_note()
            .and_then(|n| n.path.parent().map(|p| p.to_path_buf()))
            .unwrap_or_else(|| self.vault.clone())
    }

    pub(crate) fn create_note(&mut self, name: &str) {
        let dir = self.current_dir();
        self.create_note_in(&dir, name);
    }

    pub(crate) fn create_note_in(&mut self, dir: &Path, name: &str) {
        let clean: String = name
            .trim()
            .chars()
            .filter(|c| !"\\/:*?\"<>".contains(*c))
            .collect();
        if clean.is_empty() {
            return ;
        }
        let _ = fs::create_dir_all(dir);
        let path = dir.join(format!("{clean}.md"));
        let is_new = !path.exists();
        if is_new {
            let mut text = format!("# {clean}\n\n");
            if let Some(tpl_path) = read_config().get("note_template") {
                if let Ok(mut tpl) = fs::read_to_string(tpl_path) {
                    let now = chrono::Local::now();
                    tpl = tpl.replace("{{title}}", &clean);
                    tpl = tpl.replace("{{date}}", &now.format("%Y-%m-%d").to_string());
                    tpl = tpl.replace("{{time}}", &now.format("%H:%M").to_string());
                    text = tpl;
                }
            }
            let _ = fs::write(&path, text);
        }
        self.refresh_after_edit();
        if let Some(idx) = self.notes.iter().position(|n| n.path == path) {
            self.select_note(idx);
            self.reset_link_selection();
        }
        if is_new {
            self.status = format!("Created {clean}");
            self.start_editing();
        } else {
            self.status = format!("Opened existing note {clean}");
        }
    }

    pub(crate) fn open_link_target(&mut self, pane: usize, target: &str) {
        if let Some(h) = target.trim().strip_prefix('#') {
            let h = h.trim();
            if let Some(n) = self.pane_note(pane) {
                let ln = if h.starts_with('^') {
                    block_line(&self.notes[n].content, h)
                } else {
                    heading_line(&self.notes[n].content, &h.to_lowercase())
                };
                if let Some(ln) = ln {
                    self.scroll_to_line(n, ln);
                }
            }
            return;
        }
        if let Some(idx) = resolve_link(&self.notes, target) {
            self.pane_jump_to(pane, idx);
            self.reset_link_selection();
            if let Some((_, h)) = target.split_once('#') {
                let h = h.trim();
                let ln = if h.starts_with('^') {
                    block_line(&self.notes[idx].content, h)
                } else {
                    heading_line(&self.notes[idx].content, &h.to_lowercase())
                };
                if let Some(ln) = ln {
                    self.scroll_to_line(idx, ln);
                }
            }
            return;
        }
        let clean = target
            .split('#')
            .next()
            .unwrap_or(target)
            .trim()
            .trim_start_matches("./")
            .replace('\\', "/");
        let clean = clean.trim_end_matches(".md").to_string();
        if clean.is_empty() {
            return;
        }
        let base = self
            .pane_note(pane)
            .and_then(|i| self.notes.get(i))
            .and_then(|n| n.path.parent().map(|p| p.to_path_buf()))
            .unwrap_or_else(|| self.current_dir());
        let (dir, name) = match clean.rsplit_once('/') {
            Some((parent, leaf)) => (self.vault.join(parent), leaf.to_string()),
            None => (base, clean.clone()),
        };
        if let Some(cur) = self.pane_note(pane) {
            if pane == 1 { self.split_history.push(cur); } else { self.history.push(cur); }
        }
        if pane == 1 { self.split_forward.clear(); } else { self.forward.clear(); }
        self.create_note_in(&dir, &name);
        if let Some(idx) = resolve_link(&self.notes, &clean) {
            self.pane_open_tab(pane, idx);
        }
    }

    pub(crate) fn open_calendar(&mut self) {
        self.calendar_sel = chrono::Local::now().date_naive();
        self.calendar_open = true;
    }

    pub(crate) fn handle_calendar_key(&mut self, code: KeyCode) {
        use chrono::Months;
        match code {
            KeyCode::Esc => self.calendar_open = false,
            KeyCode::Left => {
                if let Some(d) = self.calendar_sel.pred_opt() {
                    self.calendar_sel = d;
                }
            }
            KeyCode::Right => {
                if let Some(d) = self.calendar_sel.succ_opt() {
                    self.calendar_sel = d;
                }
            }
            KeyCode::Up => {
                for _ in 0..7 {
                    if let Some(d) = self.calendar_sel.pred_opt() {
                        self.calendar_sel = d;
                    }
                }
            }
            KeyCode::PageUp => {
                if let Some(d) = self.calendar_sel.checked_sub_months(Months::new(1)) {
                    self.calendar_sel = d;
                }
            }
            KeyCode::PageDown => {
                if let Some(d) = self.calendar_sel.checked_add_months(Months::new(1)) {
                    self.calendar_sel = d;
                }
            }
            KeyCode::Char('t') => self.calendar_sel = chrono::Local::now().date_naive(),
            KeyCode::Enter => {
                self.calendar_open = false;
                self.open_daily_on(self.calendar_sel);
            }
            _ => {}
        }
    }
    
    pub(crate) fn open_daily_on(&mut self, date: chrono::NaiveDate) {
        let today = date.format("%Y-%m-%d").to_string();
        let vault = self.vault.clone();
        let path = vault.join(format!("{today}.md"));
        let existed = path.exists();
        self.create_note_in(&vault, &today);
        if !existed {
            let cfg = read_config();
            let cfg_path = config_path()
                .map(|p| p.display().to_string())
                .unwrap_or_else(|| "none".to_string());
            let wanted = cfg.get("daily_template").cloned().unwrap_or_default();
            let template = cfg
                .get("daily_template")
                .and_then(|p| fs::read_to_string(p).ok());
            if let Some(mut text) = template { 
                text = text.replace("{date}", &today);
                text = text.replace("{title}", &today);
                text = text.replace(
                    "{time}",
                    &chrono::Local::now().format("%H:%M").to_string(),
                );
                if fs::write(&path, text).is_ok() {
                    self.refresh_after_edit();
                    self.status = "Daily note template applied".to_string();
                }
            } else {
                self.status = format!("No template: cfg={cfg_path} key={wanted}");
            }
        }
    }

    pub(crate) fn start_editing(&mut self) {
        let Some(n) = self.selected_note() else { return };
        let mut lines: Vec<String> = n.content.lines().map(|l| l.to_string()).collect();
        if lines.is_empty() {
            lines.push(String::new());
        }
        self.editor = Some(TextArea::new(lines));
        self.editor_dirty = false;
        self.discard_warned = false;
    }

    #[allow(dead_code)]
    pub(crate) fn save_editor(&mut self) {
        let Some(ta) = &self.editor else { return };
        let text = format!("{}\n", ta.lines().join("\n"));
        let Some(idx) = self.selected_note_idx()else { return };
        let path = self.notes[idx].path.clone();
        if fs::write(&path, &text).is_ok() {
            self.notes[idx].links = parse_links(&text);
            self.notes[idx].content =text;
            self.editor_dirty = false;
            self.discard_warned = false;
            self.stamp = vault_stamp(&self.vault);
            self.status = "Saved".to_string();
        }
    }

    #[allow(dead_code)]
    pub(crate) fn handle_editor_key(&mut self, key: KeyEvent) {
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);

        if self.ac_open {
            match key.code {
                KeyCode::Esc => {
                    self.ac_open = false;
                    return;
                }
                KeyCode::Enter | KeyCode::Tab => {
                    self.accept_autocomplete();
                    return;
                }
                KeyCode::Down => {
                    self.ac_state.select_next();
                    return;
                }
                KeyCode::Up => {
                    self.ac_state.select_previous();
                    return;
                }
                _ => {}
            }
        }

        match key.code {
            KeyCode::Char('s') if ctrl => self.save_editor(),
            KeyCode::Enter if ctrl => {
                self.follow_editor_link();
            }
            KeyCode::Char('z') if ctrl => {
                if let Some(ta) = self.editor.as_mut() {
                    ta.undo();
                    self.editor_dirty = true;
                    self.discard_warned = false;
                }
            }
            KeyCode::Char('y') if ctrl => {
                if let Some(ta) = self.editor.as_mut() {
                    ta.redo();
                    self.editor_dirty = true;
                    self.discard_warned = false;
                }
            }
            KeyCode::Char('b') if ctrl => {
                self.insert_block_id();
            }
            KeyCode::Esc => {
                if self.editor_dirty && !self.discard_warned {
                    self.discard_warned = true;
                } else {
                    self.editor = None;
                    self.editor_dirty = false;
                    self.discard_warned = false;
                    self.reset_link_selection();
                }
            }
            _ => {
                if let Some(ta) = self.editor.as_mut() {
                    if ta.input(key) {
                        self.editor_dirty = true;
                        self.discard_warned = false;
                    }
                }
            }
        }

        self.update_autocomplete();
    }

    #[allow(dead_code)]
    pub(crate) fn update_autocomplete(&mut self) {
        let q = self.editor.as_ref().and_then(|ta| ac_query(ta));
        match q {
            Some(q) => {
                let (matches, query) = if let Some((left, bq)) = q.split_once("#^") {
                    let left_lc = left.trim().to_lowercase();
                    let bq_lc = bq.trim().to_lowercase();
                    let note = if left_lc.is_empty() {
                        self.selected_note()
                    } else {
                        self.notes.iter().find(|n| {
                            n.rel.to_lowercase() == left_lc || n.name.to_lowercase() == left_lc
                        })
                    };
                    let mut m: Vec<String> = note
                        .map(|n| {
                            parse_block_ids(&n.content)
                                .into_iter()
                                .filter(|id| bq_lc.is_empty() || id.to_lowercase().contains(&bq_lc))
                                .map(|id| format!("{}#^{}", left, id))
                                .collect()
                        })
                        .unwrap_or_default();
                    m.truncate(8);
                    (m, q.clone())
                } else if let Some((left, hq)) = q.split_once('#') {
                    let left_lc = left.trim().to_lowercase();
                    let hq_lc = hq.trim().to_lowercase();
                    let note = if left_lc.is_empty() {
                        self.selected_note()
                    } else {
                        self.notes.iter().find(|n| {
                            n.rel.to_lowercase() == left_lc || n.name.to_lowercase() == left_lc
                        })
                    };
                    let mut m: Vec<String> = note
                        .map(|n| {
                            parse_headings(&n.content)
                                .into_iter()
                                .filter(|h| hq_lc.is_empty() || h.to_lowercase().contains(&hq_lc))
                                .map(|h| {
                                    if left.is_empty() {
                                        format!("#{}", h)
                                    } else {
                                        format!("{}#{}", left, h)
                                    }
                                }) 
                                .collect()
                        })
                        .unwrap_or_default();
                    m.truncate(8);
                    (m, q.clone())
                } else {
                    let ql = q.to_lowercase();
                    let mut m: Vec<(usize, String)> = self
                        .notes
                        .iter()
                        .enumerate()
                        .filter(|(_, n)| {
                            fuzzy(&q, &n.rel)
                            || fuzzy(&q, &n.name)
                            || parse_aliases(&n.content).iter().any(|a| fuzzy(&q, a))
                        })
                        .map(|(i, n)| (i, n.rel.clone()))
                        .collect();
                    m.sort_by_key(|(i, _)| {
                        let n = self.notes[*i].rel.to_lowercase();
                        (!n.starts_with(&ql), n.len())
                    });
                    m.truncate(8);
                    (m.into_iter().map(|(_, s)| s).collect(), q.clone())
                };
                self.ac_query = query;
                self.ac_open = !matches.is_empty();
                self.ac_state.select(if matches.is_empty() { None } else { Some(0) });
                self.ac_matches = matches;
            }
            None => self.ac_open = false,
        }
    }

    #[allow(dead_code)]
    pub(crate) fn accept_autocomplete(&mut self) {
        let picked = self
            .ac_state
            .selected()
            .and_then(|i| self.ac_matches.get(i).cloned());
        let Some(name) = picked else {
            self.ac_open = false;
            return;
        };
        let qlen = self.ac_query.chars().count();
        if let Some(ta) = self.editor.as_mut() {
            for _ in 0..qlen {
                ta.delete_char();
            }
            ta.insert_str(&name);
            let (row, col) = ta.cursor();
            let rest: String = ta.lines()[row].chars().skip(col).take(2).collect();
            if rest == "]]" {
                ta.move_cursor(CursorMove::Forward);
                ta.move_cursor(CursorMove::Forward);
            } else {
                ta.insert_str("]]");
            }
            self.editor_dirty = true;
            self.discard_warned = false;
        }
        self.ac_open = false;
    }

    pub(crate) fn insert_block_id(&mut self) {
        let Some(note_idx) = self.selected_note_idx() else { return; };
        let rel = self.notes[note_idx].rel.clone();
        let (line, existing_ids) = {
            let Some(ta) = self.editor.as_ref() else { return; };
            let (row, _) = ta.cursor();
            let line = ta.lines().get(row).cloned().unwrap_or_default();
            let existing = parse_block_ids(&ta.lines().join("\n"));
            (line, existing)
        };
        let trimmed = line.trim_end();
        if trimmed.is_empty() {
            self.status = "Can't add block id to empty line".to_string();
            return;
        }
        if let Some(pos) = trimmed.rfind(" ^") {
            let id = trimmed[pos + 2..].trim().trim_start_matches('^').trim();
            if !id.is_empty() {
                self.status = format!("Block id exists: [[{}#^{}]]", rel, id);
                return;
            }
        }
        let base: String = trimmed
            .trim_start_matches(|c: char| "#>-*` []()!.".contains(c))
            .chars()
            .filter(|c| c.is_alphanumeric() || c.is_whitespace() || *c == '-' || *c == '_')
            .collect();
        let mut slug: String = base
            .to_lowercase()
            .split_whitespace()
            .take(4)
            .collect::<Vec<_>>()
            .join("-");
        slug = slug.trim_matches('-').to_string();
        if slug.is_empty() {
            slug = "block".to_string();
        }
        let mut id = slug.clone();
        let mut n = 2usize;
        while existing_ids.iter().any(|x| x.eq_ignore_ascii_case(&id)) {
            id = format!("{}-{}", slug, n);
            n += 1;
        }
        if let Some(ta) = self.editor.as_mut() {
            let (r, c) = ta.cursor();
            let len = ta.lines().get(r).map(|l| l.chars().count()).unwrap_or(0);
            for _ in c..len {
                ta.move_cursor(CursorMove::Forward);
            }
            ta.insert_str(&format!(" ^{}", id));
            self.editor_dirty = true;
            self.discard_warned = false;
        }
        let link = format!("[[{}#^{}]]", rel, id);
        let ok = Command::new("cmd")
            .args(["/C", "clip"])
            .stdin(Stdio::piped())
            .spawn()
            .and_then(|mut child| {
                if let Some(mut stdin) = child.stdin.take() {
                    use std::io::Write;
                    let _ = stdin.write_all(link.as_bytes());
                }
                child.wait()
            })
            .map(|s| s.success())
            .unwrap_or(false);
        self.status = if ok {
            format!("Inserted/copied {}", link)
        } else {
            format!("Inserted {}", link)
        };
    }

    pub(crate) fn open_find(&mut self) {
        self.find_open = true;
        self.find_query.clear();
        self.update_find();
    }

    pub(crate) fn update_find(&mut self) {
        self.find_matches.clear();
        let content = self.selected_note().map(|n| n.content.clone()).unwrap_or_default();
        let q = self.find_query.to_lowercase();
        if !q.is_empty() {
            for (ln, line) in content.lines().enumerate() {
                if fuzzy(&self.find_query, line) {
                    self.find_matches.push((ln, line.trim().to_string()));
                }
            }
        }
        self.find_state.select(if self.find_matches.is_empty() {
            None
        } else {
            Some(0)
        });
    }

    pub(crate) fn handle_find_key(&mut self, code: KeyCode) {
        match code {
            KeyCode::Esc => self.find_open = false,
            KeyCode::Down => self.find_state.select_next(),
            KeyCode::Up => self.find_state.select_previous(),
            KeyCode::Enter => {
                let target = self
                    .find_state
                    .selected()
                    .and_then(|i| self.find_matches.get(i))
                    .map(|(ln, _)| *ln);
                if let (Some(ln), Some(idx)) = (target, self.selected_note_idx()) {
                    self.scroll_to_line(idx, ln);
                }
                self.find_open = false;
            }
            KeyCode::Backspace => {
                self.find_query.pop();
                self.update_find();
            }
            KeyCode::Char(c) => {
                self.find_query.push(c);
                self.update_find();
            }
            _ => {}
        }
    }
    
    pub(crate) fn open_search(&mut self) {
        self.search_open = true;
        self.search_query.clear();
        self.replace_text.clear();
        self.replace_focus = false;
        self.update_search();
    }

    pub(crate) fn update_search(&mut self) {
        self.search_results.clear();
        let raw = self.search_query.trim().to_string();
        let (mode, q) = if let Some(v) = raw.strip_prefix("tag:") {
            ("tag", v.trim().to_lowercase())
        } else if let Some(v) = raw.strip_prefix("path:") {
            ("path", v.trim().to_lowercase())
        } else if let Some(v) = raw.strip_prefix("file:") {
            ("file", v.trim().to_lowercase())
        } else {
            ("text", raw.to_lowercase())
        };
        if q.chars().count() < 2 {
            self.search_state.select(None);
            return;
        }
        'outer: for (i, n) in self.notes.iter().enumerate() {
            match mode {
                "tag" => {
                    let hit = parse_tags(&n.content).iter().any(|t| t.contains(&q));
                    if hit {
                        self.search_results.push((i, 0, format!("#{}", q)));
                        if self.search_results.len() >= 200 { break 'outer; }
                    }
                }
                "path" => {
                    if n.rel.to_lowercase().contains(&q) {
                        self.search_results.push((i, 0, n.rel.clone()));
                        if self.search_results.len() >= 200 { break 'outer; }
                    }
                }
                "file" => {
                    if n.name.to_lowercase().contains(&q) {
                        self.search_results.push((i, 0, n.name.clone()));
                        if self.search_results.len() >= 200 { break 'outer; }
                    }
                }
                _ => {
                    for (ln, line) in n.content.lines().enumerate() {
                        if line.to_lowercase().contains(&q) {
                            self.search_results.push((i, ln, line.trim().to_string()));
                            if self.search_results.len() >= 200 { break 'outer; }
                        }
                    }
                }
            }
        }
        self.search_state.select(if self.search_results.is_empty() {
            None
        } else {
            Some(0)
        });
    }

    pub(crate) fn replace_all(&mut self) {
        let raw = self.search_query.trim();
        if raw.starts_with("tag:") || raw.starts_with("path:") || raw.starts_with("file:") {
            self.status = "Replace not supported for tag/path/file filters".to_string();
            return;
        }
        if self.search_query.chars().count() < 2 {
            self.status = "Type at least 2 characters to replace".to_string();
            return;
        }
        let re = Regex::new(&format!("(?i){}", regex::escape(&self.search_query))).unwrap();
        let mut count = 0usize;
        let mut files = 0usize;
        for i in 0..self.notes.len() {
            let text = self.notes[i].content.clone();
            let found = re.find_iter(&text).count();
            if found == 0 {
                continue;
            }
            let out = re
                .replace_all(&text, regex::NoExpand(self.replace_text.as_str()))
                .into_owned();
            if fs::write(&self.notes[i].path, &out).is_ok() {
                self.notes[i].content = out;
                self.notes[i].links = parse_links(&self.notes[i].content);
                count += found;
                files += 1;
            }
        }
        self.refresh_after_edit();
        self.update_search();
        self.status = format!("Replaced {} in {} notes", count, files);
    }

    pub(crate) fn handle_search_key(&mut self, code: KeyCode) {
        match code {
            KeyCode::Esc => {
                self.search_open = false;
                self.replace_focus = false;
            }
            KeyCode::Enter => {
                if self.replace_focus {
                    self.replace_all();
                    return;
                }
                let picked = self
                    .search_state
                    .selected()
                    .and_then(|i| self.search_results.get(i))
                    .map(|(idx, ln, _)| (*idx, *ln));
                if let Some((idx, ln)) = picked {
                    self.jump_to(idx);
                    self.scroll_to_line(idx, ln);
                }
            self.search_open = false;
            }
            KeyCode::Tab => self.replace_focus = !self.replace_focus,
            KeyCode::Down => self.search_state.select_next(),
            KeyCode::Up => self.search_state.select_previous(),
            KeyCode::Backspace => {
                if self.replace_focus {
                    self.replace_text.pop();
                } else {
                    self.search_query.pop();
                    self.update_search();
                }
            }
            KeyCode::Char(c) => {
                if self.replace_focus {
                    self.replace_text.push(c);
                } else {
                    self.search_query.push(c);
                    self.update_search(); 
                }
            }
            _ => {}  
        }
    }

    pub(crate) fn open_tag(&mut self, tag: &str) {
        let wanted = tag.trim_start_matches('#').to_lowercase();
        self.open_tags();
        if let Some(pos) = self.tag_list.iter().position(|(t, _)| *t == wanted) {
            self.tag_stage = Some(pos);
            self.tag_state.select(Some(0));
        }
    }

    pub(crate) fn open_tags(&mut self) {
        use std::collections::BTreeMap;
        let mut map: BTreeMap<String, Vec<usize>> = BTreeMap::new();
        for (i, n) in self.notes.iter().enumerate() {
            for t in parse_tags(&n.content) {
                map.entry(t).or_default().push(i);
            }
        }
        self.tag_list = map.into_iter().collect();
        self.tag_stage = None;
        self.tag_open = true;
        self.tag_state
            .select(if self.tag_list.is_empty() { None } else { Some(0) });
    }

    pub(crate) fn handle_tag_key(&mut self, code: KeyCode) {
        match code {
            KeyCode::Esc => {
                if self.tag_stage.is_some() {
                    let t = self.tag_stage.take();
                    self.tag_state.select(t);
                } else {
                    self.tag_open = false;
                }
            }
            KeyCode::Down | KeyCode::Char('j') => self.tag_state.select_next(),
            KeyCode::Up | KeyCode::Char('k') => self.tag_state.select_previous(),
            KeyCode::Char('r') if self.tag_stage.is_none() => {
                let picked = self
                    .tag_state
                    .selected()
                    .and_then(|i| self.tag_list.get(i))
                    .map(|(t, _)| t.clone());
                if let Some(tag) = picked {
                    self.tag_rename_from = tag.clone();
                    self.prompt_text = tag;
                    self.prompt_tag = true;
                    self.prompt_open = true;
                    self.tag_open = false;
                }
            }
            KeyCode::Enter => {
                let Some(sel) = self.tag_state.selected() else { return };
                match self.tag_stage {
                    None => {
                        self.tag_stage = Some(sel);
                        self.tag_state.select(Some(0));
                    }
                    Some(t) => {
                        let idx = self
                            .tag_list
                            .get(t)
                            .and_then(|(_, v)| v.get(sel))
                            .copied();
                        if let Some(idx) = idx {
                            if let Some(cur) = self.selected_note_idx(){
                                self.history.push(cur);
                            }
                            self.forward.clear();
                            self.select_note(idx);
                            self.reset_link_selection();
                        }
                        self.tag_open = false;
                        self.tag_stage = None;
                    }
                }
            }
            _ => {}
        }
    }

    pub(crate) fn build_adjency(&self) -> Vec<Vec<usize>> {
        let mut adj: Vec<Vec<usize>> = vec![Vec::new(); self.notes.len()];
        for (i, n) in self.notes.iter().enumerate() {
            for l in &n.links {
                if let Some(j) = resolve_link(&self.notes, l) {
                    if j != i {
                        adj[i].push(j);
                        adj[j].push(i);
                    }
                }
            }
        }
        for v in adj.iter_mut() {
            v.sort();
            v.dedup();
        }
        adj
    }

    pub(crate) fn open_graph(&mut self) {
        let Some(sel) = self.selected_note_idx()else { return };
        self.graph_adj = self.build_adjency();
        self.graph_center = sel;
        self.graph_global = false;
        self.graph_depth = 2;
        self.graph_sel = 0;
        self.graph_open = true;
    }

    pub(crate) fn graph_visible(&self) -> Vec<(usize, u8)> {
        if self.graph_global {
            let c = self.graph_center;
            return (0..self.notes.len())
                .map(|i| {
                    let ring = if i == c {
                        0
                    } else if self.graph_adj.get(c).map_or(false, |v| v.contains(&i)) {
                        1
                    } else {
                        2
                    };
                    (i, ring)
                })
                .collect();
        }
        let c = self.graph_center;
        let mut out = vec![(c, 0u8)];
        let Some(first) = self.graph_adj.get(c) else { return out };
        let ring1: Vec<usize> = first.iter().copied().take(40).collect();
        for &n in &ring1 {
            out.push((n, 1));
        }
        if self.graph_depth >= 2 {
            for &n in &ring1 {
                for &m in &self.graph_adj[n] {
                    if out.len() < 70 && !out.iter().any(|&(x, _)| x == m) {
                        out.push((m, 2));
                    }
                }
            }
        }
        if self.graph_depth >= 3 {
            let ring2: Vec<usize> = out
                .iter()
                .filter(|&&(_, r)| r == 2)
                .map(|&(i, _)| i)
                .collect();
            let mut added = 0usize;
            for n in ring2 {
                for &m in &self.graph_adj[n] {
                    if added < 50 && !out.iter().any(|&(x, _)| x == m) {
                        out.push((m, 3));
                        added += 1;
                    }
                }
            }
        }
        out
    }

    pub(crate) fn handle_graph_key(&mut self, code: KeyCode) {
        let count = self.graph_visible().len().max(1);
        match code {
            KeyCode::Char('G') => {
                self.graph_global = !self.graph_global;
                self.graph_sel = 0;
            }
            KeyCode::Esc | KeyCode::Char('g') | KeyCode::Char('q') => self.graph_open = false,
            KeyCode::Right
            | KeyCode::Down
            | KeyCode::Tab
            | KeyCode::Char('j')
            | KeyCode::Char('l') => {
                self.graph_sel = (self.graph_sel + 1) % count;
            }
            KeyCode::Left
            | KeyCode::Up
            | KeyCode::Char('k')
            | KeyCode::Char('h') => {
                self.graph_sel = (self.graph_sel + count - 1) % count;
            }
            KeyCode::Char('1') => {
                self.graph_depth = 1;
                self.graph_sel = 0;
            }
            KeyCode::Char('2') => {
                self.graph_depth = 2;
                self.graph_sel = 0;
            }
            KeyCode::Char('3') => {
                self.graph_depth = 3;
                self.graph_sel = 0;
            }
            KeyCode::Enter => {
                let target = self.graph_visible().get(self.graph_sel).map(|&(i, _)| i);
                if let Some(idx) = target {
                    if self.selected_note_idx()!= Some(idx) {
                        if let Some(cur) = self.selected_note_idx(){
                            self.history.push(cur);
                        }
                        self.forward.clear();
                        self.select_note(idx);
                        self.reset_link_selection();
                    }
                    self.graph_center = idx;
                    self.graph_sel = 0;
                }
            }
            _ => {}
        }
    }

    pub(crate) fn jump_to(&mut self, idx: usize) {
        if self.selected_note_idx()!= Some(idx) {
            if let Some(cur) = self.selected_note_idx(){
                self.history.push(cur);
            }
            self.forward.clear();
        }
        self.open_tab(idx);
    }

    pub(crate) fn open_random_note(&mut self) {
        if self.notes.is_empty() {
            return;
        }
        use std::collections::hash_map::RandomState;
        use std::hash::{BuildHasher, Hasher};
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0);
        let mut h = RandomState::new().build_hasher();
        h.write_u64(nanos);
        h.write_usize(self.selected_note_idx().unwrap_or(0));
        let idx = (h.finish() as usize) % self.notes.len();
        self.jump_to(idx);
        self.status = format!("Random: {}", self.notes[idx].name);
    }

    pub(crate) fn sync_active_tab(&mut self) {
        if let Some(&idx) = self.tabs.get(self.active_tab) {
            self.select_note(idx);
            self.reset_link_selection();
        }
    }

    pub(crate) fn save_tabs(&self) {
        let mut cfg = read_config();
        let val = self
            .tabs
            .iter()
            .filter_map(|&i| self.notes.get(i))
            .map(|n| n.path.to_string_lossy().to_string())
            .collect::<Vec<_>>()
            .join(";");
        cfg.insert("tabs".to_string(), val);
        cfg.insert("active_tab".to_string(), self.active_tab.to_string());
        let _ = write_config(&cfg);
    }

    pub(crate) fn open_tab(&mut self, idx: usize) {
        if let Some(pos) = self.tabs.iter().position(|&t| t == idx) {
            self.active_tab = pos;
        } else {
            self.tabs.push(idx);
            self.active_tab = self.tabs.len() - 1;
        }
        self.select_note(idx);
        self.reset_link_selection();
        self.save_tabs();
    }

    pub(crate) fn next_tab(&mut self) {
        if self.tabs.is_empty() { return; }
        self.active_tab = (self.active_tab + 1) % self.tabs.len();
        self.sync_active_tab();
        self.save_tabs();
    }

    pub(crate) fn prev_tab(&mut self) {
        if self.tabs.is_empty() { return; }
        self.active_tab = if self.active_tab == 0 { self.tabs.len() - 1 } else { self.active_tab - 1 };
        self.sync_active_tab();
        self.save_tabs();
    }

    pub(crate) fn close_active_tab(&mut self) {
        if self.tabs.is_empty() { return; }
        if self.tabs.len() == 1 {
            self.status = "Can't close last tab".to_string();
            return;
        }
        self.tabs.remove(self.active_tab);
        if self.active_tab >= self.tabs.len() {
            self.active_tab = self.tabs.len() - 1;
        }
        self.sync_active_tab();
        self.save_tabs();
    }

    pub(crate) fn pane_note(&self, pane: usize) -> Option<usize> {
        if pane == 1 { self.split_idx } else { self.selected_note_idx() }
    }
    
    #[allow(dead_code)]
    pub(crate) fn set_pane_note(&mut self, pane: usize, idx: usize) {
        if pane == 1 {
            self.split_idx = Some(idx);
            self.split_scroll = 0;
            self.split_cursor = 0;
        } else {
            self.select_note(idx);
            self.reset_link_selection();
        }
    }
    
    pub(crate) fn pane_open_tab(&mut self, pane: usize, idx: usize) {
        if pane == 1 {
            if let Some(pos) = self.split_tabs.iter().position(|&t| t == idx) {
                self.split_active_tab = pos;
            } else {
                self.split_tabs.push(idx);
                self.split_active_tab = self.split_tabs.len() - 1;
            }
            self.split_idx = Some(idx);
            self.split_scroll = 0;
            self.split_cursor = 0;
        } else {
            self.open_tab(idx);
        }
    }
    
    pub(crate) fn pane_jump_to(&mut self, pane: usize, idx: usize) {
        let cur = self.pane_note(pane);
        if cur != Some(idx) {
            if let Some(c) = cur {
                if pane == 1 { self.split_history.push(c); } else { self.history.push(c); }
            }
            if pane == 1 { self.split_forward.clear(); } else { self.forward.clear(); }
        }
        self.pane_open_tab(pane, idx);
    }

    pub(crate) fn any_popup(&self) -> bool {
        self.switcher_open
            || self.prompt_open
            || self.search_open
            || self.tag_open
            || self.graph_open
            || self.help_open
            || self.tasks_open
            || self.recent_open
            || self.health_open
            || self.outline_open
            || self.vault_open
            || self.confirm_delete
            || self.props_open
            || self.palette_open
            || self.find_open
            || self.bookmarks_open
    }

    #[allow(dead_code)]
    pub(crate) fn tick(&mut self) {
        let cur = self.selected_note().map(|n| n.path.clone());
        if cur != self.dwell_path {
            self.dwell_path = cur;
            self.dwell_since = Instant::now();
        } else if let Some(p) = cur {
            if self.dwell_since.elapsed() >= Duration::from_millis(1500)
                && self.recent.first() != Some(&p)
            {
                self.recent.retain(|x| x != &p);
                self.recent.insert(0, p);
                self.recent.truncate(15);
            }
        }
        
        if self.last_check.elapsed() >= Duration::from_secs(2) {
            self.last_check = Instant::now();
            if self.editor.is_none() && !self.any_popup() {
                let now = vault_stamp(&self.vault);
                if now != self.stamp {
                    self.refresh_after_edit();
                    self.status = "Vault changed on disk - reloaded".to_string();
                }
            }
        }
    }

    pub(crate) fn open_trash(&mut self) {
        let mut items: Vec<(PathBuf, String)> = Vec::new();
        if let Ok(rd) = fs::read_dir(self.vault.join(".trash")) {
            for e in rd.flatten() {
                let p = e.path();
                if p.extension().map_or(false, |x| x == "md") {
                    let name = p.file_stem().unwrap_or_default().to_string_lossy().to_string();
                    items.push((p, name));
                }
            }
        }
        items.sort_by(|a, b| a.1.to_lowercase().cmp(&b.1.to_lowercase()));
        self.trash_state.select(if items.is_empty() { None } else { Some(0) });
        self.trash_items = items;
        self.trash_open = true;
    }

    pub(crate) fn restore_trashed(&mut self) {
        let Some(i) = self.trash_state.selected() else { return };
        let Some((from, name)) = self.trash_items.get(i).cloned() else { return };
        let to = self.vault.join(format!("{name}.md"));
        if to.exists() {
            self.status = format!("'{name}' already exists in vault");
            return;
        }
        match fs::rename(&from, &to) {
            Ok(_) => {
                self.status = format!("Restored '{name}'");
                self.trash_items.remove(i);
                self.trash_state.select(if self.trash_items.is_empty() {
                    None
                } else {
                    Some(i.min(self.trash_items.len() - 1))
                });
                self.refresh_after_edit();
            }
            Err(e) => self.status = format!("Restor failted: {e}"),
        }
    }
    
    pub(crate) fn handle_trash_key(&mut self, code: KeyCode) {
        match code {
            KeyCode::Esc | KeyCode::Char('q') => self.trash_open = false,
            KeyCode::Down | KeyCode::Char('j') => self.trash_state.select_next(),
            KeyCode::Up | KeyCode::Char('k') => self.trash_state.select_previous(),
            KeyCode::Enter => self.restore_trashed(),
            KeyCode::Char('D') => {
                let Some(i) = self.trash_state.selected() else { return };
                let Some((path, name)) = self.trash_items.get(i).cloned() else { return };
                if fs::remove_file(&path).is_ok() {
                    self.trash_items.remove(i);
                    self.trash_state.select(if self.trash_items.is_empty(){
                        None
                    } else {
                        Some(i.min(self.trash_items.len() - 1))
                    });
                    self.status = format!("Permanently deleted '{name}'");
                }
            }
            _ => {}
        }
    }

    pub(crate) fn delete_selected(&mut self) {
        let Some(idx) = self.selected_note_idx()else { return };
        let path = self.notes[idx].path.clone();
        let name = self.notes[idx].name.clone();
        let trash = self.vault.join(".trash");
        if fs::create_dir_all(&trash).is_err() {
            self.status = "Could not create the .trash folder".to_string();
            return;
        }
        let mut dest = trash.join(format!("{name}.md"));
        let mut n = 1;
        while dest.exists() {
            dest = trash.join(format!("{name} ({n}).md"));
            n += 1;
        }
        match fs::rename(&path, &dest) {
            Ok(_) => {
                self.refresh_after_edit();
                self.status = format!("Moved '{name}' to .trash");
            }
            Err(e) => self.status = format!("Delete failed: {e}"),
        }
    }

    pub(crate) fn duplicate_selected(&mut self) {
        let Some(idx) = self.selected_note_idx() else { return };
        let src = self.notes[idx].path.clone();
        let name = self.notes[idx].name.clone();
        let dir = src.parent().unwrap_or(&self.vault).to_path_buf();
        let mut dest = dir.join(format!("{name} copy.md"));
        let mut n = 2;
        while dest.exists() {
            dest = dir.join(format!("{name} copy {n}.md"));
            n += 1;
        }
        match fs::copy(&src, &dest) {
            Ok(_) => {
                self.refresh_after_edit();
                if let Some(i) = self.notes.iter().position(|n| n.path == dest) {
                    self.select_note(i);
                    self.reset_link_selection();
                }
                self.status = format!("Duplicated '{name}'");
            }
            Err(e) => self.status = format!("Duplicate failed: {e}"),
        }
    }

    pub(crate) fn copy_note_path(&mut self) {
        let Some(path) = self.selected_note().map(|n| n.path.clone()) else { return };
        let text = path.to_string_lossy().to_string();
        let ok = Command::new("cmd")
            .args(["/C", "clip"])
            .stdin(std::process::Stdio::piped())
            .spawn()
            .and_then(|mut child| {
                if let Some(mut stdin) = child.stdin.take() {
                    use std::io::Write;
                    let _ = stdin.write_all(text.as_bytes());
                }
                child.wait()
            })
            .map(|s| s.success())
            .unwrap_or(false);
        self.status = if ok {
            format!("Copied path: {}", text)
        } else {
            "Could not copy path".to_string()
        };
    }

    pub(crate) fn copy_wiki_link(&mut self) {
        let Some(rel) = self.selected_note().map(|n| n.name.clone()) else { return };
        let text = format!("[[{}]]", rel);
        let ok = Command::new("cmd")
            .args(["/C", "clip"])
            .stdin(Stdio::piped())
            .spawn()
            .and_then(|mut child| {
                if let Some(mut stdin) = child.stdin.take() {
                    use std::io::Write;
                    let _ = stdin.write_all(text.as_bytes());
                }
                child.wait()
            })
            .map(|s| s.success())
            .unwrap_or(false);
        self.status = if ok {
            format!("Copied link: {}", text)
        } else {
            "Could not copy link".to_string()
        };
    }

    pub(crate) fn show_in_explorer(&mut self) {
        let Some(path) = self.selected_note().map(|n| n.path.clone()) else { return };
        let arg = format!("/select,{}", path.to_string_lossy());
        let ok = Command::new("explorer")
            .arg(arg)
            .spawn()
            .is_ok();
        self.status = if ok {
            "Opened in File Explorer".to_string()
        } else {
            "Could not open File Explorer".to_string()
        };
    }

    pub(crate) fn move_selected_to(&mut self, folder: &str) {
        let Some(idx) = self.selected_note_idx() else { return };
        let src = self.notes[idx].path.clone();
        let name = self.notes[idx].name.clone();
        let old_rel = self.notes[idx].rel.clone();
        let dest_dir = if folder.trim().is_empty() {
            self.vault.clone()
        } else {
            self.vault.join(folder.trim().replace('\\', "/"))
        };
        if fs::create_dir_all(&dest_dir).is_err() {
            self.status = "Could not create destination folder".to_string();
            return;
        }
        let dest = dest_dir.join(format!("{name}.md"));
        let new_rel = dest 
            .strip_prefix(&self.vault)
            .unwrap_or(dest.as_path())
            .with_extension("")
            .to_string_lossy()
            .replace('\\', "/");
        if dest == src {
            return;
        }
        if dest.exists() {
            self.status = format!("A note named '{name}' already exists there");
            return;
        }
        match fs::rename(&src, &dest) {
            Ok(_) => {
                let updated = self.update_links_for_move(&old_rel, &new_rel, &name, &src);
                self.refresh_after_edit();
                if let Some(i) = self.notes.iter().position(|n| n.path == dest) {
                    self.select_note(i);
                    self.reset_link_selection();
                }
                self.status = if updated > 0 {
                    format!("Moved '{name}' (updated {updated} links)")
                } else {
                    format!("Moved '{name}'")
                }
            }
            Err(e) => self.status = format!("Move failed: {e}"),
        }
    }

    pub(crate) fn update_links_for_move(&self, old_rel: &str, new_rel: &str, moved_name: &str, moved_src: &Path) -> usize {
        let old_rel_lc = old_rel.to_lowercase();
        let old_name_lc = moved_name.to_lowercase();
        let mut updated = 0;
        for n in  &self.notes {
            if n.path == *moved_src {
                continue;
            }
            let (new_text, nchanged) = rewrite_wiki_links(&n.content, |norm| {
                if norm == old_rel_lc
                    || norm.ends_with(&format!("/{old_rel_lc}"))
                    || norm == old_name_lc
                {
                    Some(new_rel.to_string())
                } else {
                    None
                }
            });
            if nchanged > 0 && fs::write(&n.path, &new_text).is_ok() {
                updated += nchanged;
            }
        }
        updated
    }

    pub(crate) fn rename_tag(&mut self, from: &str, to: &str) {
        let from = from.trim().trim_start_matches('#').to_lowercase();
        let to = to.trim().trim_start_matches('#');
        if from.is_empty() || to.is_empty() || from == to.to_lowercase() {
            return;
        }
        let re = Regex::new(&format!("(?i)#{}", regex::escape(&from))).unwrap();
        let mut changed = 0usize;
        for i in 0..self.notes.len() {
            let text = self.notes[i].content.clone();
            let body = re
                .replace_all(&text, |caps: &regex::Captures| {
                    let end = caps.get(0).map_or(0, |m| m.end());
                    let continues = text[end..].chars().next().map_or(false, |c| {
                        c.is_alphanumeric() || c == '_' || c == '-' || c == '/'
                    });
                    if continues {
                        caps[0].to_string()
                    } else {
                        format!("#{}", to)
                    }
                })
                .into_owned();
            let out = rename_front_tag(&body, &from, to);
            if out != text && fs::write(&self.notes[i].path, &out).is_ok() {
                self.notes[i].content = out;
                self.notes[i].links = parse_links(&self.notes[i].content);
                changed += 1;
            }
        }
        self.refresh_after_edit();
        self.status = format!("Renamed #{} to #{} in {} notes", from, to, changed);
    }

    pub(crate) fn rename_selected(&mut self, new_name: &str) {
        let Some(idx) = self.selected_note_idx()else { return };
        let clean: String = new_name
            .trim()
            .chars()
            .filter(|c| !"\\/:*?\"<>|".contains(*c))
            .collect();
        let old_name = self.notes[idx].name.clone();
        if clean.is_empty() || clean == old_name {
            return;
        }
        let old_path = self.notes[idx].path.clone();
        let new_path = old_path.with_file_name(format!("{clean}.md"));
        if new_path.exists() && clean.to_lowercase() != old_name.to_lowercase() {
            self.status = format!("'{clean}' already exists");
            return;
        }

        let old_rel = self.notes[idx].rel.clone();
        let new_rel = new_path
            .strip_prefix(&self.vault)
            .unwrap_or(new_path.as_path())
            .with_extension("")
            .to_string_lossy()
            .replace('\\', "/");
        let to_fix: Vec<PathBuf> = self
            .notes
            .iter()
            .filter(|n| n.links.iter().any(|l| resolve_link(&self.notes, l) == Some(idx)))
            .map(|n| if n.path == old_path { new_path.clone() } else { n.path.clone() })
            .collect();

        if let Err(e) = fs::rename(&old_path, &new_path) {
            self.status = format!("Rename failed: {e}");
            return;
        }

        let old_name_lc = old_name.to_lowercase();
        let old_rel_lc = old_rel.to_lowercase();
        let mut updated_links = 0usize;
        for p in &to_fix {
            if let Ok(text) = fs::read_to_string(p) {
                let (new_text, nchanged) = rewrite_wiki_links(&text, |norm| {
                    if norm == old_name_lc {
                        Some(clean.clone())
                    } else if norm == old_rel_lc {
                        Some(new_rel.clone())
                    } else if let Some(parent) = norm 
                        .strip_suffix(&format!("/{}", old_name_lc))
                        .map(str::to_string)
                    {
                        Some(format!("{}/{}", parent, clean))
                    } else {
                        None
                    }
                });
                if nchanged > 0 && fs::write(p, &new_text).is_ok() {
                    updated_links += nchanged;
                }
            }
        }

        self.refresh_after_edit();
        let lower = clean.to_lowercase();
        if let Some(i) = self
            .notes
            .iter()
            .position(|n| n.name.to_lowercase() == lower)
        {
        self.select_note(i);
        self.reset_link_selection();
        }
        self.status = format!("Renamed '{old_name}' to '{clean}' ({updated_links} links updated)");
    }

    pub(crate) fn collect_tasks(&mut self) {
        self.tasks.clear();
        for(i, n) in self.notes.iter().enumerate() {
            let mut in_code = false;
            for (ln, line) in n.content.lines().enumerate() {
                if line.trim_start().starts_with("```") {
                    in_code = !in_code;
                    continue;
                }
                if in_code {
                    continue;
                }
                if let Some((done, text)) = parse_task(line.trim_start()) {
                    if done && !self.tasks_show_done {
                        continue;
                    }
                    self.tasks.push(TaskItem {
                        note: i,
                        line: ln,
                        done,
                        text: text.to_string(),
                    });
                }
            }
        }
        let sel = self
            .task_state
            .selected()
            .unwrap_or(0)
            .min(self.tasks.len().saturating_sub(1));
        self.task_state
            .select(if self.tasks.is_empty() { None } else { Some(sel) });
    }

    pub(crate) fn open_tasks(&mut self) {
        self.tasks_open = true;
        self.task_state.select(Some(0));
        self.collect_tasks();
    }

    pub(crate) fn toggle_task(&mut self) {
        let Some(sel) = self.task_state.selected() else { return };
        let Some(t) = self.tasks.get(sel) else { return };
        let (ni, ln) = (t.note, t.line);
        let path = self.notes[ni].path.clone();
        let mut out: Vec<String> = self.notes[ni]
            .content
            .lines()
            .map(|l| l.to_string())
            .collect();
        if let Some(line) = out.get_mut(ln) {
            if line.contains("[ ]") {
                *line = line.replacen("[ ]", "[x]", 1);
            } else if line.contains("[x]") {
                *line = line.replacen("[x]", "[ ]", 1);
            } else if line.contains("[X]") {
                *line = line.replacen("[X]", "[ ]", 1);
            }
        }
        let new = format!("{}\n", out.join("\n"));
        if fs::write(&path, &new).is_ok() {
            self.notes[ni].links = parse_links(&new);
            self.notes[ni].content = new;
            self.stamp = vault_stamp(&self.vault);
            self.status = "Task updated".to_string();
        }
        self.collect_tasks();
    }

    pub(crate) fn toggle_task_at_line(&mut self, ln: usize) {
        let Some(ni) = self.selected_note_idx() else { return };
        let path = self.notes[ni].path.clone();
        let mut out: Vec<String> = self.notes[ni]
            .content
            .lines()
            .map(|l| l.to_string())
            .collect();
        if let Some(line) = out.get_mut(ln) {
            if line.contains("[ ]") {
                *line = line.replacen("[ ]", "[x]", 1);
            } else if line.contains("[x]") {
                *line = line.replacen("[x]", "[ ]", 1);
            } else if line.contains("[X]") {
                *line = line.replacen("[X]", "[ ]", 1);
            } else {
                return;
            }
            let new = out.join("\n") + "\n";
            let _ = fs::write(&path, &new);
            self.notes[ni].content =new;
            self.notes[ni].links = parse_links(&self.notes[ni].content);
            self.status = "Toggled task".to_string();
        }
    }

    pub(crate) fn handle_tasks_key(&mut self, code: KeyCode) {
        match code {
            KeyCode::Esc | KeyCode::Char('q') => self.tasks_open = false,
            KeyCode::Down | KeyCode::Char('j') => self.task_state.select_next(),
            KeyCode::Up | KeyCode::Char('k') => self.task_state.select_previous(),
            KeyCode::Char(' ') | KeyCode::Char('x') => self.toggle_task(),
            KeyCode::Char('a') => {
                self.tasks_show_done = !self.tasks_show_done;
                self.collect_tasks();
            }
            KeyCode::Enter => {
                let target = self
                    .task_state
                    .selected()
                    .and_then(|i| self.tasks.get(i))
                    .map(|t| t.note);
                if let Some(idx) = target {
                    self.jump_to(idx);
                }
                self.tasks_open = false;
            }
            _ => {}
        }
    }

    pub(crate) fn open_outline(&mut self) {
        let Some(n) = self.selected_note() else { return };
        let mut items: Vec<(usize, usize, String)> = Vec::new();
        let mut in_code = false;
        let mut in_front = false;
        for (ln, raw) in n.content.lines().enumerate() {
            if ln == 0 && raw.trim() == "---" {
                in_front = true;
                continue;
            }
            if in_front {
                if raw.trim() == "---" {
                    in_front = false;
                }
                continue;
            }
            if raw.trim_start().starts_with("```"){
                in_code = !in_code;
                continue;
            }
            if in_code {
                continue;
            }
            let trimmed = raw.trim_start();
            let level = trimmed.chars().take_while(|&c| c == '#').count();
            if (1..=6).contains(&level) && trimmed.chars().nth(level) == Some(' ') {
                items.push((level, ln, trimmed[level + 1..].trim().to_string()));
            }
        }
        self.outline_state
            .select(if items.is_empty() { None } else { Some(0) });
        self.outline_items = items;
        self.outline_open = true;
    }

    pub(crate) fn handle_outline_key(&mut self, code: KeyCode) {
        match code {
            KeyCode::Esc | KeyCode::Char('q') => self.outline_open = false,
            KeyCode::Down | KeyCode::Char('j') => self.outline_state.select_next(),
            KeyCode::Up | KeyCode::Char('k') => self.outline_state.select_previous(),
            KeyCode::Enter => {
                let target = self
                    .outline_state
                    .selected()
                    .and_then(|i| self.outline_items.get(i))
                    .map(|(_, ln, _)| *ln);
                if let (Some(ln), Some(idx)) = (target, self.list_state.selected()) {
                    self.scroll_to_line(idx, ln);
                }
                self.outline_open = false;
            }
            _ => {}
        }
    }

    pub(crate) fn open_vaults(&mut self) {
        self.vault_items = known_vaults(&self.vault);
        self.vault_state.select(Some(0));
        self.vault_open = true;
    }

    pub(crate) fn handle_vault_key(&mut self, code: KeyCode) {
        match code {
            KeyCode::Esc | KeyCode::Char('q') => self.vault_open = false,
            KeyCode::Down | KeyCode::Char('j') => self.vault_state.select_next(),
            KeyCode::Up | KeyCode::Char('k') => self.vault_state.select_previous(),
            KeyCode::Enter => {
                let target = self
                    .vault_state
                    .selected()
                    .and_then(|i| self.vault_items.get(i).cloned());
                self.vault_open = false;
                if let Some(p) = target {
                    if p != self.vault {
                        *self = App::new(&p);
                        let name = p
                            .file_name()
                            .map(|s| s.to_string_lossy().to_string())
                            .unwrap_or_else(|| p.display().to_string());
                        self.status = format!("Opened vault {name}");
                    }
                }
            }
            _ => {}
        }
    }

    pub(crate) fn toggle_bookmark(&mut self) {
        let Some(path) = self.selected_note().map(|n| n.path.clone()) else { return };
        if let Some(pos) = self.bookmarks.iter().position(|p| *p == path) {
            self.bookmarks.remove(pos);
            self.status = "Bookmark removed".to_string();
        } else {
            let name = self.selected_note().map(|n| n.name.clone()).unwrap_or_default();
            self.bookmarks.push(path);
            self.status = format!("Bookmarked '{name}'");
        }
        self.save_bookmarks();
    }

    pub(crate) fn save_bookmarks(&self) {
        let mut cfg = read_config();
        let val = self
            .bookmarks
            .iter()
            .map(|p| p.to_string_lossy().to_string())
            .collect::<Vec<_>>()
            .join(";");
        cfg.insert("bookmarks".to_string(), val);
        let _ = write_config(&cfg);
    }

    pub(crate) fn open_bookmarks(&mut self) {
        self.bookmark_items = self
            .bookmarks
            .iter()
            .filter_map(|p| self.notes.iter().position(|n| n.path == *p))
            .collect();
        self.bookmark_state.select(if self.bookmark_items.is_empty() {
            None
        } else {
            Some(0)
        });
        self.bookmarks_open = true;
    }

    pub(crate) fn handle_bookmarks_key(&mut self, code: KeyCode) {
        match code {
            KeyCode::Esc | KeyCode::Char('q') => self.bookmarks_open = false,
            KeyCode::Down | KeyCode::Char('j') => self.bookmark_state.select_next(),
            KeyCode::Up | KeyCode::Char('k') => self.bookmark_state.select_previous(),
            KeyCode::Enter => {
                let target = self
                    .bookmark_state
                    .selected()
                    .and_then(|i| self.bookmark_items.get(i).copied());
                if let Some(idx) = target {
                    self.jump_to(idx);
                }
                self.bookmarks_open = false;
            }
            KeyCode::Char('d') | KeyCode::Delete => {
                if let Some(sel) = self.bookmark_state.selected() {
                    if let Some(note_idx) = self.bookmark_items.get(sel).copied() {
                        let path = self.notes[note_idx].path.clone();
                        self.bookmarks.retain(|p| *p != path);
                        self.save_bookmarks();
                        self.open_bookmarks();
                    }
                }
            }
            _ => {}
        }
    }

    pub(crate) fn open_recent(&mut self) {
        let current = self.list_state.selected();
        self.recent_items = self
            .recent
            .iter()
            .filter_map(|p| self.notes.iter().position(|n| n.path == *p))
            .filter(|&i| Some(i) != current)
            .collect();
        self.recent_state.select(if self.recent_items.is_empty() {
            None
        } else {
            Some(0)
        });
        self.recent_open = true;
    }

    pub(crate) fn open_props(&mut self) {
        let content = match self.selected_note() {
            Some(n) => n.content.clone(),
            None => {
                self.status = "No note selected".to_string();
                return;
            }
        };
        let mut items = Vec::new();
        if content.starts_with("---") {
            for line in content.lines().skip(1) {
                let t = line.trim();
                if t == "---" {
                    break;
                }
                if t.is_empty() || t.starts_with('-') {
                    continue;
                }
                if let Some((key, value)) = t.split_once(':') {
                    items.push((key.trim().to_string(), value.trim().to_string()));
                }
            }
        }
        self.props_items = items;
        self.props_state.select(if self.props_items.is_empty() {
            None
        } else {
            Some(0)
        });
        self.props_open = true;
        if self.props_items.is_empty() {
            self.status = "No frontmatter properties in this note".to_string();
        }
    }

    pub(crate) fn add_props(&mut self, spec: &str) {
        let Some(idx) = self.selected_note_idx() else {
            return;
        };
        let Some((key, value)) = spec.split_once(':') else {
            self.status = "Use key: value to add a property".to_string();
            return;
        };
        let mut lines: Vec<String> = self.notes[idx]
            .content
            .lines()
            .map(|s| s.to_string())
            .collect();
        if lines.first().map(|s| s.as_str()) == Some("---") {
            let mut end = None;
            for (i, l) in lines.iter().enumerate().skip(1) {
                if l.trim() == "---" {
                    end = Some(i);
                    break;
                }
            }
            lines.insert(end.unwrap_or(1), format!("{}: {}", key, value.trim()));
        } else {
            let mut fresh = vec![
                "---".to_string(),
                format!("{}: {}", key, value.trim()),
                "---".to_string(),
            ];
            fresh.extend(lines);
            lines = fresh;
        }
        let mut text = lines.join("\n");
        text.push('\n');
        if fs::write(&self.notes[idx].path, text).is_ok() {
            self.refresh_after_edit();
            self.open_props();
            self.status = format!("Added {}", key);
        } else {
            self.status = "Could not write note".to_string();
        }
    }

    pub(crate) fn save_props(&mut self, value: &str) {
        let Some(idx) = self.selected_note_idx() else {
            return;
        };
        let Some(sel) = self.props_state.selected() else {
            return;
        };
        let mut lines: Vec<String> = self.notes[idx]
            .content
            .lines()
            .map(|s| s.to_string())
            .collect();
        let mut end = None;
        if lines.first().map(|s| s.as_str()) == Some("---") {
            for (i, l) in lines.iter().enumerate().skip(1) {
                if l.trim() == "---" {
                    end = Some(i);
                    break;
                }
            }
        }
        if let Some(end) = end {
            let mut n = 0usize;
            for l in lines.iter_mut().take(end).skip(1) {
                let t = l.trim_start();
                if t.is_empty() || t.starts_with('-') {
                    continue;
                }
                if let Some((key, _)) = t.split_once(':') {
                    if n == sel {
                        *l = format!("{}: {}", key.trim(), value);
                        break;
                    }
                    n += 1;
                }
            }
            let mut text =lines.join("\n");
            text.push('\n');
            if fs::write(&self.notes[idx].path, text).is_ok() {
                self.reload();
                self.open_props();
                self.status = "Property updated".to_string();
            } else {
                self.status = "Could not write note".to_string();
            }
        }
    }

    pub(crate) fn handle_props_key(&mut self, code: KeyCode) {
        match code {
            KeyCode::Esc | KeyCode::Char('q') => self.props_open = false,
            KeyCode::Down | KeyCode::Char('j') => self.props_state.select_next(),
            KeyCode::Up | KeyCode::Char('k') => self.props_state.select_previous(),
            KeyCode::Char('a') => {
                self.prompt_text.clear();
                self.prompt_prop = true;
                self.prompt_prop_new = true;
                self.prompt_open = true;
            }
            KeyCode::Enter => {
                let edit = self
                    .props_state
                    .selected()
                    .and_then(|i| self.props_items.get(i))
                    .map(|(_, v)| v.clone());
                if let Some(value) = edit {
                    self.prompt_text = value;
                    self.prompt_prop = true;
                    self.prompt_prop_new = false;
                    self.prompt_open = true;
                }
            }
            _ => {}
        }
    }

    pub(crate) fn open_health(&mut self) {
        use std::collections::HashSet;
        let mut names: HashSet<String> = HashSet::new();
        for n in self.notes.iter() {
            names.insert(n.name.to_lowercase());
            names.insert(n.rel.to_lowercase());
        }
        
        let mut linked_to: HashSet<usize> = HashSet::new();
        for (i, n) in self.notes.iter().enumerate() {
            for l in &n.links {
                if let Some(t) = resolve_link(&self.notes, l) {
                    if t != i {
                        linked_to.insert(t);
                    }
                }
            }
        }

        let mut items: Vec<(usize, String)> = Vec::new();

        for (i, n) in self.notes.iter().enumerate() {
            let mut seen: HashSet<&String> = HashSet::new();
            for l in &n.links {
                if !names.contains(l) && seen.insert(l) {
                    items.push((i, format!("missing [[{l}]] in {}", n.name)));
                }
            }
        }

        for (i, n) in self.notes.iter().enumerate() {
            let has_out = n.links.iter().any(|l| resolve_link(&self.notes, l).map_or(false, |t| t != i));
            let has_in = linked_to.contains(&i);
            if !has_out && !has_in {
                items.push((i, format!("orphan {}", n.name)));
            }
        }

        let wiki_re = Regex::new(r"\[\[[^\]]*\]\]").unwrap();
        for (i, n) in self.notes.iter().enumerate() {
            let plain = wiki_re.replace_all(&n.content, "").to_string();
            for (j, target) in self.notes.iter().enumerate() {
                if i == j || target.name.len() < 3 {
                    continue;
                }
                let re = regex::RegexBuilder::new(&format!(r"\b{}\b", regex::escape(&target.name)))
                    .case_insensitive(true)
                    .build()
                    .unwrap();
                if re.is_match(&plain) {
                    items.push((i, format!("unlinked '{}' in {}", target.name, n.name)));
                }
            }
        }

        self.health_state
            .select(if items.is_empty() { None } else { Some(0) });
        self.health_items = items;
        self.health_open = true;
    }

    pub(crate) fn handle_health_key(&mut self, code: KeyCode) {
        match code {
            KeyCode::Esc | KeyCode::Char('q') => self.health_open = false,
            KeyCode::Down | KeyCode::Char('j') => self.health_state.select_next(),
            KeyCode::Up | KeyCode::Char('k') => self.health_state.select_previous(),
            KeyCode::Enter => {
                let target = self
                    .health_state
                    .selected()
                    .and_then(|i| self.health_items.get(i))
                    .map(|(idx, _)| *idx);
                if let Some(idx) = target {
                    self.jump_to(idx);
                }
                self.health_open = false;
            }
            _ => {}
        }
    }

    pub(crate) fn handle_recent_key(&mut self, code: KeyCode) {
        match code {
            KeyCode::Esc | KeyCode::Char('q') => self.recent_open = false,
            KeyCode::Down | KeyCode::Char('j') => self.recent_state.select_next(),
            KeyCode::Up | KeyCode::Char('k') => self.recent_state.select_previous(),
            KeyCode::Enter => {
                let target = self
                    .recent_state
                    .selected()
                    .and_then(|i| self.recent_items.get(i).copied());
                if let Some(idx) = target {
                    self.jump_to(idx);
                }
                self.recent_open = false;
            }
            _ => {}
        }
    }

    pub(crate) fn handle_prompt_key(&mut self, code: KeyCode) {
        match code {
            KeyCode::Esc => {
                self.prompt_open = false;
                self.prompt_prop = false;
                self.prompt_move = false;
                self.prompt_rename = false;
                self.prompt_tag = false;
            }
            KeyCode::Enter => {
                let name = std::mem::take(&mut self.prompt_text);
                self.prompt_open = false;
                if self.prompt_prop {
                    let is_new = self.prompt_prop_new;
                    self.prompt_prop = false;
                    self.prompt_prop_new = false;
                    if is_new {
                        self.add_props(&name);
                    } else {
                        self.save_props(&name);
                    }
                } else if self.prompt_move {
                    self.prompt_move = false;
                    self.move_selected_to(&name);
                } else if self.prompt_rename {
                    self.prompt_rename = false;
                    self.rename_selected(&name); 
                } else if self.prompt_tag {
                    self.prompt_tag = false;
                    let from = std::mem::take(&mut self.tag_rename_from);
                    self.rename_tag(&from, &name);
                    self.open_tags();
                } else {
                    self.create_note(&name);
                }
            }
            KeyCode::Backspace => {
                self.prompt_text.pop();
            }
            KeyCode::Char(c) => self.prompt_text.push(c),
            _ => {}
        }
    }

    #[allow(dead_code)]
    pub(crate) fn follow_editor_link(&mut self) {
        let Some(ta) = self.editor.as_ref() else { return };
        let (row, col) = ta.cursor();
        let Some(line) = ta.lines().get(row) else { return };
        let chars: Vec<char> = line.chars().collect();
        if chars.is_empty() { return; }
        let c = col.min(chars.len().saturating_sub(1));
        let left = chars[..=c].iter().collect::<String>().rfind("[[");
        let right_rel = chars[c..].iter().collect::<String>().find("]]");
        let Some(l) = left else {
            self.status = "No [[link]] under cursor".to_string();
            return;
        };
        let Some(r) = right_rel else {
            self.status = "No [[link]] under cursor".to_string();
            return;
        };
        let r_abs = c + r + 2;
        if r_abs <= l + 2 || l + 2 > chars.len() { return; }
        let inner: String = chars[l + 2..r_abs - 2].iter().collect();
        let target = inner.split('|').next().unwrap_or(&inner).trim().to_string();
        if target.is_empty() { return; }

        if self.editor_dirty { self.save_editor(); }
        self.editor = None;
        let pane = if self.split { self.pane_focus } else { 0 };
        self.open_link_target(pane, &target);
    }

    #[allow(dead_code)]
    pub(crate) fn open_switcher(&mut self) {
        self.switcher_open = true;
        self.query.clear();
        self.update_matches();
    }

    pub(crate) fn update_matches(&mut self) {
        let q = self.query.trim().to_string();
        let mut items: Vec<SwitcherItem> = Vec::new();
        if let Some(rest) = q.strip_prefix('>') {
            let q = rest.trim().to_string();
            for (label, code) in Self::palette_actions() {
                if q.is_empty() || fuzzy(&q, &label) {
                    items.push(SwitcherItem::Command(label, code));
                }
            }
        } else if let Some(rest) = q.strip_prefix('#') {
            let q = rest.trim().to_lowercase();
            let mut tags: Vec<String> = Vec::new();
            for n in &self.notes {
                for t in parse_tags(&n.content) {
                    if !tags.contains(&t) {
                        tags.push(t);
                    }
                }
            }
            tags.sort();
            for t in tags {
                if q.is_empty() || t.contains(&q) {
                    items.push(SwitcherItem::Tag(t));
                }
            }
        } else if let Some(rest) = q.strip_prefix('@') {
            let q = rest.trim().to_lowercase();
            'outer: for (i, n) in self.notes.iter().enumerate() {
                let mut in_code = false;
                let mut in_front = false;
                for (ln, raw) in n.content.lines().enumerate() {
                    if ln == 0 && raw.trim() == "---" {
                        in_front = true;
                        continue;
                    }
                    if in_front {
                        if raw.trim() == "---" {
                            in_front = false;
                        }
                        continue;
                    }
                    if raw.trim_start().starts_with("```") {
                        in_code = !in_code;
                        continue;
                    }
                    if in_code {
                        continue;
                    }
                    let trimmed = raw.trim_start();
                    let level = trimmed.chars().take_while(|&c| c == '#').count();
                    if (1..=6).contains(&level) && trimmed.chars().nth(level) == Some(' ') {
                        let text = trimmed[level + 1..].trim().to_string();
                        if q.is_empty()
                            || text.to_lowercase().contains(&q)
                            || n.name.to_lowercase().contains(&q)
                            || n.rel.to_lowercase().contains(&q)
                        {
                            items.push(SwitcherItem::Heading(i, ln, text));
                            if items.len() >= 200 {
                                break 'outer;
                            }
                        }
                    }
                }
            }
        } else {
            let ql = q.to_lowercase();
            let mut m: Vec<usize> = self
                .notes
                .iter()
                .enumerate()
                .filter(|(_, n)| {
                    q.is_empty() 
                    || fuzzy(&q, &n.rel) 
                    || fuzzy(&q, &n.name)
                })
                .map(|(i, _)| i)
                .collect();
            m.sort_by_key(|&i| {
                let n = self.notes[i].rel.to_lowercase();
                (!n.starts_with(&ql), n.len())
            });
            m.truncate(200);
            items = m.into_iter().map(SwitcherItem::Note).collect();
        }
        self.matches = items;
        self.switcher_state
            .select(if self.matches.is_empty() { None } else { Some(0) });
    }

    pub(crate) fn handle_switcher_key(&mut self, code: KeyCode) {
        match code {
            KeyCode::Esc => self.switcher_open = false,
            KeyCode::Down => self.switcher_state.select_next(),
            KeyCode::Up => self.switcher_state.select_previous(),
            KeyCode::Enter => {
                let picked = self
                    .switcher_state
                    .selected()
                    .and_then(|i| self.matches.get(i).cloned());
                self.switcher_open = false;
                let Some(item) = picked else {
                    return;
                };
                match item {
                    SwitcherItem::Note(idx) => {
                        if let Some(cur) = self.selected_note_idx() {
                            self.history.push(cur);
                        }
                        self.forward.clear();
                        self.jump_to(idx);
                    }
                    SwitcherItem::Heading(idx, ln, _) => {
                        if let Some(cur) = self.selected_note_idx() {
                            self.history.push(cur);
                        }
                        self.forward.clear();
                        self.jump_to(idx);
                        self.scroll_to_line(idx, ln);
                    }
                    SwitcherItem::Tag(tag) => {
                        self.open_tag(&tag);
                    }
                    SwitcherItem::Command(_, cmd) => {
                        self.handle_key(cmd);
                    }
                }
            }
            KeyCode::Backspace => {
                self.query.pop();
                self.update_matches();
            }
            KeyCode::Char(c) => {
                self.query.push(c);
                self.update_matches();
            }
            _ => {}
        }
    }

    pub(crate) fn move_note_selection(&mut self, delta: i32) {
        if self.notes.is_empty() {
            return;
        }
        let mut next = self.list_state.selected().unwrap_or(0) as i32;
        loop {
            next += delta;
            if next < 0 || next >= self.rows.len() as i32 {
                return;
            }
            if matches!(self.rows[next as usize], TreeRow::Note(_)) {
                break;
            }
        }
        self.list_state.select(Some(next as usize));
        self.reset_link_selection();
    }

    pub(crate) fn follow_link(&mut self) {
        let Some(note) = self.selected_note() else { return };
        let Some(i) = self.link_state.selected() else { return };
        let Some(target) = note.links.get(i).clone() else { return };
        let original = link_original(&note.content, &target).unwrap_or_else(|| target.clone());
        let pane = if self.split { self.pane_focus } else { 0 };
        self.open_link_target(pane, &original);
    }

    pub(crate) fn go_back(&mut self) {
        if let Some(prev) = self.history.pop() {
            if let Some(cur) = self.selected_note_idx(){
                self.forward.push(cur);
            }
            self.select_note(prev);
            self.reset_link_selection();
        }
    }

    pub(crate) fn go_forward(&mut self) {
        if let Some(next) = self.forward.pop() {
            if let Some(cur) = self.selected_note_idx(){
                self.history.push(cur);
            }
            self.select_note(next);
            self.reset_link_selection();
        }
    }

    pub(crate) fn click_tab(&mut self, x: u16) {
        let cx = x.saturating_sub(self.tabs_area.x) as i32;
        let mut pos: i32 = -(self.tab_scroll as i32);
        let tabs = self.tabs.clone();
        for (i, note_idx) in tabs.iter().copied().enumerate() {
            let name_len = self
                .notes
                .get(note_idx)
                .map(|n| n.name.chars().count())
                .unwrap_or(1) as i32;
            let w = name_len + 3;
            if cx >= pos && cx < pos + w {
                self.active_tab = i;
                self.sync_active_tab();
                self.save_tabs();
                return;
            }
            pos += w;
        }
    }

    pub(crate) fn middle_click(&mut self, x: u16, y: u16) {
        if self.editor.is_some() || self.any_popup() {
            return;
        }
        if y != self.tabs_area.y {
            return;
        }
        let cx = x.saturating_sub(self.tabs_area.x) as i32;
        let mut pos: i32 = -(self.tab_scroll as i32);
        let tabs = self.tabs.clone();
        for (i, note_idx) in tabs.iter().copied().enumerate() {
            let name_len = self
                .notes
                .get(note_idx)
                .map(|n| n.name.chars().count())
                .unwrap_or(1) as i32;
            let w = name_len + 3;
            if cx >= pos && cx < pos + w {
                self.active_tab = i;
                self.close_active_tab();
                return;
            }
            pos += w;
        }
    }

    pub(crate) fn handle_click(&mut self, x: u16, y: u16) {
        if self.graph_open {
            if let Some(idx) = self
                .graph_hit
                .iter()
                .find(|(x1, x2, gy, _)| *gy == y && x >= *x1 && x < *x2)
                .map(|(_, _, _, i)| *i)
            {
                if let Some(pos) = self.graph_visible().iter().position(|&(i, _)| i == idx) {
                    self.graph_sel = pos;
                    self.handle_graph_key(KeyCode::Enter);
                }
            }
            return;
        }
        if self.editor.is_some() || self.any_popup() {
            return;
        }
        if y == self.tabs_area.y
            && x >= self.tabs_area.x
            && x < self.tabs_area.x + self.tabs_area.width
        {
            self.click_tab(x);
            return;
        }
        if let Some(row) = row_in(self.notes_area, x, y) {
            let idx = row + self.list_state.offset();
            if idx < self.notes.len() {
                self.focus = Focus::Notes;
                let p = if self.split { self.pane_focus } else { 0 };
                self.pane_jump_to(p, idx);
            }
        } else if let Some(row) = row_in(self.links_rect, x, y) {
            let idx = row + self.link_state.offset();
            let count = self.selected_note().map_or(0, |n| n.links.len());
            if idx < count {
                self.focus = Focus::Links;
                self.link_state.select(Some(idx));
                self.follow_link();
            }
        } else if let Some(row) = row_in(self.back_rect, x, y) {
            let idx = row + self.back_state.offset();
            let target = self.backlinks().get(idx).cloned();
            if let Some((note_idx, ln, _)) = target {
                self.focus = Focus::Backlinks;
                self.back_state.select(Some(idx));
                let p = if self.split { self.pane_focus } else { 0 };
                self.pane_jump_to(p, note_idx);
                self.scroll_to_line(note_idx, ln);
            }
        } else if let Some(ln) = self
            .clickable_tasks
            .iter()
            .find(|(tx, ty, _)| *ty == y && x >= *tx && x <= tx.saturating_add(4))
            .map(|(_, _, ln)| *ln)
        {
            self.toggle_task_at_line(ln); 
        } else if let Some((_, _, tag)) = self
            .clickable_tags
            .iter()
            .find(|(tx, ty, _)| *tx == x && *ty == y)
            .map(|(tx, ty, t)| (*tx, *ty, t.clone()))
        {
            self.open_tag(&tag);
        } else if let Some((path, pane)) = self
            .clickable_images
            .iter()
            .find(|(ix, iy, iw, ih, _, _)| {
                x >= *ix && x < ix.saturating_add(*iw) && y >= *iy && y < iy.saturating_add(*ih)
            })
            .map(|(_, _, _, _, p, pane)| (p.clone(), *pane))
        {
            let pane = if self.split { pane } else { 0 };
            if self.split { self.pane_focus = pane; }
            self.open_image(&path);
        } else if let Some((_, _, link, pane)) = self.preview_click(x, y) {
            let pane = if self.split { pane } else { 0 };
            if self.split { self.pane_focus = pane; }
            self.open_link_target(pane, &link);
        } else if false {

        }
    }

    pub(crate) fn preview_click(&self, x: u16, y: u16) -> Option<(u16, u16, String, usize)> {
        self.clickable_links
            .iter()
            .find(|(lx, ly, _, _)| *lx == x && *ly == y)
            .map(|(lx, ly, link, pane)| (*lx, *ly, link.clone(), *pane))
    }

    pub(crate) fn register_image_hits(
        &mut self,
        hits: Vec<(usize, usize, PathBuf)>,
        area: Rect,
        scroll: u16,
        pane: usize,
    ) {
        let top_edge = area.y as i32 + 1;
        let bottom_edge = area.y as i32 + area.height as i32 - 1;
        let left = area.x + 1;
        let w = area.width.saturating_sub(2);
        for (line, height, path) in hits {
            let top = top_edge + line as i32 - scroll as i32;
            let bottom = top + height as i32;
            if bottom <= top_edge || top >= bottom_edge {
                continue;
            }
            let t = top.max(top_edge) as u16;
            let b = bottom.min(bottom_edge) as u16;
            if b > t {
                self.clickable_images.push((left, t, w, b - t, path, pane));
            }
        }
    }

    pub(crate) fn open_image(&mut self, path: &Path) {
        #[cfg(target_os = "windows")]
        let spawned = Command::new("explorer").arg(path).spawn();
        #[cfg(not(target_os = "windows"))]
        let spawned = Command::new("xdg-open").arg(path).spawn();
        match spawned {
            Ok(_) => self.status = format!("Opened {}", path.display()),
            Err(e) => self.status = format!("Could not open image: {e}"),
        }
    }

    pub(crate) fn backlinks(&self) -> Vec<(usize, usize, String)> {
        let Some(sel) = self.selected_note_idx() else {
            return Vec::new();
        };
        let mut out = Vec::new();
        for (i, n) in self.notes.iter().enumerate() {
            if i == sel { continue; }
            for (ln, line) in n.content.lines().enumerate() {
                let linked = parse_links(line).iter().any(|l| resolve_link(&self.notes, l) == Some(sel));
                if linked {
                    let clean: String = line.split_whitespace().collect::<Vec<_>>().join(" ");
                    let mut snippet: String = clean.chars().take(80).collect();
                    if clean.chars().count() > 80 {
                        snippet.push_str("...");
                    }
                    out.push((i, ln, snippet));
                    break;
                }
            }
        }
        let target = &self.notes[sel];
        let mut names: Vec<String> = vec![target.name.to_lowercase()];
        names.extend(
            parse_aliases(&target.content)
                .into_iter()
                .map(|a| a.to_lowercase()),
        );
        names.retain(|s| s.chars().count() >= 3);
        if !names.is_empty() {
            for (i, n) in self.notes.iter().enumerate() {
                if i == sel || out.iter().any(|(j, _, _)| *j == i) {
                    continue;
                }
                let found = n.content.lines().enumerate().find(|(_, line)| {
                    let low = line.to_lowercase();
                    names.iter().any(|nm| low.contains(nm.as_str()))
                });
                let Some((ln, line)) = found else { continue };
                let clean: String = line.split_whitespace().collect::<Vec<_>>().join(" ");
                let mut snippet: String = clean.chars().take(80).collect();
                if clean.chars().count() > 80 {
                    snippet.push_str("...");
                }
                snippet.insert_str(0, "≈ ");
                out.push((i, ln, snippet));
            }
        }
        out
    }

    pub(crate) fn render_preview_clicks(&mut self, area: Rect, content: &str, pane: usize) {
        {
            let scroll = if pane == 1 { self.split_scroll } else { self.preview_scroll } as usize;
            for (ln, line) in content.lines().enumerate() {
                if ln < scroll { continue; }
                let y = area.y + 1 + (ln - scroll) as u16;
                if y > area.y + area.height.saturating_sub(1) {
                    return;
                }
                let trimmed = line.trim_start();
                if pane == 0 && parse_task(trimmed).is_some() {
                    let indent = line.len().saturating_sub(trimmed.len()) as u16;
                    self.clickable_tasks.push((area.x + 1 + indent, y, ln));
                }
                let mut x = area.x + 1;
                for word in line.split_whitespace() {
                    let word_len = word.chars().count() as u16;
                    let word_end = x + word_len;
                    if word_end > area.x + area.width {
                        break;
                    }
                    if word.starts_with("[[") && word.ends_with("]]") {
                        let inner = &word[2..word.len() - 2];
                        let link_text = inner.split('|').next().unwrap_or(inner).trim();
                        if !link_text.is_empty() {
                            self.clickable_links.push((x, y, link_text.to_string(), pane));
                        }
                    } else if word.starts_with('[') && !word.starts_with("[[") {
                        if let Some(mid) = word.find("](") {
                            let rest = &word[mid + 2..];
                            if let Some(end) = rest.find(')') {
                                let raw = rest[..end].trim();
                                let (path, hash) = raw.split_once('#').unwrap_or((raw, ""));
                                let path = path.trim_end_matches(".md");
                                if !path.is_empty() || !hash.is_empty() && !path.starts_with("http") {
                                    let mut link = path.to_string();
                                    if !hash.is_empty() {
                                        link.push('#');
                                        link.push_str(hash);
                                    }
                                    self.clickable_links.push((x, y, link, pane));
                                }
                            }
                        }
                    } else if word.starts_with("#") && word.chars().all(|c| c.is_alphanumeric() || c == '_' || c == '-') {
                        let tag_text = &word[1..];
                        self.clickable_tags.push((x, y, tag_text.to_string()));
                    }
                    x += word_len as u16 + 1;
                }
            }
        }
    }

    pub(crate) fn palette_actions() -> Vec<(String, KeyCode)> {
        [
            ("New note", 'n'),
            ("Daily note", 'd'),
            ("Toggle hints", 'H'),
            ("Search and replace", '/'),
            ("Find in note", 'f'),
            ("Tags", 't'),
            ("Graph view", 'g'),
            ("Tasks", 'T'),
            ("Recent notes", 'o'),
            ("Toggle bookmark", 'b'),
            ("Bookmarks", 'B'),
            ("Random note", 'z'),
            ("Next tab", ']'),
            ("Previus tab", '['),
            ("Close tab", 'x'),
            ("Toggle split pane", '\\'),
            ("Pin note to split", '|'),
            ("Health check", 'u'),
            ("Outline", 'O'),
            ("Properties", 'p'),
            ("Rename note", 'R'),
            ("Duplicate note", 'Y'),
            ("Copy note path", 'C'),
            ("Copy wiki link", 'v'),
            ("Show in File Explorer", 'W'),
            ("Move note", 'm'),
            ("Trash", 'X'),
            ("Switch vault", 'G'),
            ("Help", '?'),
            ("Sort notes", 's'),
            ("Edit note", 'e'),
            ("External editor", 'E'),
            ("Delete note", 'D'),
            ("Reload vault", 'r'),
            ("Back", 'h'),
            ("Forward", 'l'),
            ("Quit", 'q'),
        ]
        .iter()
        .map(|(label, c)| (label.to_string(), KeyCode::Char(*c)))
        .collect()
    }

    pub(crate) fn open_palette(&mut self) {
        self.palette_open = true;
        self.palette_query.clear();
        self.update_palette();
    }

    pub(crate) fn update_palette(&mut self) {
        let q = self.palette_query.clone();
        self.palette_matches = Self::palette_actions()
            .into_iter()
            .filter(|(label, _)| fuzzy(&q, label))
            .collect();
        self.palette_state.select(if self.palette_matches.is_empty() {
            None
        } else {
            Some(0)
        });
    }

    pub(crate) fn handle_palette_key(&mut self, code: KeyCode) {
        match code {
            KeyCode::Esc => self.palette_open = false,
            KeyCode::Down | KeyCode::Tab => self.palette_state.select_next(),
            KeyCode::Up | KeyCode::BackTab => self.palette_state.select_previous(),
            KeyCode::Enter => {
                let picked = self
                    .palette_state
                    .selected()
                    .and_then(|i| self.palette_matches.get(i))
                    .map(|(_, c)| *c);
                self.palette_open = false;
                if let Some(code) = picked {
                    self.handle_key(code);
                }
            }
            KeyCode::Backspace => {
                self.palette_query.pop();
                self.update_palette();
            }
            KeyCode::Char(c) => {
                self.palette_query.push(c);
                self.update_palette();
            }
            _ => {}
        }
    }

    pub(crate) fn handle_key(&mut self, code: KeyCode) {
        if self.palette_open {
            self.handle_palette_key(code);
            return;
        }
        if self.find_open {
            self.handle_find_key(code);
            return;
        }
        if self.switcher_open {
            self.handle_switcher_key(code);
            return;
        }
        if self.prompt_open {
            self.handle_prompt_key(code);
            return;
        }
        if self.search_open {
            self.handle_search_key(code);
            return;
        }
        if self.tag_open {
            self.handle_tag_key(code);
            return;
        }
        if self.calendar_open {
            self.handle_calendar_key(code);
            return;
        }
        if self.graph_open {
            self.handle_graph_key(code);
            return;
        }
        if self.help_open {
            match code {
                KeyCode::Down | KeyCode::Char('j') => {
                    self.help_scroll = self.help_scroll.saturating_add(1)
                }
                KeyCode::Up | KeyCode::Char('k') => {
                    self.help_scroll = self.help_scroll.saturating_sub(1)
                }
                KeyCode::PageDown => self.help_scroll = self.help_scroll.saturating_add(1),
                KeyCode::PageUp => self.help_scroll = self.help_scroll.saturating_sub(1),
                _ => self.help_open = false,
            }
            return;
        }
        if self.confirm_delete {
            self.confirm_delete = false;
            if code == KeyCode::Char('y') {
                self.delete_selected();
            }
            return;
        }
        if self.health_open {
            self.handle_health_key(code);
            return;
        }
        if self.outline_open {
            self.handle_outline_key(code);
            return;
        }
        if self.vault_open {
            self.handle_vault_key(code);
            return;
        }
        if self.tasks_open {
            self.handle_tasks_key(code);
            return;
        }
        if self.recent_open {
            self.handle_recent_key(code);
            return;
        }
        if self.trash_open {
            self.handle_trash_key(code);
            return;
        }
        if self.props_open {
            self.handle_props_key(code);
            return;
        }
        if self.bookmarks_open {
            self.handle_bookmarks_key(code);
            return;
        }
        let code = match code {
            KeyCode::Char(c) => self
                .keymap
                .get(&c)
                .and_then(|a| action_to_code(a))
                .unwrap_or(KeyCode::Char(c)),
            other => other,
        };
        match code {
            KeyCode::Char('q') | KeyCode::Esc => self.should_quit = true,
            KeyCode::Tab | KeyCode::BackTab => {
                if self.split {
                    if self.pane_focus == 0 {
                        self.pane_focus = 1;
                        self.focus = Focus::Preview;
                        self.status = "Focus: split pane".to_string();
                    } else {
                        self.pane_focus = 0;
                        self.focus = Focus::Preview;
                        self.status = "Focus: main pane".to_string();
                    }
                } else {
                    self.focus = match self.focus {
                        Focus::Notes => Focus::Links,
                        Focus::Links => Focus::Backlinks,
                        Focus::Backlinks => Focus::Preview,
                        Focus::Preview => Focus::Notes,
                    };
                }
            }
            KeyCode::Down | KeyCode::Char('j') => match self.focus {
                Focus::Notes => self.move_note_selection(1),
                Focus::Links => self.link_state.select_next(),
                Focus::Backlinks => self.back_state.select_next(),
                Focus::Preview => {
                    if self.split && self.pane_focus == 1 { self.split_cursor = self.split_cursor.saturating_add(1); }
                    else { self.move_view_cursor(1); }
                }
            }, 
            KeyCode::Up | KeyCode::Char('k') => match self.focus {
                Focus::Notes => self.move_note_selection(-1),
                Focus::Links => self.link_state.select_previous(),
                Focus::Backlinks => self.back_state.select_previous(),
                Focus::Preview => {
                    if self.split && self.pane_focus == 1 { self.split_cursor = self.split_cursor.saturating_sub(1); }
                    else { self.move_view_cursor(-1); }
                }
            },
            KeyCode::Enter => {
                if self.focus == Focus::Links {
                    self.follow_link();
                } else if self.focus == Focus::Backlinks {
                    let target = self
                        .back_state
                        .selected()
                        .and_then(|i| self.backlinks().get(i).cloned());
                    if let Some((note_idx, ln, snippet)) = target {
                        let cur_name = self
                            .selected_note()
                            .map(|n| n.name.clone())
                            .unwrap_or_default();
                        let p = if self.split { self.pane_focus } else { 0 };
                        self.pane_jump_to(p, note_idx);
                        self.scroll_to_line(note_idx, ln);
                        if snippet.starts_with("≈ ") && !cur_name.is_empty() {
                            let mut lines: Vec<String> = self.notes[note_idx]
                                .content
                                .lines()
                                .map(|l| l.to_string())
                                .collect();
                            let re = 
                                Regex::new(&format!("(?i){}", regex::escape(&cur_name))).unwrap();
                            if let Some(line) = lines.get_mut(ln) {
                                if let Some(m) = re.find(line) {
                                    let (s, e) = (m.start(), m.end());
                                    let hit = line[s..e].to_string();
                                    line.replace_range(s..e, &format!("[[{}]]", hit));
                                }
                            }
                            let new = format!("{}\n", lines.join("\n"));
                            if fs::write(&self.notes[note_idx].path, &new).is_ok() {
                                self.notes[note_idx].content = new;
                                self.notes[note_idx].links = 
                                    parse_links(&self.notes[note_idx].content);
                                self.status =
                                    format!("Linked mention in {}", self.notes[note_idx].name);
                            }
                        }
                    }
                } else if self.focus == Focus::Notes {
                    self.toggle_folder();
                } else if self.focus == Focus::Preview {
                    let pane = if self.split && self.pane_focus == 1 { 1 } else { 0 };
                    let ln = if pane == 1 { self.split_cursor } else { self.cursor_row };
                    let content = self
                        .pane_note(pane)
                        .and_then(|i| self.notes.get(i))
                        .map(|n| n.content.clone())
                        .unwrap_or_default();
                    let target = content.lines().nth(ln).and_then(|l| {
                        let start = l.find("[[")? + 2;
                        let end = l[start..].find("]]")? + start;
                        Some(l[start..end].split('|').next().unwrap_or("").trim().to_string())
                    }).or_else(|| {
                        content.lines().nth(ln).and_then(|l| parse_links(l).into_iter().next())
                    });
                    if let Some(target) = target {
                        self.open_link_target(pane, &target);
                    } else {
                        self.status = "No wiki link on this line".to_string();
                    }
                }
            }
            KeyCode::PageDown => self.scroll_preview(10),
            KeyCode::PageUp => self.scroll_preview(-10),
            KeyCode::Home => self.preview_scroll = 0,
            KeyCode::End => self.preview_scroll = u16::MAX,
            KeyCode::Backspace | KeyCode::Char('h') => self.go_back(),
            KeyCode::Char('l') => self.go_forward(),
            KeyCode::Char('r') => self.reload(),
            KeyCode::Char('[') => self.prev_tab(),
            KeyCode::Char(']') => self.next_tab(),
            KeyCode::Char('x') if self.focus != Focus::Preview => self.close_active_tab(),
            KeyCode::Char('\\') => {
                self.split = !self.split;
                if self.split && self.split_idx.is_none() {
                    self.split_idx = self.selected_note_idx();
                }
                self.status = if self.split { "Split on".to_string() } else { "Split off".to_string() };
            }
            KeyCode::Char('|') => {
                self.split_idx = self.selected_note_idx();
                self.split = true;
                self.split_scroll = 0;
                self.status = "Pinned note to split pane".to_string();
            }
            KeyCode::Char('-') if self.split => {
                self.split_scroll = self.split_scroll.saturating_sub(3);
            }
            KeyCode::Char('=') if self.split => {
                self.split_scroll = self.split_scroll.saturating_add(3);
            }
            KeyCode::Char('c') if self.focus == Focus::Preview => {
                self.clickable_links.clear();
                self.clickable_tags.clear();
            },
            KeyCode::Char('e') => self.start_editing(),
            KeyCode::Char('E') => self.edit_requested = true,
            KeyCode::Char('n') => {
                self.prompt_text.clear();
                self.prompt_rename = false;
                self.prompt_move = false;
                self.prompt_open = true;
            }
            KeyCode::Char('d') => self.open_calendar(),
            KeyCode::Char('H') => self.hints_open = !self.hints_open,
            KeyCode::Char('/') => self.open_search(),
            KeyCode::Char('f') => self.open_find(),
            KeyCode::Char('t') => self.open_tags(),
            KeyCode::Char('g') => self.open_graph(),
            KeyCode::Char('?') => {
                self.help_scroll = 0;
                self.help_open = true;
            }
            KeyCode::Char('W') => self.show_in_explorer(),
            KeyCode::Char('v') => self.copy_wiki_link(),
            KeyCode::Char('D') => {
                if self.selected_note().is_some() {
                    self.confirm_delete = true;
                }
            }
            KeyCode::Char('R') => {
                if let Some(name) = self.selected_note().map(|n| n.name.clone()) {
                    self.prompt_text = name;
                    self.prompt_rename = true;
                    self.prompt_open = true;
                }
            }
            KeyCode::Char('Y') => self.duplicate_selected(),
            KeyCode::Char('C') => self.copy_note_path(),
            KeyCode::Char('m') => {
                if let Some(rel) = self.selected_note().map(|n| n.rel.clone()) {
                    let folder = rel.rsplit_once('/').map(|(p, _)| p.to_string()).unwrap_or_default();
                    self.prompt_text = folder;
                    self.prompt_move = true;
                    self.prompt_rename = false;
                    self.prompt_open = true;
                }
            }
            KeyCode::Char('T') => self.open_tasks(),
            KeyCode::Char('o') => self.open_recent(),
            KeyCode::Char('b') => self.toggle_bookmark(),
            KeyCode::Char('B') => self.open_bookmarks(),
            KeyCode::Char('z') => self.open_random_note(),
            KeyCode::Char('u') => self.open_health(),
            KeyCode::Char('p') => self.open_props(),
            KeyCode::Char('X') => self.open_trash(),
            KeyCode::Char('G') => self.open_vaults(),
            KeyCode::Char(':') => self.open_palette(),
            KeyCode::Char('s') => {
                self.sort_modified = !self.sort_modified;
                self.refresh_after_edit();
                self.status = if self.sort_modified {
                    "Sorted by last modified".to_string()
                } else {
                    "Sorted by name".to_string()
                };
            }
            KeyCode::Char('O') => self.open_outline(),
            _ => {}
        }
    }
}

