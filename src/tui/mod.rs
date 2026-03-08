mod ui;

use crossterm::{
    event::{self, Event, KeyCode, KeyModifiers},
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::prelude::*;
use std::time::Duration;

use crate::api::types::{Link, PaginatedLinks, WebhookEndpoint};
use crate::api::ApiClient;
use crate::error::CliError;

#[derive(Clone, Copy, PartialEq)]
pub enum Tab {
    Dashboard,
    Links,
    Analytics,
    Webhooks,
}

impl Tab {
    const ALL: [Tab; 4] = [Tab::Dashboard, Tab::Links, Tab::Analytics, Tab::Webhooks];

    fn index(self) -> usize {
        match self {
            Tab::Dashboard => 0,
            Tab::Links => 1,
            Tab::Analytics => 2,
            Tab::Webhooks => 3,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Tab::Dashboard => "Dashboard",
            Tab::Links => "Links",
            Tab::Analytics => "Analytics",
            Tab::Webhooks => "Webhooks",
        }
    }

    fn next(self) -> Tab {
        Tab::ALL[(self.index() + 1) % Tab::ALL.len()]
    }

    fn prev(self) -> Tab {
        Tab::ALL[(self.index() + Tab::ALL.len() - 1) % Tab::ALL.len()]
    }
}

pub struct App {
    tab: Tab,
    running: bool,
    status_msg: String,

    // Dashboard
    summary: Option<serde_json::Value>,
    summary_loaded: bool,

    // Links
    links: Vec<Link>,
    links_total: u64,
    links_page: u32,
    links_total_pages: u32,
    links_selected: usize,
    links_loaded: bool,

    // Analytics
    timeseries: Option<serde_json::Value>,
    analytics_loaded: bool,

    // Webhooks
    webhooks: Vec<WebhookEndpoint>,
    webhooks_selected: usize,
    webhooks_loaded: bool,
}

impl App {
    fn new() -> Self {
        Self {
            tab: Tab::Dashboard,
            running: true,
            status_msg: "Loading...".to_string(),
            summary: None,
            summary_loaded: false,
            links: Vec::new(),
            links_total: 0,
            links_page: 1,
            links_total_pages: 1,
            links_selected: 0,
            links_loaded: false,
            timeseries: None,
            analytics_loaded: false,
            webhooks: Vec::new(),
            webhooks_selected: 0,
            webhooks_loaded: false,
        }
    }

    fn list_len(&self) -> usize {
        match self.tab {
            Tab::Links => self.links.len(),
            Tab::Webhooks => self.webhooks.len(),
            _ => 0,
        }
    }

    fn select_up(&mut self) {
        match self.tab {
            Tab::Links if self.links_selected > 0 => self.links_selected -= 1,
            Tab::Webhooks if self.webhooks_selected > 0 => self.webhooks_selected -= 1,
            _ => {}
        }
    }

    fn select_down(&mut self) {
        let max = self.list_len().saturating_sub(1);
        match self.tab {
            Tab::Links if self.links_selected < max => self.links_selected += 1,
            Tab::Webhooks if self.webhooks_selected < max => self.webhooks_selected += 1,
            _ => {}
        }
    }

    fn tab_loaded(&self) -> bool {
        match self.tab {
            Tab::Dashboard => self.summary_loaded,
            Tab::Links => self.links_loaded,
            Tab::Analytics => self.analytics_loaded,
            Tab::Webhooks => self.webhooks_loaded,
        }
    }
}

async fn load_tab_data(app: &mut App, client: &ApiClient) {
    if app.tab_loaded() {
        return;
    }

    app.status_msg = format!("Loading {}...", app.tab.label().to_lowercase());

    match app.tab {
        Tab::Dashboard => {
            match client.analytics_summary(None).await {
                Ok(data) => {
                    app.summary = Some(data);
                    app.status_msg = "Dashboard loaded".to_string();
                }
                Err(e) => app.status_msg = format!("Error: {}", e),
            }
            app.summary_loaded = true;
        }
        Tab::Links => {
            match client.list_links(app.links_page, 50, None).await {
                Ok(PaginatedLinks { links, total, page, per_page: _, total_pages }) => {
                    app.links = links;
                    app.links_total = total;
                    app.links_page = page;
                    app.links_total_pages = total_pages;
                    app.links_selected = 0;
                    app.status_msg = format!("{} links loaded", total);
                }
                Err(e) => app.status_msg = format!("Error: {}", e),
            }
            app.links_loaded = true;
        }
        Tab::Analytics => {
            match client.analytics_timeseries(7, None, None, None, None).await {
                Ok(data) => {
                    app.timeseries = Some(data);
                    app.status_msg = "Analytics loaded".to_string();
                }
                Err(e) => app.status_msg = format!("Error: {}", e),
            }
            app.analytics_loaded = true;
        }
        Tab::Webhooks => {
            match client.list_webhooks().await {
                Ok(hooks) => {
                    app.status_msg = format!("{} webhooks loaded", hooks.len());
                    app.webhooks = hooks;
                    app.webhooks_selected = 0;
                }
                Err(e) => app.status_msg = format!("Error: {}", e),
            }
            app.webhooks_loaded = true;
        }
    }
}

pub async fn run(client: &ApiClient) -> Result<(), CliError> {
    enable_raw_mode()?;
    crossterm::execute!(std::io::stdout(), EnterAlternateScreen)?;

    let backend = CrosstermBackend::new(std::io::stdout());
    let mut terminal = Terminal::new(backend)?;

    let mut app = App::new();

    // Load initial tab
    load_tab_data(&mut app, client).await;

    while app.running {
        terminal.draw(|f| ui::render(f, &app))?;

        if event::poll(Duration::from_millis(100))? {
            if let Event::Key(key) = event::read()? {
                match (key.code, key.modifiers) {
                    (KeyCode::Char('q'), _) | (KeyCode::Char('c'), KeyModifiers::CONTROL) => {
                        app.running = false;
                    }
                    (KeyCode::Tab, _) | (KeyCode::Right, _) | (KeyCode::Char('l'), _) => {
                        app.tab = app.tab.next();
                        load_tab_data(&mut app, client).await;
                    }
                    (KeyCode::BackTab, _) | (KeyCode::Left, _) | (KeyCode::Char('h'), _) => {
                        app.tab = app.tab.prev();
                        load_tab_data(&mut app, client).await;
                    }
                    (KeyCode::Up, _) | (KeyCode::Char('k'), _) => {
                        app.select_up();
                    }
                    (KeyCode::Down, _) | (KeyCode::Char('j'), _) => {
                        app.select_down();
                    }
                    (KeyCode::Char('r'), _) => {
                        // Force reload current tab
                        match app.tab {
                            Tab::Dashboard => app.summary_loaded = false,
                            Tab::Links => app.links_loaded = false,
                            Tab::Analytics => app.analytics_loaded = false,
                            Tab::Webhooks => app.webhooks_loaded = false,
                        }
                        load_tab_data(&mut app, client).await;
                    }
                    (KeyCode::Char('n'), _) if app.tab == Tab::Links && app.links_page < app.links_total_pages => {
                        app.links_page += 1;
                        app.links_loaded = false;
                        load_tab_data(&mut app, client).await;
                    }
                    (KeyCode::Char('p'), _) if app.tab == Tab::Links && app.links_page > 1 => {
                        app.links_page -= 1;
                        app.links_loaded = false;
                        load_tab_data(&mut app, client).await;
                    }
                    (KeyCode::Char('1'), _) => { app.tab = Tab::Dashboard; load_tab_data(&mut app, client).await; }
                    (KeyCode::Char('2'), _) => { app.tab = Tab::Links; load_tab_data(&mut app, client).await; }
                    (KeyCode::Char('3'), _) => { app.tab = Tab::Analytics; load_tab_data(&mut app, client).await; }
                    (KeyCode::Char('4'), _) => { app.tab = Tab::Webhooks; load_tab_data(&mut app, client).await; }
                    _ => {}
                }
            }
        }
    }

    disable_raw_mode()?;
    crossterm::execute!(std::io::stdout(), LeaveAlternateScreen)?;
    Ok(())
}
