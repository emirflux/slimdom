<div align="center">

<p><a href="README.md">English</a> · <strong>简体中文</strong> · <a href="https://ornitorank.me?utm_source=github&utm_medium=slimdom_zh">OrnitoRank</a></p>

# slimdom

**专为 Claude Code、Cursor 与 Computer-Use / Browser-Use 智能体打造的 3.20 MB Rust 网页读取器 & MCP 服务 — 零无头浏览器，~1 ms 内砍掉 89.5%–97.2% 网页 Token。**

[![CI](https://github.com/emirflux/slimdom/actions/workflows/ci.yml/badge.svg)](https://github.com/emirflux/slimdom/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-6d38f5.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/Rust-3.20%20MB%20binary-orange?logo=rust&logoColor=white)](Cargo.toml)
[![MCP Server](https://img.shields.io/badge/MCP-2%20Tools%20(stdio)-10B981.svg)](server.json)

<img src="assets/slimdom-demo-animated.svg" width="880" alt="slimdom terminal demo: 92.0% HTML token reduction in ~1 ms with zero headless browser">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/slimdom-benchmark-dark.svg">
  <img src="assets/slimdom-benchmark-light.svg" width="880" alt="slimdom HTML Token Reduction Benchmarks">
</picture>

</div>

---

## 为什么选择 `slimdom`？

- **正文提取器**（`Readability`、`webxtract`）会丢弃按钮、表单、价格和商品列表。
- **无头浏览器**（`Playwright`、`Chromium`）消耗数百 MB 内存且耗时数秒。
- **`slimdom`** 在 **~1 ms** 内完成解析并直接输出 AI Agent 最需要的两部分：
  1. **商品/列表数据（`[PRODUCT]` / `[CATALOG]`）**：名称、品牌、SKU、现价/原价、货币、标准化库存状态、评分、变体与去重商品卡片。
  2. **可点击动作索引（`[ACTIONS]`）**：自动跳过隐藏元素和导航噪音，保留 `[b1..]` / `[i1..]` / `[a1..]` 并自动补全绝对 URL。

## 本机实测对比（`slimdom` vs. Python HTML 提取器）

在同一批 HTML 样本上通过 `python bench/compare_extractors.py` 复现（`tokens = ceil(chars / 4)`）：

**电商详情页（`fixtures/sample_ecommerce.html` — 原始 `47,023 B`，`~11,694 tok`）：**

| 工具 | 输出大小 | 估算 Token | 压缩率 | 中位耗时 | 商品结构化字段 | 可点击动作索引 |
| :--- | ---: | ---: | ---: | ---: | :---: | :---: |
| **`slimdom v0.3.2`**（进程内解析） | **`1,429 B`** | **`~342`** | **97.1%** | **`1.31 ms`** *(`25.93 ms` CLI)* | **有** | **有** |
| `BeautifulSoup4 (lxml)` `.get_text()` | `4,390 B` | `~1,040` | 91.1% | `6.99 ms` | 无 | 无 |
| `lxml.html` `.text_content()` | `39,960 B` | `~9,932` | 15.1% | `1.91 ms` | 无 | 无 |
| `markdownify` | `5,827 B` | `~1,398` | 88.0% | `11.87 ms` | 无 | 无 |

*(对于需要执行 JS 的 SPA、反爬代理池场景，推荐配合 `Playwright`、`Crawl4AI` 或 `Firecrawl` 使用；`slimdom` 专注于零无头浏览器、极低内存的 SSR/静态页面压缩与本地 MCP。)*

## 快速开始

```bash
git clone https://github.com/emirflux/slimdom.git
cd slimdom
cargo test
cargo build --release

# 压缩在线列表页
slimdom parse https://books.toscrape.com/ --stats

# 仅输出商品数据（最省 Token）
slimdom parse https://books.toscrape.com/ --only commerce
```

## MCP 配置（Claude Code / Cursor / Codex）

```json
{
  "mcpServers": {
    "slimdom": {
      "command": "slimdom",
      "args": ["mcp"]
    }
  }
}
```

提供两个工具：`diet_html` 与 `diet_url`（完全兼容旧版 `dom-diet`）。

## 关联开源项目

- **[`emirflux/coding-agent-sdk-bench`](https://github.com/emirflux/coding-agent-sdk-bench)**：50 个热门 API/SDK 文档在 Claude Code / Cursor 下的可读性实测
- **[`emirflux/open-geo-benchmarks`](https://github.com/emirflux/open-geo-benchmarks)**：可复现 GEO 工具基准 + 10,344 全球域名数据
- **[`emirflux/ornitorank`](https://github.com/emirflux/ornitorank)**：MIT 开源 GEO 修复编译器与 Citation Hijack 引擎

## 许可证

[MIT License](LICENSE)
