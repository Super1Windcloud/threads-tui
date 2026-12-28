use crate::api::{client::ThreadsClient, types::Post};
use crate::{commands, config::Config, display, error::AppError};
use ratatui::{
    DefaultTerminal, Frame,
    crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers},
    layout::{Constraint::*, Layout, Rect},
    style::{Color, Stylize},
    text::Line,
    widgets::{Block, List, ListState, Paragraph, Wrap},
};
use std::{
    io::{self, IsTerminal},
    time::Duration,
};

const LIMIT: u32 = 20;
const ACCENT: Color = Color::Cyan;

pub async fn run(mut config: Config) -> anyhow::Result<()> {
    if !io::stdout().is_terminal() || !io::stdin().is_terminal() {
        let posts = fetch(&config).await?;
        display::print_posts_table(&posts);
        return Ok(());
    }

    let mut login = needs_login(&config);
    loop {
        if login {
            commands::auth::login(&mut config).await?;
            anyhow::ensure!(
                !needs_login(&config),
                "Login did not return a valid session"
            );
        }

        let mut terminal = ratatui::try_init()?;
        let result = browse(&mut terminal, &mut config, login).await;
        ratatui::try_restore()?;
        match result? {
            Exit::Quit => return Ok(()),
            Exit::Login => login = true,
        }
    }
}

fn needs_login(config: &Config) -> bool {
    let Ok((user, token)) = config.require_auth() else {
        return true;
    };
    user.trim().is_empty()
        || token.trim().is_empty()
        || config
            .expires_at
            .as_deref()
            .and_then(|value| chrono::DateTime::parse_from_rfc3339(value).ok())
            .is_some_and(|expiry| expiry <= chrono::Utc::now())
}

#[derive(Debug, thiserror::Error)]
enum FetchError {
    #[error("Session unavailable. Run threads auth login.")]
    Login,
    #[error("{0}")]
    Message(&'static str),
}

async fn fetch(config: &Config) -> Result<Vec<Post>, FetchError> {
    let (user, token) = config.require_auth().map_err(|_| FetchError::Login)?;
    let client = ThreadsClient::new(token);
    match tokio::time::timeout(Duration::from_secs(20), client.get_posts(user, LIMIT)).await {
        Ok(Ok(response)) => Ok(response.data),
        Ok(Err(AppError::MetaApi { code: 190, .. })) => Err(FetchError::Login),
        Ok(Err(AppError::MetaApi { code: 4, .. })) => {
            Err(FetchError::Message("Rate limit reached. Try again later."))
        }
        Ok(Err(_)) => Err(FetchError::Message(
            "Could not load posts. Check your connection or account permissions.",
        )),
        Err(_) => Err(FetchError::Message("Request timed out. Press r to retry.")),
    }
}

enum Exit {
    Quit,
    Login,
}

async fn browse(
    terminal: &mut DefaultTerminal,
    config: &mut Config,
    mut just_logged_in: bool,
) -> anyhow::Result<Exit> {
    let mut page = Page::default();
    loop {
        page.status = "Loading posts…";
        terminal.draw(|f| page.draw(f))?;
        {
            let request = fetch(config);
            tokio::pin!(request);
            loop {
                tokio::select! {
                    result = &mut request => {
                        match result {
                            Ok(posts) => page.replace(posts),
                            Err(FetchError::Login) if !just_logged_in => return Ok(Exit::Login),
                            Err(FetchError::Login) => return Err(FetchError::Login.into()),
                            Err(FetchError::Message(message)) => page.status = message,
                        }
                        break;
                    }
                    _ = tokio::time::sleep(Duration::from_millis(60)) => {
                        if event::poll(Duration::ZERO)? {
                            if page.input()? == Action::Quit {
                                return Ok(Exit::Quit);
                            }
                            terminal.draw(|f| page.draw(f))?;
                        }
                    }
                }
            }
        }
        loop {
            terminal.draw(|f| page.draw(f))?;
            match page.input()? {
                Action::Quit => return Ok(Exit::Quit),
                Action::Refresh => {
                    let next = Config::load()?;
                    just_logged_in = false;
                    if next.user_id != config.user_id {
                        page = Page::default();
                    }
                    *config = next;
                    if needs_login(config) {
                        return Ok(Exit::Login);
                    }
                    break;
                }
                Action::Draw => {}
            }
        }
    }
}

#[derive(PartialEq)]
enum Action {
    Draw,
    Refresh,
    Quit,
}

#[derive(Default)]
struct Page {
    posts: Vec<Post>,
    selected: usize,
    expanded: bool,
    scroll: u16,
    step: u16,
    status: &'static str,
}

impl Page {
    fn replace(&mut self, posts: Vec<Post>) {
        let current = self.posts.get(self.selected);
        self.selected = posts
            .iter()
            .position(|p| current.is_some_and(|c| c.id == p.id))
            .unwrap_or(0);
        self.posts = posts;
        self.status = if self.posts.is_empty() {
            "No posts yet"
        } else {
            ""
        };
        self.scroll = 0;
        self.expanded &= !self.posts.is_empty();
    }

    fn input(&mut self) -> io::Result<Action> {
        let Event::Key(key) = event::read()? else {
            return Ok(Action::Draw);
        };
        if key.kind == KeyEventKind::Release {
            return Ok(Action::Draw);
        }
        if key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL) {
            return Ok(Action::Quit);
        }
        Ok(self.key(key.code))
    }

    fn key(&mut self, key: KeyCode) -> Action {
        let last = self.posts.len().saturating_sub(1);
        match key {
            KeyCode::Esc if self.expanded => self.expanded = false,
            KeyCode::Char('q') | KeyCode::Esc => return Action::Quit,
            KeyCode::Char('r') => return Action::Refresh,
            KeyCode::Enter if !self.posts.is_empty() => self.expanded = !self.expanded,
            KeyCode::Down | KeyCode::Char('j') => self.selected = (self.selected + 1).min(last),
            KeyCode::Up | KeyCode::Char('k') => self.selected = self.selected.saturating_sub(1),
            KeyCode::Home => self.selected = 0,
            KeyCode::End => self.selected = last,
            KeyCode::PageDown => {
                self.scroll = self.scroll.saturating_add(self.step);
                return Action::Draw;
            }
            KeyCode::PageUp => {
                self.scroll = self.scroll.saturating_sub(self.step);
                return Action::Draw;
            }
            _ => return Action::Draw,
        }
        self.scroll = 0;
        Action::Draw
    }

    fn draw(&mut self, frame: &mut Frame) {
        let [header, body, footer] =
            Layout::vertical([Length(1), Min(0), Length(1)]).areas(frame.area());
        let count = self.posts.len();
        let position = if count == 0 {
            String::new()
        } else {
            format!("  {}/{}  ", self.selected + 1, count)
        };
        frame.render_widget(
            Line::from(vec![
                " Threads ".black().on_cyan().bold(),
                "  My posts".bold(),
                position.fg(ACCENT),
                if count == 0 { "" } else { self.status }.yellow(),
            ]),
            header,
        );
        let help = if count == 0 {
            " r Refresh   q Quit"
        } else if self.expanded {
            " Esc Back   PgUp/PgDn Scroll   q Quit"
        } else {
            " ↑↓ Select   Enter Read   r Refresh   q Quit"
        };
        frame.render_widget(Line::from(help).fg(ACCENT), footer);

        if count == 0 {
            let center = Layout::vertical([Fill(1), Length(4), Fill(1)]).split(body)[1];
            frame.render_widget(
                Paragraph::new(self.status)
                    .centered()
                    .wrap(Wrap { trim: false }),
                center,
            );
            return;
        }

        if self.expanded {
            self.detail(frame, body);
        } else if body.width >= 82 {
            let [list, detail] = Layout::horizontal([Percentage(38), Fill(1)]).areas(body);
            self.list(frame, list);
            self.detail(frame, detail);
        } else {
            self.list(frame, body);
        }
    }

    fn list(&self, frame: &mut Frame, area: Rect) {
        let rows = self.posts.iter().map(|post| {
            let date = post
                .timestamp
                .as_deref()
                .unwrap_or("")
                .split('T')
                .next()
                .unwrap_or_default();
            let text = content(post)
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ");
            Line::from(vec![format!("{date}  ").dim(), text.into()])
        });
        let list = List::new(rows)
            .block(Block::bordered().title(" Recent "))
            .highlight_symbol("› ")
            .highlight_style(ratatui::style::Style::new().black().on_cyan().bold());
        frame.render_stateful_widget(
            list,
            area,
            &mut ListState::default().with_selected(Some(self.selected)),
        );
    }

    fn detail(&mut self, frame: &mut Frame, area: Rect) {
        let post = &self.posts[self.selected];
        let block = Block::bordered().title(" Post ").border_style(ACCENT);
        let inner = block.inner(area);
        frame.render_widget(block, area);
        if inner.is_empty() {
            return;
        }
        let mut lines = vec![
            Line::from(post.timestamp.as_deref().unwrap_or_default()).fg(ACCENT),
            Line::default(),
        ];
        lines.extend(content(post).lines().map(Line::from));
        lines.push(Line::default());
        lines.push(Line::from(format!("ID  {}", post.id)).dim());
        if let Some(url) = &post.permalink {
            lines.push(Line::from(url.as_str()).fg(ACCENT));
        }
        let text = Paragraph::new(lines).wrap(Wrap { trim: false });
        self.step = inner.height.saturating_sub(1).max(1);
        let max = text
            .line_count(inner.width)
            .saturating_sub(inner.height.into());
        self.scroll = self.scroll.min(max.try_into().unwrap_or(u16::MAX));
        frame.render_widget(text.scroll((self.scroll, 0)), inner);
    }
}

fn content(post: &Post) -> &str {
    post.text
        .as_deref()
        .filter(|s| !s.trim().is_empty())
        .or(post.media_type.as_deref())
        .unwrap_or("(no text)")
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::{Terminal, backend::TestBackend};

    #[test]
    fn login_required_for_missing_blank_or_expired_credentials() {
        let mut config = Config::default();
        assert!(needs_login(&config));
        config.user_id = Some("123".into());
        assert!(needs_login(&config));
        config.access_token = Some(" ".into());
        assert!(needs_login(&config));
        config.access_token = Some("test".into());
        assert!(!needs_login(&config));
        config.expires_at = Some("2000-01-01T00:00:00Z".into());
        assert!(needs_login(&config));
        config.expires_at = Some("2100-01-01T00:00:00Z".into());
        assert!(!needs_login(&config));
        config.user_id = None;
        assert!(needs_login(&config));
    }

    fn sample() -> Vec<Post> {
        serde_json::from_str(
            r#"[
            {"id":"1","text":"First post","timestamp":"2026-12-27T12:00:00Z"},
            {"id":"2","media_type":"IMAGE","permalink":"https://example.org/2"}
        ]"#,
        )
        .unwrap()
    }

    fn screen(page: &mut Page, width: u16) -> String {
        let mut terminal = Terminal::new(TestBackend::new(width, 12)).unwrap();
        terminal.draw(|f| page.draw(f)).unwrap();
        terminal
            .backend()
            .buffer()
            .content()
            .iter()
            .map(|cell| cell.symbol())
            .collect()
    }

    #[test]
    fn wide_preview_and_narrow_detail() {
        let mut page = Page::default();
        page.replace(sample());
        page.key(KeyCode::Down);
        let wide = screen(&mut page, 100);
        assert!(wide.contains("First post") && wide.contains("https://example.org/2"));
        let narrow = screen(&mut page, 40);
        assert!(narrow.contains("IMAGE") && !narrow.contains("https://example.org/2"));
        page.key(KeyCode::Enter);
        assert!(screen(&mut page, 40).contains("https://example.org/2"));
        page.key(KeyCode::Esc);
        assert!(!page.expanded);
    }

    #[test]
    fn refresh_tracks_post_and_handles_empty_results() {
        let mut page = Page::default();
        page.replace(sample());
        page.key(KeyCode::End);
        let mut posts = sample();
        posts.reverse();
        page.replace(posts);
        assert_eq!(page.selected, 0);
        page.replace(vec![]);
        page.key(KeyCode::Down);
        assert!(screen(&mut page, 48).contains("No posts yet"));
        screen(&mut page, 1);
    }

    #[test]
    fn scroll_long_text_and_reset_on_selection() {
        let mut posts = sample();
        posts[0].text = Some("測試文字📝\n".repeat(40) + "Last line");
        let mut page = Page::default();
        page.replace(posts);
        page.key(KeyCode::Enter);
        assert!(!screen(&mut page, 40).contains("Last line"));
        for _ in 0..10 {
            page.key(KeyCode::PageDown);
        }
        assert!(screen(&mut page, 40).contains("Last line"));
        page.key(KeyCode::Down);
        assert_eq!(page.scroll, 0);
    }
}
