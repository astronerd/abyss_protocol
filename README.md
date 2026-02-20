# Abyss Protocol

> 深渊协议 — 一个克苏鲁赛博朋克风格的 CLI 放置游戏

Abyss Protocol 是一个运行在终端里的放置类游戏（idle game），以克苏鲁神话和赛博朋克为世界观背景。游戏通过监控 Claude Code 的 token 消耗来驱动资源产出，也可以使用 mock 模式独立运行。

## 安装

```bash
cargo install abyss-protocol
```

## 运行

```bash
# Mock 模式（模拟 token 事件，无需 Claude Code）
abyss-protocol --mock

# 中文界面
abyss-protocol --mock --lang zh

# 真实模式（监控 Claude Code token 消耗）
abyss-protocol
```

## 游戏玩法

- **信徒系统**: 招募 10 个等级的信徒，每个等级有不同的产出速率。5 个同级信徒可以合成 1 个高级信徒
- **节点系统**: 购买 30 种功能节点，分布在 3 个维度，提供产出加成、SAN 防护、自动化等效果
- **商店系统**: 使用禁忌真理购买 33 种永久升级，分为力量、知识、疯狂、超越、教团五条路径
- **SAN 系统**: 理智值会随产出增长而衰减，降至 0 触发崩溃转生。按空格键消耗碎语修复 SAN
- **转生系统**: 崩溃或主动转生后获得禁忌真理，用于购买跨轮次永久升级
- **成就系统**: 53 个成就追踪你的深渊探索进度

## 快捷键

| 按键 | 功能 |
|------|------|
| `Tab` / `1-5` | 切换面板 |
| `↑↓` | 列表导航 |
| `Enter` | 招募/购买 |
| `F` | 合成信徒 |
| `B` | 切换批量模式 |
| `Space` | 修复 SAN |
| `R` | 主动转生 |
| `S` | 手动存档 |
| `L` | 切换语言 |
| `?` | 帮助 |
| `Q` / `Esc` | 退出 |

## 技术栈

- [ratatui](https://github.com/ratatui/ratatui) — TUI 框架
- [crossterm](https://github.com/crossterm-rs/crossterm) — 终端后端
- [tachyonfx](https://github.com/junkdog/tachyonfx) — 终端特效引擎
- [tokio](https://tokio.rs) — 异步运行时

## License

MIT
