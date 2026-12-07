//! Folders screen: one account per root folder, and the roots each account
//! owns.
//!
//! Adding a root applies the git conditional include, creates the account's
//! `gh` configuration directory and writes the `.envrc` block. gitez never
//! runs `direnv allow`: the screen prints the command and leaves the
//! authorisation to the user.

use std::path::PathBuf;

use color_eyre::eyre::{eyre, Result};
use crossterm::event::{KeyCode, KeyEvent};
use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, ListState as RListState, Paragraph, Wrap},
    Frame,
};
use tui_textarea::TextArea;

use crate::git::config as gitcfg;
use crate::ssh::config as sshcfg;
use crate::ui;
use crate::{direnv, folders, gh};

pub struct RootView {
    pub path: PathBuf,
    pub exists: bool,
    pub managed: bool,
}

pub struct AccountView {
    pub alias: String,
    pub roots: Vec<RootView>,
}

#[derive(PartialEq, Eq, Clone, Copy)]
pub enum Mode {
    Browse,
    Adding,
    Confirming,
}

pub struct FoldersState {
    pub accounts: Vec<AccountView>,
    pub account_cursor: usize,
    pub root_cursor: usize,
    pub focus_roots: bool,
    pub mode: Mode,
    pub notice: Option<String>,
    pub error: Option<String>,
    input: TextArea<'static>,
    account_list: RListState,
    root_list: RListState,
}

fn path_input() -> TextArea<'static> {
    let mut ta = TextArea::default();
    ta.remove_line_number();
    ta.set_placeholder_text("e.g. /home/you/dev/project-root");
    ta.set_placeholder_style(ui::dim());
    ta.set_style(ui::accent());
    ta
}

impl FoldersState {
    pub fn new() -> Self {
        let mut state = Self {
            accounts: Vec::new(),
            account_cursor: 0,
            root_cursor: 0,
            focus_roots: false,
            mode: Mode::Browse,
            notice: None,
            error: None,
            input: path_input(),
            account_list: RListState::default(),
            root_list: RListState::default(),
        };
        state.reload();
        state
    }

    fn reload(&mut self) {
        let managed = gitcfg::list_managed_folders().unwrap_or_default();
        let aliases = sshcfg::list_managed_aliases().unwrap_or_default();

        let mut accounts: Vec<AccountView> = managed
            .iter()
            .map(|(alias, roots)| AccountView {
                alias: alias.clone(),
                roots: roots
                    .iter()
                    .map(|path| RootView {
                        path: path.clone(),
                        exists: path.exists(),
                        managed: direnv::has_block(path, alias),
                    })
                    .collect(),
            })
            .collect();

        for alias in aliases {
            if !accounts.iter().any(|account| account.alias == alias) {
                accounts.push(AccountView {
                    alias,
                    roots: Vec::new(),
                });
            }
        }

        self.accounts = accounts;
        if self.account_cursor + 1 > self.accounts.len() {
            self.account_cursor = self.accounts.len().saturating_sub(1);
        }
        self.clamp_root();
    }

    fn clamp_root(&mut self) {
        let len = self
            .accounts
            .get(self.account_cursor)
            .map(|account| account.roots.len())
            .unwrap_or(0);
        if self.root_cursor + 1 > len {
            self.root_cursor = len.saturating_sub(1);
        }
    }

    fn current(&self) -> Option<&AccountView> {
        self.accounts.get(self.account_cursor)
    }

    fn current_root(&self) -> Option<&RootView> {
        self.current().and_then(|a| a.roots.get(self.root_cursor))
    }

    fn selected_alias(&self) -> Result<String> {
        self.current()
            .map(|account| account.alias.clone())
            .ok_or_else(|| eyre!("No account selected"))
    }
}

/// Add a root to the selected account. Writes git, `gh` and `.envrc` state.
pub fn add_root(state: &mut FoldersState, text: &str) -> Result<String> {
    let alias = state.selected_alias()?;
    let raw = text.trim();
    if raw.is_empty() {
        return Err(eyre!("Folder path cannot be empty"));
    }
    let path = PathBuf::from(raw);

    let registered = gitcfg::registered_folders()?;
    if let Some((owner, other)) = folders::conflict_for(&path, &alias, &registered) {
        let reason = if owner == alias {
            format!(
                "'{}' nests inside the root '{}': roots never nest",
                path.display(),
                other.display()
            )
        } else {
            format!(
                "'{}' overlaps '{}', which belongs to account '{}': a root folder belongs to one account",
                path.display(),
                other.display(),
                owner
            )
        };
        return Err(eyre!("{reason}"));
    }

    gitcfg::add_folder(&alias, &path)?;
    gh::ensure_config_dir(&alias)?;
    direnv::upsert(&path, &alias)?;

    Ok(format!(
        "Added {}. Activate it with: direnv allow {}",
        path.display(),
        path.display()
    ))
}

/// Remove a root from the selected account, cleaning its `.envrc` block.
pub fn remove_root(state: &mut FoldersState) -> Result<String> {
    let alias = state.selected_alias()?;
    let path = state
        .current_root()
        .map(|root| root.path.clone())
        .ok_or_else(|| eyre!("No folder selected"))?;

    gitcfg::remove_folder(&alias, &path)?;
    direnv::remove(&path, &alias)?;
    Ok(format!("Removed {}", path.display()))
}

pub fn draw(f: &mut Frame, state: &mut FoldersState) {
    let area = f.area();
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(6),
            Constraint::Length(5),
        ])
        .split(area);

    let header = Paragraph::new(Line::from(Span::styled(
        " One account per root folder. Roots never nest.",
        Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD),
    )))
    .block(Block::default().borders(Borders::ALL).title(" folders "));
    f.render_widget(header, chunks[0]);

    draw_body(f, chunks[1], state);
    draw_footer(f, chunks[2], state);
}

fn draw_body(f: &mut Frame, area: Rect, state: &mut FoldersState) {
    let panes = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Length(28), Constraint::Min(20)])
        .split(area);

    draw_accounts(f, panes[0], state);
    draw_roots(f, panes[1], state);
}

fn draw_accounts(f: &mut Frame, area: Rect, state: &mut FoldersState) {
    let items: Vec<ListItem> = state
        .accounts
        .iter()
        .map(|account| {
            ListItem::new(Line::from(vec![
                Span::styled(
                    format!(" {} ", account.alias),
                    Style::default().add_modifier(Modifier::BOLD),
                ),
                Span::styled(format!("({})", account.roots.len()), ui::dim()),
            ]))
        })
        .collect();

    if state.accounts.is_empty() {
        f.render_widget(
            Paragraph::new(Line::from(Span::styled(" No accounts yet.", ui::dim())))
                .block(Block::default().borders(Borders::ALL).title(" accounts ")),
            area,
        );
        return;
    }

    state.account_list.select(Some(state.account_cursor));
    let list = List::new(items)
        .block(Block::default().borders(Borders::ALL).title(" accounts "))
        .highlight_style(if state.focus_roots {
            Style::default().fg(Color::Cyan)
        } else {
            Style::default().add_modifier(Modifier::REVERSED)
        })
        .highlight_symbol("> ");
    f.render_stateful_widget(list, area, &mut state.account_list);
}

fn draw_roots(f: &mut Frame, area: Rect, state: &mut FoldersState) {
    let Some(account) = state.accounts.get(state.account_cursor) else {
        f.render_widget(Block::default().borders(Borders::ALL).title(" folders "), area);
        return;
    };

    let items: Vec<ListItem> = account
        .roots
        .iter()
        .map(|root| {
            let state_text = match (root.exists, root.managed) {
                (true, true) => Span::styled(" .envrc managed", ui::ok()),
                (true, false) => Span::styled(" no .envrc block", ui::dim()),
                (false, _) => Span::styled(" folder missing", ui::err()),
            };
            ListItem::new(vec![
                Line::from(vec![
                    Span::styled(
                        format!(" {} ", root.path.display()),
                        Style::default().add_modifier(Modifier::BOLD),
                    ),
                    state_text,
                ]),
                Line::from(Span::styled(
                    format!("   direnv allow {}", root.path.display()),
                    ui::dim(),
                )),
            ])
        })
        .collect();

    let title = format!(" folders of {} ", account.alias);
    if account.roots.is_empty() {
        f.render_widget(
            Paragraph::new(Line::from(Span::styled(
                " No roots yet. Press 'a' to add one.",
                ui::dim(),
            )))
            .block(Block::default().borders(Borders::ALL).title(title)),
            area,
        );
        return;
    }

    state.root_list.select(Some(state.root_cursor));
    let list = List::new(items)
        .block(Block::default().borders(Borders::ALL).title(title))
        .highlight_style(if state.focus_roots {
            Style::default().add_modifier(Modifier::REVERSED)
        } else {
            Style::default().fg(Color::Cyan)
        })
        .highlight_symbol("> ");
    f.render_stateful_widget(list, area, &mut state.root_list);
}

fn draw_footer(f: &mut Frame, area: Rect, state: &mut FoldersState) {
    let block = Block::default().borders(Borders::ALL);
    let inner = block.inner(area);
    f.render_widget(block, area);

    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(1), Constraint::Min(1)])
        .split(inner);

    let status = if let Some(error) = &state.error {
        Line::from(Span::styled(format!(" {error}"), ui::err()))
    } else if let Some(notice) = &state.notice {
        Line::from(Span::styled(format!(" {notice}"), ui::ok()))
    } else {
        Line::from(Span::styled(
            " gitez writes the files; authorising a directory with 'direnv allow' is yours.",
            ui::dim(),
        ))
    };
    f.render_widget(Paragraph::new(status), rows[0]);

    match state.mode {
        Mode::Adding => {
            f.render_widget(Paragraph::new(" New root folder:"), rows[1]);
            let input_area = Rect {
                y: rows[1].y + 1,
                height: 1,
                ..rows[1]
            };
            f.render_widget(&state.input, input_area);
        }
        Mode::Confirming => {
            f.render_widget(
                Paragraph::new(Line::from(Span::styled(
                    " Press Enter again to remove this folder, Esc to cancel",
                    ui::err().add_modifier(Modifier::BOLD),
                ))),
                rows[1],
            );
        }
        Mode::Browse => {
            f.render_widget(
                Paragraph::new(Line::from(Span::styled(
                    " Tab/←/→ switch pane   ↑/↓ move   a: add folder   d: remove folder   Esc: back",
                    ui::dim(),
                )))
                .wrap(Wrap { trim: true }),
                rows[1],
            );
        }
    }
}

/// Handle a key. Returns true when the screen should close.
pub fn handle_key(state: &mut FoldersState, key: KeyEvent) -> Result<bool> {
    match state.mode {
        Mode::Adding => {
            match key.code {
                KeyCode::Enter => {
                    let value = state.input.lines().join("");
                    match add_root(state, &value) {
                        Ok(notice) => {
                            state.notice = Some(notice);
                            state.error = None;
                            state.mode = Mode::Browse;
                            state.input = path_input();
                            state.reload();
                        }
                        Err(error) => state.error = Some(error.to_string()),
                    }
                }
                KeyCode::Esc => {
                    state.mode = Mode::Browse;
                    state.error = None;
                    state.input = path_input();
                }
                KeyCode::Tab => {}
                _ => {
                    state.input.input(key);
                }
            }
            return Ok(false);
        }
        Mode::Confirming => {
            match key.code {
                KeyCode::Enter => {
                    match remove_root(state) {
                        Ok(notice) => {
                            state.notice = Some(notice);
                            state.error = None;
                            state.mode = Mode::Browse;
                            state.reload();
                        }
                        Err(error) => {
                            state.error = Some(error.to_string());
                            state.mode = Mode::Browse;
                        }
                    }
                }
                KeyCode::Esc => state.mode = Mode::Browse,
                _ => {}
            }
            return Ok(false);
        }
        Mode::Browse => {}
    }

    match key.code {
        KeyCode::Esc => {
            if state.focus_roots {
                state.focus_roots = false;
            } else {
                return Ok(true);
            }
        }
        KeyCode::Char('q') => return Ok(true),
        KeyCode::Tab => state.focus_roots = !state.focus_roots,
        KeyCode::Left => state.focus_roots = false,
        KeyCode::Right => state.focus_roots = true,
        KeyCode::Down | KeyCode::Char('j') => {
            if state.focus_roots {
                let len = state
                    .current()
                    .map(|account| account.roots.len())
                    .unwrap_or(0);
                if state.root_cursor + 1 < len {
                    state.root_cursor += 1;
                }
            } else if state.account_cursor + 1 < state.accounts.len() {
                state.account_cursor += 1;
                state.root_cursor = 0;
            }
        }
        KeyCode::Up | KeyCode::Char('k') => {
            if state.focus_roots {
                if state.root_cursor > 0 {
                    state.root_cursor -= 1;
                }
            } else if state.account_cursor > 0 {
                state.account_cursor -= 1;
                state.root_cursor = 0;
            }
        }
        KeyCode::Char('a') => {
            if state.current().is_some() {
                state.mode = Mode::Adding;
                state.error = None;
                state.notice = None;
            }
        }
        KeyCode::Char('d') | KeyCode::Delete => {
            if state.current_root().is_some() {
                state.mode = Mode::Confirming;
                state.error = None;
            }
        }
        KeyCode::Enter => {
            if !state.focus_roots
                && state
                    .current()
                    .map(|account| !account.roots.is_empty())
                    .unwrap_or(false)
            {
                state.focus_roots = true;
            }
        }
        _ => {}
    }
    Ok(false)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::{backend::TestBackend, Terminal};

    fn populated() -> FoldersState {
        FoldersState {
            accounts: vec![AccountView {
                alias: "personal".to_string(),
                roots: vec![RootView {
                    path: PathBuf::from("/srv/work"),
                    exists: true,
                    managed: true,
                }],
            }],
            account_cursor: 0,
            root_cursor: 0,
            focus_roots: false,
            mode: Mode::Browse,
            notice: None,
            error: None,
            input: path_input(),
            account_list: RListState::default(),
            root_list: RListState::default(),
        }
    }

    fn screen_text(state: &mut FoldersState) -> String {
        let backend = TestBackend::new(100, 30);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal.draw(|f| draw(f, state)).unwrap();
        terminal
            .backend()
            .buffer()
            .content()
            .iter()
            .map(|cell| cell.symbol())
            .collect()
    }

    #[test]
    fn renders_each_root_with_its_allow_command() {
        let mut state = populated();
        let text = screen_text(&mut state);
        assert!(text.contains("personal"));
        assert!(text.contains("/srv/work"));
        assert!(text.contains("direnv allow /srv/work"));
    }

    #[test]
    fn never_claims_the_environment_is_active() {
        let mut state = populated();
        let text = screen_text(&mut state).to_lowercase();
        assert!(text.contains("gitez writes the files"));
        assert!(!text.contains("active"));
    }
}
