<div align="center">

<h1>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/logo/logo-dark.svg">
    <img src="assets/logo/logo.svg" alt="Brayer" height="72">
  </picture>
</h1>

**纯 Rust 的原生 UI 框架**

用 DOM 和 CSS 写界面，由 GPU 直接渲染，不内嵌浏览器。

[官网与文档](https://brayer.pages.dev/zh/) · [English](README.md)

[![License: MIT](https://img.shields.io/badge/license-MIT-2f62f0)](LICENSE)
[![Rust: nightly](https://img.shields.io/badge/rust-nightly-2f62f0)](rust-toolchain.toml)

</div>

## 特性

- **熟悉的写法**：类似 JSX 的 `ui!` 宏描述结构，标准 CSS 描述样式。
- **GPU 渲染**：按平台使用 Metal、Direct3D 11、Vulkan、OpenGL 或 WebGPU。
- **自带组件与主题**：按钮、表单、菜单、对话框、表格等，明暗主题跟随系统。
- **无窗口测试**：用脚本模拟操作、检查状态、输出截图，不需要显示器。
- **单一依赖**：应用只需依赖 `brayer` 一个 crate。

## 快速开始

需要 [rustup](https://rustup.rs)。在自己的项目里使用，不用克隆本仓库，在 `Cargo.toml` 里加上：

```toml
[dependencies]
brayer = { git = "https://github.com/zerx-lab/brayer", tag = "v0.1.1" }
```

再把这个版本的 [`rust-toolchain.toml`](https://github.com/zerx-lab/brayer/blob/release/rust-toolchain.toml) 和 [`.cargo/config.toml`](https://github.com/zerx-lab/brayer/blob/release/.cargo/config.toml) 复制到项目里的相同位置，所需的 nightly 会自动安装。更新时改 `tag`，各版本的改动见 [Releases](https://github.com/zerx-lab/brayer/releases)。

第一个窗口的完整代码见[文档](https://brayer.pages.dev/zh/docs/)。

用 AI 写代码时，先安装 Brayer skill，里面有开发规则、文档和组件代码，[随版本更新](https://brayer.pages.dev/zh/docs/ai/)：

```sh
npx skills add zerx-lab/brayer --skill brayer
```

在本仓库里运行示例：

```sh
cargo run -p hello           # 打开示例窗口
cargo run -p hello -- shot   # 无窗口渲染，截图输出到 target/shots
```

## 组件展示

[`examples/gallery`](examples/gallery) 是一个完整应用：实时刷新的行情页，加上 StencilKit 各组件的展示页。桌面、Web、iOS 和 Android 用的是同一套代码。

```sh
cargo run -p gallery             # macOS、Windows、Linux
bun run gallery web --run        # 构建并打开本地服务，浏览器需支持 WebGPU
bun run gallery ios --run        # 装到 iPhone 模拟器，需要 Xcode
bun run gallery android --run    # 装到已连接的设备或模拟器，需要 Android SDK、NDK、JDK 和 Python 3.11+
```

不加 `--run` 只构建，产物在 `target/gallery`。在命令后加页面名可以直接打开该页，例如 `cargo run -p gallery -- button`；网页用 `#button`。

## 示例

一个计数器的核心代码，完整版本见 [`examples/hello`](examples/hello/src/main.rs)：

```rust
ui!(retain &mut doc, body =>
    <main class="hello">
        <h1>"Brayer"</h1>
        <p id="count" ref={&mut count}>"0"</p>
        <button id="add" ref={&mut add}></button>
    </main>
);

Button::default()
    .label("Add one")
    .accent(true)
    .mount_into(&mut doc, add);

let clicks = Cell::new(0_u32);
doc.on(add, EventKind::Click, move |doc, _| {
    clicks.set(clicks.get() + 1);
    doc.set_text(count, &clicks.get().to_string());
});
```

## 项目结构

| 路径 | 内容 |
| --- | --- |
| [`crates/brayer`](crates/brayer) | 框架入口，应用唯一需要依赖的 crate |
| [`crates/base`](crates/base) | 无样式组件：只管行为、焦点和无障碍，外观由应用的 CSS 决定 |
| [`examples/hello`](examples/hello) | 最小示例应用 |
| [`examples/gallery`](examples/gallery) | 组件展示应用 |
| [`tools`](tools) | 框架版本同步、各端打包工具 |
| [`website`](website) | 官网与文档 |

## 与 StencilKit 的关系

Brayer 基于 Stencil Labs 的 [StencilKit](https://github.com/stencil-hq/tern)，由 zerx-lab 独立维护，不是 Stencil Labs 的官方项目。

框架源码的改动放在 [`zerx-lab/tern`](https://github.com/zerx-lab/tern)，并以 PR 形式提交回上游。目前主要改进 macOS 上的启动速度和空闲内存占用。

## 许可证

[MIT](LICENSE)。发布应用时，请附上框架的 [第三方许可声明](https://github.com/zerx-lab/tern/blob/main/THIRD-PARTY-NOTICES.txt)。
