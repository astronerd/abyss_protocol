use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
};

use crate::app::App;
use crate::game::cultist::CultistTier;
use crate::ui::format::format_number;
use crate::ui::theme::Theme;

/// 渲染祭坛页面
///
/// 布局：
/// - 左侧 60%：信徒 ASCII 可视化（上）+ 统计摘要（下）
/// - 右侧 40%：Oracle Log 区域
pub fn render_altar(f: &mut Frame, area: Rect, app: &App) {
    let theme = Theme::default();

    // 左右分割：60% / 40%
    let h_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(60), Constraint::Percentage(40)])
        .split(area);

    render_left_panel(f, h_chunks[0], app, &theme);
    render_oracle_log(f, h_chunks[1], app, &theme);
}

/// 左侧面板：信徒可视化 + 统计
fn render_left_panel(f: &mut Frame, area: Rect, app: &App, theme: &Theme) {
    // 上下分割：可视化区域占 70%，统计区域占 30%
    let v_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Percentage(70), Constraint::Percentage(30)])
        .split(area);

    render_cultist_visualization(f, v_chunks[0], app, theme);
    render_cultist_stats(f, v_chunks[1], app, theme);
}

/// 信徒 ASCII 可视化区域
fn render_cultist_visualization(f: &mut Frame, area: Rect, app: &App, theme: &Theme) {
    let san = app.game_state.san.current;

    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(if san < 20.0 {
            theme.blood_red
        } else {
            theme.border
        }))
        .style(Style::default().bg(theme.bg));
    let inner = block.inner(area);
    f.render_widget(block, area);

    if inner.width < 2 || inner.height < 1 {
        return;
    }

    let width = inner.width as usize;
    let height = inner.height as usize;

    // 收集所有信徒符号及其颜色
    let mut symbols: Vec<(String, Style)> = Vec::new();
    for tier in CultistTier::ALL.iter() {
        let data = tier.data();
        let count = app.game_state.cultists.counts[tier.index()];
        let color = tier_color(tier, theme);
        let symbol = data.symbol;
        for _ in 0..count {
            symbols.push((symbol.to_string(), Style::default().fg(color)));
        }
    }

    // 如果没有信徒，显示空提示
    if symbols.is_empty() {
        let empty_msg = Paragraph::new("...")
            .style(Style::default().fg(theme.locked))
            .alignment(Alignment::Center);
        f.render_widget(empty_msg, inner);
        return;
    }

    // SAN 腐蚀效果：低 SAN 时随机替换部分符号
    let corruption_chars = ['▓', '░', '█', '▒', '╳', '?', '!', '~'];
    if san < 40.0 {
        let corruption_rate = ((40.0 - san) / 40.0).clamp(0.0, 0.8);
        let corrupt_count =
            (symbols.len() as f64 * corruption_rate) as usize;
        // 使用确定性模式（基于索引）避免每帧闪烁
        for i in 0..corrupt_count.min(symbols.len()) {
            let idx = (i * 7 + 3) % symbols.len();
            let char_idx = (idx * 13) % corruption_chars.len();
            symbols[idx] = (
                corruption_chars[char_idx].to_string(),
                Style::default().fg(theme.blood_red),
            );
        }
    }

    // 将符号填充到网格中（每个符号占 2 字符宽度以保持间距）
    let cols = width / 2;
    if cols == 0 {
        return;
    }

    let mut lines: Vec<Line> = Vec::new();
    for row in 0..height {
        let start = row * cols;
        if start >= symbols.len() {
            break;
        }
        let end = (start + cols).min(symbols.len());
        let spans: Vec<Span> = symbols[start..end]
            .iter()
            .map(|(sym, style)| Span::styled(format!("{} ", sym), *style))
            .collect();
        lines.push(Line::from(spans));
    }

    let widget = Paragraph::new(lines);
    f.render_widget(widget, inner);
}

/// 信徒统计摘要区域
fn render_cultist_stats(f: &mut Frame, area: Rect, app: &App, theme: &Theme) {
    let stats_title = app.locale.t("tab_labels.altar_cultist_stats");
    let block = Block::default()
        .title(stats_title)
        .borders(Borders::ALL)
        .border_style(Style::default().fg(theme.border))
        .style(Style::default().bg(theme.bg));
    let inner = block.inner(area);
    f.render_widget(block, area);

    let mut lines: Vec<Line> = Vec::new();

    // 各等级信徒数量统计（一行显示）
    let mut tier_spans: Vec<Span> = Vec::new();
    for tier in CultistTier::ALL.iter() {
        let data = tier.data();
        let count = app.game_state.cultists.counts[tier.index()];
        let color = tier_color(tier, theme);
        let name = app.locale.t(data.name_key);

        if !tier_spans.is_empty() {
            tier_spans.push(Span::styled(" │ ", Style::default().fg(theme.border)));
        }
        tier_spans.push(Span::styled(
            data.symbol.to_string(),
            Style::default().fg(color),
        ));
        tier_spans.push(Span::styled(
            format!("{}: ", name),
            Style::default().fg(theme.text),
        ));
        tier_spans.push(Span::styled(
            format!("{}", count),
            Style::default().fg(color).add_modifier(Modifier::BOLD),
        ));
    }

    // 分成两行显示（T1-T5 / T6-T10）以避免过长
    let mut row1_spans: Vec<Span> = Vec::new();
    let mut row2_spans: Vec<Span> = Vec::new();
    for (i, tier) in CultistTier::ALL.iter().enumerate() {
        let data = tier.data();
        let count = app.game_state.cultists.counts[tier.index()];
        let color = tier_color(tier, theme);
        let name = app.locale.t(data.name_key);

        let target = if i < 5 { &mut row1_spans } else { &mut row2_spans };
        if !target.is_empty() {
            target.push(Span::styled(" │ ", Style::default().fg(theme.border)));
        }
        target.push(Span::styled(
            format!("{}", data.symbol),
            Style::default().fg(color),
        ));
        target.push(Span::styled(
            format!("{}:", name),
            Style::default().fg(theme.text),
        ));
        target.push(Span::styled(
            format!("{}", count),
            Style::default().fg(color).add_modifier(Modifier::BOLD),
        ));
    }
    lines.push(Line::from(row1_spans));
    lines.push(Line::from(row2_spans));

    // 总数 + 总产出速率
    let total_count = app.game_state.cultists.total_count();
    let production_per_sec = app
        .last_tick_result
        .as_ref()
        .map(|r| r.production.total_production_per_sec)
        .unwrap_or(0.0);

    let total_label = app.locale.t("tab_labels.altar_total_production");
    lines.push(Line::from(vec![
        Span::styled(
            format!("Σ: {} ", total_count),
            Style::default()
                .fg(theme.text)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled("│ ", Style::default().fg(theme.border)),
        Span::styled(
            format!("{}: ", total_label),
            Style::default().fg(theme.text),
        ),
        Span::styled(
            format!("+{}/s", format_number(production_per_sec)),
            Style::default()
                .fg(theme.neon_green)
                .add_modifier(Modifier::BOLD),
        ),
    ]));

    let widget = Paragraph::new(lines);
    f.render_widget(widget, inner);
}

/// Oracle Log 区域（token 流入事件列表）
fn render_oracle_log(f: &mut Frame, area: Rect, app: &App, theme: &Theme) {
    let title = app.locale.t("tab_labels.altar_oracle_log");
    let san = app.game_state.san.current;

    let border_color = if san < 20.0 {
        theme.toxic_purple
    } else {
        theme.border
    };

    let block = Block::default()
        .title(title)
        .borders(Borders::ALL)
        .border_style(Style::default().fg(border_color))
        .style(Style::default().bg(theme.bg));
    let inner = block.inner(area);
    f.render_widget(block, area);

    // Oracle Log 是占位内容（当前没有存储 token 事件历史）
    // 显示最近的产出信息作为替代
    let mut lines: Vec<Line> = Vec::new();

    if let Some(ref tick) = app.last_tick_result {
        let prod = &tick.production;

        // 显示产出分解
        lines.push(Line::from(Span::styled(
            format!("▸ {}/s", format_number(prod.total_production_per_sec)),
            Style::default()
                .fg(theme.neon_green)
                .add_modifier(Modifier::BOLD),
        )));
        lines.push(Line::from(""));

        // 信徒产出
        lines.push(Line::from(Span::styled(
            format!(
                "  ◈ {}: {}/s",
                app.locale.t("tabs.cultists"),
                format_number(prod.total_cultist_production)
            ),
            Style::default().fg(theme.ghost_blue),
        )));

        // 节点独立产出
        if prod.node_independent_production > 0.0 {
            lines.push(Line::from(Span::styled(
                format!(
                    "  ◈ {}: {}/s",
                    app.locale.t("tabs.nodes"),
                    format_number(prod.node_independent_production)
                ),
                Style::default().fg(theme.cyan),
            )));
        }

        lines.push(Line::from(""));

        // 加成信息
        if prod.global_bonus_pct > 0.0 {
            lines.push(Line::from(Span::styled(
                format!("  ↑ Global: +{:.0}%", prod.global_bonus_pct * 100.0),
                Style::default().fg(theme.deep_gold),
            )));
        }
        if prod.dimension_bonus_pct > 0.0 {
            lines.push(Line::from(Span::styled(
                format!("  ↑ Dimension: +{:.0}%", prod.dimension_bonus_pct * 100.0),
                Style::default().fg(theme.amber),
            )));
        }
        if prod.synergy_bonus_pct > 0.0 {
            lines.push(Line::from(Span::styled(
                format!("  ↑ Synergy: +{:.0}%", prod.synergy_bonus_pct * 100.0),
                Style::default().fg(theme.cyan),
            )));
        }
        lines.push(Line::from(Span::styled(
            format!("  ⚡ SAN eff: {:.0}%", prod.san_efficiency * 100.0),
            Style::default().fg(theme.san_color(san)),
        )));

        // 变异事件
        if let Some(ref mutation) = tick.mutation {
            lines.push(Line::from(""));
            lines.push(Line::from(Span::styled(
                format!(
                    "  ⚠ MUTATION +{} / -{:.1} SAN",
                    format_number(mutation.whispers_gained),
                    mutation.san_cost
                ),
                Style::default()
                    .fg(theme.toxic_purple)
                    .add_modifier(Modifier::BOLD),
            )));
        }
    } else {
        // 无 tick 数据时的占位
        lines.push(Line::from(Span::styled(
            "  ...",
            Style::default().fg(theme.locked),
        )));
    }

    // SAN 低时添加腐蚀装饰线
    if san < 30.0 {
        lines.push(Line::from(""));
        let glitch = if san < 10.0 {
            "▓▓▓ C̷̛O̶R̸R̵U̶P̷T̸E̵D̷ ▓▓▓"
        } else {
            "░░░ signal degraded ░░░"
        };
        lines.push(Line::from(Span::styled(
            glitch,
            Style::default()
                .fg(theme.blood_red)
                .add_modifier(Modifier::SLOW_BLINK),
        )));
    }

    let widget = Paragraph::new(lines);
    f.render_widget(widget, inner);
}

/// 根据信徒等级返回对应颜色
/// T1: 暗灰 (locked), T2: 绿 (neon_green), T3: 蓝 (ghost_blue),
/// T4: 紫 (toxic_purple), T5+: 红/金交替
fn tier_color(tier: &CultistTier, theme: &Theme) -> ratatui::style::Color {
    match tier {
        CultistTier::T1 => theme.locked,
        CultistTier::T2 => theme.neon_green,
        CultistTier::T3 => theme.ghost_blue,
        CultistTier::T4 => theme.toxic_purple,
        CultistTier::T5 | CultistTier::T7 | CultistTier::T9 => theme.blood_red,
        CultistTier::T6 | CultistTier::T8 | CultistTier::T10 => theme.deep_gold,
    }
}
