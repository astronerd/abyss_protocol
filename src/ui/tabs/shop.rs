use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
};

use crate::app::App;
use crate::game::shop::{ShopPath, ShopUpgradeId};
use crate::ui::theme::Theme;

/// 五条路径的顺序
const PATHS: [ShopPath; 5] = [
    ShopPath::Power,
    ShopPath::Knowledge,
    ShopPath::Madness,
    ShopPath::Transcendence,
    ShopPath::Cult,
];

/// 渲染真理商店页面
///
/// 布局：5 列等宽分栏，每列对应一条路径
/// 选中路径的列边框高亮，选中升级行反色
pub fn render_shop(f: &mut Frame, area: Rect, app: &App) {
    let theme = Theme::default();

    // 5 列等宽布局
    let columns = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(20),
            Constraint::Percentage(20),
            Constraint::Percentage(20),
            Constraint::Percentage(20),
            Constraint::Percentage(20),
        ])
        .split(area);

    for (col_idx, &path) in PATHS.iter().enumerate() {
        let is_selected_path = col_idx == app.shop_selected_path;
        render_path_column(f, columns[col_idx], app, &theme, path, col_idx, is_selected_path);
    }
}

/// 获取路径对应的 i18n key
fn path_title_key(path: ShopPath) -> &'static str {
    match path {
        ShopPath::Power => "tab_labels.shop_path_power",
        ShopPath::Knowledge => "tab_labels.shop_path_knowledge",
        ShopPath::Madness => "tab_labels.shop_path_madness",
        ShopPath::Transcendence => "tab_labels.shop_path_transcendence",
        ShopPath::Cult => "tab_labels.shop_path_cult",
    }
}

/// 获取路径对应的主题色
fn path_color(path: ShopPath, theme: &Theme) -> ratatui::style::Color {
    match path {
        ShopPath::Power => theme.blood_red,
        ShopPath::Knowledge => theme.ghost_blue,
        ShopPath::Madness => theme.toxic_purple,
        ShopPath::Transcendence => theme.deep_gold,
        ShopPath::Cult => theme.amber,
    }
}

/// 获取某路径下的所有升级 ID（按 ALL 中的顺序）
fn upgrades_for_path(path: ShopPath) -> Vec<ShopUpgradeId> {
    ShopUpgradeId::ALL
        .iter()
        .filter(|id| id.data().path == path)
        .copied()
        .collect()
}

/// 渲染单个路径列
fn render_path_column(
    f: &mut Frame,
    area: Rect,
    app: &App,
    theme: &Theme,
    path: ShopPath,
    _col_idx: usize,
    is_selected_path: bool,
) {
    let title = app.locale.t(path_title_key(path));
    let color = path_color(path, theme);

    let border_color = if is_selected_path { color } else { theme.border };
    let title_style = if is_selected_path {
        Style::default().fg(color).add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(color)
    };

    let block = Block::default()
        .title(Span::styled(title.to_string(), title_style))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(border_color))
        .style(Style::default().bg(theme.bg));
    let inner = block.inner(area);
    f.render_widget(block, area);

    if inner.width < 4 || inner.height < 1 {
        return;
    }

    let upgrades = upgrades_for_path(path);
    let truths = app.game_state.currency.forbidden_truths;
    let mut lines: Vec<Line> = Vec::new();

    for (i, &upgrade_id) in upgrades.iter().enumerate() {
        let data = upgrade_id.data();
        let current_level = app.game_state.shop.level(upgrade_id);
        let is_maxed = current_level >= data.max_level;
        let is_selected_row = is_selected_path && i == app.shop_selected_index;

        // 升级名称
        let name = app.locale.t(data.name_key);

        // 等级显示
        let level_str = app.locale.tf(
            "tab_labels.shop_level",
            &[&current_level.to_string(), &data.max_level.to_string()],
        );

        // 费用 / 状态显示
        let (cost_line, cost_color) = if is_maxed {
            if data.is_one_time {
                // 一次性购买已购买
                (
                    app.locale.t("tab_labels.shop_purchased").to_string(),
                    theme.neon_green,
                )
            } else {
                // 多级升级已满级
                (
                    app.locale.t("tab_labels.shop_max_level").to_string(),
                    theme.neon_green,
                )
            }
        } else {
            let next_cost = data.costs[current_level as usize];
            let can_afford = truths >= next_cost;
            let cost_text = app.locale.tf("tab_labels.shop_cost", &[&next_cost.to_string()]);
            let c = if can_afford { theme.deep_gold } else { theme.locked };
            (cost_text, c)
        };

        // 效果描述
        let desc = app.locale.t(data.desc_key);

        // 行样式
        let row_style = if is_selected_row {
            Style::default().add_modifier(Modifier::REVERSED)
        } else {
            Style::default()
        };

        // 名称颜色：已满级用 neon_green，否则用路径色
        let name_color = if is_maxed { theme.neon_green } else { color };

        // 第一行：名称 + 等级
        lines.push(
            Line::from(vec![
                Span::styled(
                    format!(" {}", name),
                    Style::default().fg(name_color).add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    format!(" {}", level_str),
                    Style::default().fg(theme.text),
                ),
            ])
            .style(row_style),
        );

        // 第二行：效果描述（截断以适应列宽）
        let max_desc_width = inner.width.saturating_sub(3) as usize;
        let truncated_desc: String = if desc.chars().count() > max_desc_width {
            desc.chars().take(max_desc_width.saturating_sub(1)).collect::<String>() + "…"
        } else {
            desc.to_string()
        };
        lines.push(
            Line::from(Span::styled(
                format!("  {}", truncated_desc),
                Style::default().fg(theme.locked),
            ))
            .style(row_style),
        );

        // 第三行：费用/状态
        lines.push(
            Line::from(Span::styled(
                format!("  {}", cost_line),
                Style::default().fg(cost_color),
            ))
            .style(row_style),
        );

        // 升级之间空一行（最后一个不加）
        if i + 1 < upgrades.len() {
            lines.push(Line::from(""));
        }
    }

    let widget = Paragraph::new(lines);
    f.render_widget(widget, inner);
}
