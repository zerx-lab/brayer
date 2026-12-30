# Brayer

纯 Rust 的原生 UI 框架：保留式 DOM、CSS、GPU 渲染，不内嵌浏览器。

Brayer 建立在 Stencil Labs 的 [StencilKit](https://github.com/stencil-hq/tern)（MIT）之上，由 zerx-lab 独立维护，不是 Stencil Labs 的官方项目。框架层的改进会提交回上游。

## 运行示例

```sh
cargo run -p hello           # 打开窗口
cargo run -p hello -- shot   # 无窗口渲染成图片
```

## 目录

| 路径 | 内容 |
| --- | --- |
| `crates/brayer` | 应用唯一需要依赖的 crate |
| `examples/hello` | 最小应用，也验证框架升级后公开 API 仍可用 |
| `fork.json` | 上游、fork 和要合入的主题分支 |
| `tools/sync.ts` | 试合成下一个框架版本，只报告，不改动任何分支 |

## 两个仓库

- **`zerx-lab/brayer`（本仓库）**：门面 crate、自有组件、示例、同步工具。只使用框架的公开 API。
- **[`zerx-lab/tern`](https://github.com/zerx-lab/tern)**：框架源码的 fork，与上游共享历史。所有框架改动都在那里做，才能直接向上游提 PR。

## 分支

### `zerx-lab/brayer`

| 分支 | 用途 |
| --- | --- |
| `main` | 唯一长期分支，始终能编译，框架固定在一个已验证的版本 |
| `feat/*`、`fix/*` | 短期开发分支，合并后删除 |
| `sync/<日期>` | 升级框架版本，一次升级一个分支 |

### `zerx-lab/tern`

| 分支 | 用途 | 规则 |
| --- | --- | --- |
| `main` | 上游 `main` 的镜像 | 只快进，不放自己的提交 |
| `perf/*`、`fix/*`、`feat/*` | 提给上游的改动 | 从上游 `main` 切出，一个分支对应一个 PR，合并后删除 |
| `keep/*` | 上游不收、但 Brayer 需要的改动 | 在 `fork.json` 的 `keep` 里写明理由，越少越好 |
| `next` | 上游 `main` + `fork.json` 里的全部主题 | 由 `tools/sync.ts` 合成，测试通过后手动强推；不在上面开发，不直接依赖 |
| `brayer-<日期>`（tag） | 通过验证的 `next` | 不可变，`Cargo.toml` 固定到它 |

`Cargo.toml` 目前固定在 `brayer-2026-12-30`，包含下面的全部主题。还没有 `keep/*` 分支。

### 当前主题

| 分支 | 上游 PR | 功能 |
| --- | --- | --- |
| `fix/inline-containing-block` | [#1632](https://github.com/stencil-hq/tern/pull/1632) | 绝对定位元素以已定位的行内元素为基准 |
| `perf/first-frame` | [#1822](https://github.com/stencil-hq/tern/pull/1822) | macOS 先画好首帧再显示窗口 |
| `perf/keep-shaders-macos` | [#1829](https://github.com/stencil-hq/tern/pull/1829) | macOS 跨启动保留编译好的着色器 |
| `perf/idle-frame-memory` | [#1823](https://github.com/stencil-hq/tern/pull/1823) | macOS 空闲窗口释放备用缓冲 |
| `perf/frame-target-size` | [#1824](https://github.com/stencil-hq/tern/pull/1824) | 首个帧缓冲更贴近窗口大小 |
| `perf/keep-translated-msl` | [#1828](https://github.com/stencil-hq/tern/pull/1828) | macOS 跨启动保留翻译好的 MSL |

`bench/retina-display`（#1821）和 `fix/procs-header-overlap`（#1977）也是上游 PR，但不属于 Brayer 用到的框架部分，不参与合成。

### 处理冲突

`bun tools/sync.ts` 退出码为 2 表示有冲突，报告会列出分支和文件。在主题分支上合并上游 `main` 解决，PR 随之更新。两个主题互相冲突时，让后一个基于前一个。

## 许可证

[MIT](LICENSE)。发布应用时，还要附上框架的 [THIRD-PARTY-NOTICES.txt](https://github.com/zerx-lab/tern/blob/main/THIRD-PARTY-NOTICES.txt)。
