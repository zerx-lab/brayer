<div align="center">

# Brayer

**纯 Rust 的原生 UI 框架**

用 DOM 和 CSS 写界面，由 GPU 直接渲染，不内嵌浏览器。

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

需要 [rustup](https://rustup.rs)，工具链版本会按 `rust-toolchain.toml` 自动安装。

```sh
cargo run -p hello           # 打开示例窗口
cargo run -p hello -- shot   # 无窗口渲染，截图输出到 target/shots
```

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
| [`examples/hello`](examples/hello) | 最小示例应用 |
| [`tools`](tools) | 框架版本同步工具 |

## 与 StencilKit 的关系

Brayer 基于 Stencil Labs 的 [StencilKit](https://github.com/stencil-hq/tern)，由 zerx-lab 独立维护，不是 Stencil Labs 的官方项目。

框架源码的改动放在 [`zerx-lab/tern`](https://github.com/zerx-lab/tern)，并以 PR 形式提交回上游。目前主要改进 macOS 上的启动速度和空闲内存占用。

## 许可证

[MIT](LICENSE)。发布应用时，请附上框架的 [第三方许可声明](https://github.com/zerx-lab/tern/blob/main/THIRD-PARTY-NOTICES.txt)。
