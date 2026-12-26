# `slimdom` 中文 KOL 推荐文案包（M5）

所有数据均来自本机实测（`v0.3.2`，零虚构），可直接发送给 **GitHubDaily（X / 私信）**、**逛逛GitHub**、**AI前线**、**小红书**。

> **仓库链接：** `https://github.com/emirflux/slimdom`  
> **动态终端演示图：** `https://raw.githubusercontent.com/emirflux/slimdom/main/assets/slimdom-demo-animated.svg`  
> **一键复现基准：** `python bench/compare_extractors.py`

---

## 1. GitHubDaily（X `@GitHubDaily` / 投稿私信）

```text
推荐一个很轻量的开源 Rust 工具：slimdom（3.20 MB 单文件 CLI + MCP 服务，MIT）

解决的问题很直接：AI Agent 抓电商/SaaS 页面时，Readability 类正文提取器会丢掉价格/库存/按钮；Playwright 无头浏览器又要吃几百 MB 内存、等几秒。

slimdom 零浏览器、单二进制直接在 ~1 ms 内把臃肿 HTML 压缩 89.5%–97.2%，并保留两部分结构化输出：
- [PRODUCT]/[CATALOG]：价格、原价、货币、库存、SKU、去重商品列表
- [ACTIONS]：带绝对 URL 的可点击动作索引（[b1]/[i1]/[a1]），自动剔除隐藏节点和导航噪音

本机实测（47 KB 电商详情页，50 次热跑）：1.23 ms（816 pages/s），11,694 tok → 328 tok（省 97.2%）。内置 2 个 stdio MCP 工具（diet_html / diet_url），可直接接入 Claude Code / Cursor。

GitHub：https://github.com/emirflux/slimdom
```

---

## 2. 逛逛GitHub / AI前线（公众号 / 社区推荐）

```text
标题：3.2 MB 单文件 Rust 工具，把 47 KB 电商 HTML 压成 328 Token（~1 ms，零无头浏览器）

做 AI Agent 抓取和购物自动化时最头疼两件事：
1. 普通正文提取器会把价格、库存、SKU、按钮全部删掉；
2. 上无头浏览器（Chromium/Playwright）内存开销大、冷启动慢、成本高。

开源项目 slimdom（MIT）用单个 3.20 MB 的 Rust 二进制解决了这个问题：
- 内置 HTML5 解析器 + TLS + URL 自动补全 + stdio MCP 服务；
- 同时输出商品结构化数据（[PRODUCT]/[CATALOG]）与可点击动作映射（[ACTIONS]）；
- 附带可复现对比脚本 bench/compare_extractors.py（对比 BeautifulSoup4 / lxml.html）与 Linux/Windows 预编译包；
- Windows 可通过 Scoop 一行安装：scoop bucket add emirflux https://github.com/emirflux/scoop-bucket && scoop install slimdom

项目地址：https://github.com/emirflux/slimdom
```

---

## 3. 小红书（图文笔记）

```text
标题：AI Agent 抓网页省 97% Token！3.2MB 的 Rust 神器

配图：仓库顶部 slimdom-demo-animated.svg 截图 + 对比表截图

正文：
给 Claude Code / Cursor 喂原始 HTML 真的太烧 Token 了！
47 KB 的商品页动不动 11,000+ Token，用无头浏览器又慢又吃内存。

开源了一个超轻量的 Rust 工具 slimdom（MIT，只有 3.20 MB）：
✅ 零无头浏览器，本地热解析 ~1 ms/页
✅ Token 压缩 89.5%–97.2%（电商页 11,694 → 328 Token）
✅ 自动保留价格/库存/SKU + 可点击按钮索引 [b1][a1]
✅ 原生支持 MCP，配置一行就能接入 Claude Code / Cursor

搜 GitHub：emirflux/slimdom
#AI编程 #Rust #MCP #ClaudeCode #开源项目
```
