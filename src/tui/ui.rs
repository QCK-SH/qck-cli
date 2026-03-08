use ratatui::{
    prelude::*,
    widgets::{Block, Borders, Cell, Paragraph, Row, Table, Tabs},
};

use super::{App, Tab};

pub fn render(f: &mut Frame, app: &App) {
    let chunks = Layout::vertical([
        Constraint::Length(3), // tabs
        Constraint::Min(0),   // content
        Constraint::Length(1), // status bar
    ])
    .split(f.area());

    render_tabs(f, app, chunks[0]);
    render_content(f, app, chunks[1]);
    render_status(f, app, chunks[2]);
}

fn render_tabs(f: &mut Frame, app: &App, area: Rect) {
    let titles: Vec<Line> = Tab::ALL
        .iter()
        .enumerate()
        .map(|(i, tab)| {
            Line::from(format!(" {} {} ", i + 1, tab.label()))
        })
        .collect();

    let tabs = Tabs::new(titles)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(" QCK Cloud ")
                .title_style(Style::default().fg(Color::Cyan).bold()),
        )
        .select(app.tab.index())
        .highlight_style(Style::default().fg(Color::Black).bg(Color::Cyan).bold())
        .style(Style::default().fg(Color::DarkGray));

    f.render_widget(tabs, area);
}

fn render_content(f: &mut Frame, app: &App, area: Rect) {
    match app.tab {
        Tab::Dashboard => render_dashboard(f, app, area),
        Tab::Links => render_links(f, app, area),
        Tab::Analytics => render_analytics(f, app, area),
        Tab::Webhooks => render_webhooks(f, app, area),
    }
}

fn render_dashboard(f: &mut Frame, app: &App, area: Rect) {
    let block = Block::default()
        .borders(Borders::ALL)
        .title(" Dashboard ")
        .title_style(Style::default().fg(Color::Yellow).bold());

    if let Some(ref data) = app.summary {
        let summary_data = data.get("data").unwrap_or(data);

        let total_clicks = summary_data
            .get("total_clicks")
            .and_then(|v| v.as_u64())
            .unwrap_or(0);
        let unique_visitors = summary_data
            .get("unique_visitors")
            .and_then(|v| v.as_u64())
            .unwrap_or(0);
        let total_links = summary_data
            .get("total_links")
            .and_then(|v| v.as_u64())
            .unwrap_or(0);
        let active_links = summary_data
            .get("active_links")
            .and_then(|v| v.as_u64())
            .unwrap_or(0);
        let bot_clicks = summary_data
            .get("bot_clicks")
            .and_then(|v| v.as_u64())
            .unwrap_or(0);
        let human_clicks = summary_data
            .get("human_clicks")
            .and_then(|v| v.as_u64())
            .unwrap_or(0);

        let inner = Layout::vertical([
            Constraint::Length(3), // stats row 1
            Constraint::Length(3), // stats row 2
            Constraint::Min(0),   // top links
        ])
        .margin(1)
        .split(block.inner(area));

        f.render_widget(block, area);

        // Row 1: Total Clicks | Unique Visitors | Total Links
        let row1 = Layout::horizontal([
            Constraint::Ratio(1, 3),
            Constraint::Ratio(1, 3),
            Constraint::Ratio(1, 3),
        ])
        .split(inner[0]);

        render_stat(f, "Total Clicks", total_clicks, Color::Cyan, row1[0]);
        render_stat(f, "Unique Visitors", unique_visitors, Color::Green, row1[1]);
        render_stat(f, "Total Links", total_links, Color::Yellow, row1[2]);

        // Row 2: Active Links | Human Clicks | Bot Clicks
        let row2 = Layout::horizontal([
            Constraint::Ratio(1, 3),
            Constraint::Ratio(1, 3),
            Constraint::Ratio(1, 3),
        ])
        .split(inner[1]);

        render_stat(f, "Active Links", active_links, Color::Magenta, row2[0]);
        render_stat(f, "Human Clicks", human_clicks, Color::Blue, row2[1]);
        render_stat(f, "Bot Clicks", bot_clicks, Color::Red, row2[2]);

        // Top links
        if let Some(top_links) = summary_data.get("top_links").and_then(|v| v.as_array()) {
            let header = Row::new(vec![
                Cell::from("Short Code").style(Style::default().fg(Color::Cyan).bold()),
                Cell::from("URL").style(Style::default().fg(Color::Cyan).bold()),
                Cell::from("Clicks").style(Style::default().fg(Color::Cyan).bold()),
            ]);

            let rows: Vec<Row> = top_links
                .iter()
                .map(|link| {
                    let code = link
                        .get("short_code")
                        .and_then(|v| v.as_str())
                        .unwrap_or("-");
                    let url = link
                        .get("original_url")
                        .and_then(|v| v.as_str())
                        .unwrap_or("-");
                    let clicks = link
                        .get("total_clicks")
                        .and_then(|v| v.as_u64())
                        .unwrap_or(0);

                    let max_url = inner[2].width.saturating_sub(30) as usize;
                    let url_display = if url.len() > max_url {
                        format!("{}...", &url[..max_url.saturating_sub(3)])
                    } else {
                        url.to_string()
                    };

                    Row::new(vec![
                        Cell::from(code.to_string()),
                        Cell::from(url_display),
                        Cell::from(format_num(clicks)).style(Style::default().fg(Color::Yellow)),
                    ])
                })
                .collect();

            let table = Table::new(
                rows,
                [
                    Constraint::Length(14),
                    Constraint::Min(20),
                    Constraint::Length(10),
                ],
            )
            .header(header)
            .block(
                Block::default()
                    .borders(Borders::TOP)
                    .title(" Top Links ")
                    .title_style(Style::default().fg(Color::Yellow)),
            );

            f.render_widget(table, inner[2]);
        }
    } else {
        let msg = Paragraph::new("Loading dashboard data...")
            .block(block)
            .alignment(Alignment::Center);
        f.render_widget(msg, area);
    }
}

fn render_stat(f: &mut Frame, label: &str, value: u64, color: Color, area: Rect) {
    let text = vec![
        Line::from(format_num(value))
            .style(Style::default().fg(color).bold()),
        Line::from(label).style(Style::default().fg(Color::DarkGray)),
    ];
    let widget = Paragraph::new(text).alignment(Alignment::Center);
    f.render_widget(widget, area);
}

fn render_links(f: &mut Frame, app: &App, area: Rect) {
    let block = Block::default()
        .borders(Borders::ALL)
        .title(format!(
            " Links — Page {}/{} ({} total) ",
            app.links_page, app.links_total_pages, app.links_total
        ))
        .title_style(Style::default().fg(Color::Yellow).bold());

    if app.links.is_empty() && app.links_loaded {
        let msg = Paragraph::new("No links found.")
            .block(block)
            .alignment(Alignment::Center);
        f.render_widget(msg, area);
        return;
    }

    let header = Row::new(vec![
        Cell::from("ID").style(Style::default().fg(Color::Cyan).bold()),
        Cell::from("Short Code").style(Style::default().fg(Color::Cyan).bold()),
        Cell::from("URL").style(Style::default().fg(Color::Cyan).bold()),
        Cell::from("Clicks").style(Style::default().fg(Color::Cyan).bold()),
        Cell::from("Status").style(Style::default().fg(Color::Cyan).bold()),
        Cell::from("Created").style(Style::default().fg(Color::Cyan).bold()),
    ])
    .height(1);

    let max_url = area.width.saturating_sub(55) as usize;

    let rows: Vec<Row> = app
        .links
        .iter()
        .enumerate()
        .map(|(i, link)| {
            let id = &link.id.to_string()[..8];
            let url = &link.original_url;
            let url_display = if url.len() > max_url {
                format!("{}...", &url[..max_url.saturating_sub(3).max(1)])
            } else {
                url.to_string()
            };
            let active = link.is_active.unwrap_or(true);
            let status_style = if active {
                Style::default().fg(Color::Green)
            } else {
                Style::default().fg(Color::Red)
            };

            let style = if i == app.links_selected {
                Style::default().bg(Color::DarkGray)
            } else {
                Style::default()
            };

            Row::new(vec![
                Cell::from(id.to_string()),
                Cell::from(link.short_code.clone())
                    .style(Style::default().fg(Color::Yellow)),
                Cell::from(url_display),
                Cell::from(
                    link.total_clicks.unwrap_or(0).to_string(),
                ),
                Cell::from(if active { "active" } else { "inactive" })
                    .style(status_style),
                Cell::from(
                    link.created_at
                        .as_deref()
                        .unwrap_or("-")
                        .chars()
                        .take(10)
                        .collect::<String>(),
                ),
            ])
            .style(style)
        })
        .collect();

    let table = Table::new(
        rows,
        [
            Constraint::Length(10),
            Constraint::Length(14),
            Constraint::Min(20),
            Constraint::Length(8),
            Constraint::Length(10),
            Constraint::Length(12),
        ],
    )
    .header(header)
    .block(block)
    .row_highlight_style(Style::default().bg(Color::DarkGray));

    f.render_widget(table, area);
}

fn render_analytics(f: &mut Frame, app: &App, area: Rect) {
    let block = Block::default()
        .borders(Borders::ALL)
        .title(" Analytics — Last 7 Days ")
        .title_style(Style::default().fg(Color::Yellow).bold());

    if let Some(ref data) = app.timeseries {
        let ts_data = data
            .get("data")
            .and_then(|d| d.get("timeseries"))
            .or_else(|| data.get("timeseries"))
            .and_then(|v| v.as_array());

        if let Some(points) = ts_data {
            let inner = block.inner(area);
            f.render_widget(block, area);

            if points.is_empty() {
                let msg = Paragraph::new("No analytics data for this period.")
                    .alignment(Alignment::Center);
                f.render_widget(msg, inner);
                return;
            }

            // Find max for scaling the bar chart
            let max_clicks = points
                .iter()
                .filter_map(|p| p.get("clicks").and_then(|v| v.as_u64()))
                .max()
                .unwrap_or(1)
                .max(1);

            let chart_height = inner.height.saturating_sub(2) as usize;
            let bar_width = (inner.width as usize).saturating_sub(14) / points.len().max(1);
            let bar_width = bar_width.max(1).min(8);

            let mut lines: Vec<Line> = Vec::new();

            // Build text-based bar chart
            for row in (0..chart_height).rev() {
                let threshold = (row as f64 / chart_height as f64 * max_clicks as f64) as u64;
                let mut spans = vec![Span::styled(
                    format!("{:>8} ", if row == chart_height - 1 {
                        format_num(max_clicks)
                    } else if row == 0 {
                        "0".to_string()
                    } else {
                        String::new()
                    }),
                    Style::default().fg(Color::DarkGray),
                )];

                for point in points {
                    let clicks = point.get("clicks").and_then(|v| v.as_u64()).unwrap_or(0);
                    let bar_char = if clicks > threshold { "█" } else { " " };
                    let color = if clicks > threshold {
                        Color::Cyan
                    } else {
                        Color::Reset
                    };
                    spans.push(Span::styled(
                        bar_char.repeat(bar_width),
                        Style::default().fg(color),
                    ));
                }
                lines.push(Line::from(spans));
            }

            // X-axis labels (dates)
            let mut date_spans = vec![Span::raw("         ")];
            for point in points {
                let date = point
                    .get("date")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .chars()
                    .skip(5) // skip year prefix "2026-"
                    .take(5) // "MM-DD"
                    .collect::<String>();
                let padded = format!("{:^width$}", date, width = bar_width);
                date_spans.push(Span::styled(padded, Style::default().fg(Color::DarkGray)));
            }
            lines.push(Line::from(date_spans));

            let chart = Paragraph::new(lines);
            f.render_widget(chart, inner);
        } else {
            let msg = Paragraph::new("No timeseries data available.")
                .block(block)
                .alignment(Alignment::Center);
            f.render_widget(msg, area);
        }
    } else {
        let msg = Paragraph::new("Loading analytics...")
            .block(block)
            .alignment(Alignment::Center);
        f.render_widget(msg, area);
    }
}

fn render_webhooks(f: &mut Frame, app: &App, area: Rect) {
    let block = Block::default()
        .borders(Borders::ALL)
        .title(format!(" Webhooks ({}) ", app.webhooks.len()))
        .title_style(Style::default().fg(Color::Yellow).bold());

    if app.webhooks.is_empty() && app.webhooks_loaded {
        let msg = Paragraph::new("No webhook endpoints configured.")
            .block(block)
            .alignment(Alignment::Center);
        f.render_widget(msg, area);
        return;
    }

    let header = Row::new(vec![
        Cell::from("ID").style(Style::default().fg(Color::Cyan).bold()),
        Cell::from("URL").style(Style::default().fg(Color::Cyan).bold()),
        Cell::from("Events").style(Style::default().fg(Color::Cyan).bold()),
        Cell::from("Status").style(Style::default().fg(Color::Cyan).bold()),
        Cell::from("Created").style(Style::default().fg(Color::Cyan).bold()),
    ])
    .height(1);

    let rows: Vec<Row> = app
        .webhooks
        .iter()
        .enumerate()
        .map(|(i, wh)| {
            let id = &wh.id.to_string()[..8];
            let events = wh
                .events
                .as_ref()
                .map(|e| e.join(", "))
                .unwrap_or_else(|| "-".to_string());
            let active = wh.is_active.unwrap_or(true);
            let status_style = if active {
                Style::default().fg(Color::Green)
            } else {
                Style::default().fg(Color::Red)
            };

            let style = if i == app.webhooks_selected {
                Style::default().bg(Color::DarkGray)
            } else {
                Style::default()
            };

            Row::new(vec![
                Cell::from(id.to_string()),
                Cell::from(wh.url.clone()).style(Style::default().fg(Color::Yellow)),
                Cell::from(events),
                Cell::from(if active { "active" } else { "inactive" }).style(status_style),
                Cell::from(
                    wh.created_at
                        .as_deref()
                        .unwrap_or("-")
                        .chars()
                        .take(10)
                        .collect::<String>(),
                ),
            ])
            .style(style)
        })
        .collect();

    let table = Table::new(
        rows,
        [
            Constraint::Length(10),
            Constraint::Min(30),
            Constraint::Length(20),
            Constraint::Length(10),
            Constraint::Length(12),
        ],
    )
    .header(header)
    .block(block);

    f.render_widget(table, area);
}

fn render_status(f: &mut Frame, app: &App, area: Rect) {
    let keys = match app.tab {
        Tab::Links => "q:quit  Tab/←→:tabs  ↑↓/jk:select  n:next page  p:prev page  r:reload  1-4:jump",
        _ => "q:quit  Tab/←→:tabs  ↑↓/jk:select  r:reload  1-4:jump",
    };

    let status = Line::from(vec![
        Span::styled(
            format!(" {} ", app.status_msg),
            Style::default().fg(Color::DarkGray),
        ),
        Span::raw(" │ "),
        Span::styled(keys, Style::default().fg(Color::DarkGray)),
    ]);

    let bar = Paragraph::new(status).style(Style::default().bg(Color::Black));
    f.render_widget(bar, area);
}

fn format_num(n: u64) -> String {
    if n >= 1_000_000 {
        format!("{:.1}M", n as f64 / 1_000_000.0)
    } else if n >= 1_000 {
        format!("{:.1}K", n as f64 / 1_000.0)
    } else {
        n.to_string()
    }
}
