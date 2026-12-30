---
title: 快速开始
description: 安装 Rust 工具链，运行 Brayer 示例，创建第一个带窗口、样式表和按钮的 Rust 原生应用。
order: 1
---

Brayer 目前是 0.1 版，还没有发布到 crates.io。现阶段最简单的用法是克隆仓库，直接在里面开发：工具链和框架版本都已经配置好了。

## 准备工作

- [rustup](https://rustup.rs)。Brayer 需要 nightly 工具链，具体版本写在 `rust-toolchain.toml` 里，首次构建时会自动安装。
- Git，以及系统常用的 C 工具链（macOS 上是 Xcode Command Line Tools，Windows 上是 Visual Studio 生成工具）。

## 运行示例

```sh
git clone https://github.com/zerx-lab/brayer.git
cd brayer
cargo run -p hello
```

这会打开一个计数器窗口。首次构建要连同框架一起编译，耗时较长，之后只编译改动的部分。

Gallery 是更完整的示例，包含一个行情页和各个组件的展示页：

```sh
cargo run -p gallery
cargo run -p gallery -- button
```

第二条命令会直接打开指定组件的页面。

## 创建应用

`examples/` 下的每个目录都会自动加入 workspace。新建一个目录，放入下面三个文件。

`examples/my-app/Cargo.toml`：

```toml
[package]
name = "my-app"
version.workspace = true
edition.workspace = true
publish.workspace = true

[dependencies]
brayer.workspace = true
```

`examples/my-app/src/app.css`：

```css
.app {
	display: flex;
	align-items: center;
	justify-content: center;
	gap: 16px;
	height: 100%;
	color: var(--t1);
}
```

`examples/my-app/src/main.rs`：

```rust
use brayer::{
	kit::{self, Button, Theme},
	prelude::*,
	sheet, theme,
};

struct MyApp {
	doc: Document,
}

impl Doc for MyApp {
	fn ui(&mut self) -> &mut Document {
		&mut self.doc
	}

	fn preferences(&mut self, system: Preferences) -> Preferences {
		Theme::follow(&mut self.doc, system)
	}
}

fn window() -> WindowOptions {
	WindowOptions {
		title: "My app".into(),
		size: Size::new(480.0, 320.0),
		..WindowOptions::default()
	}
}

#[brayer::app(
	name = "my-app",
	id = "com.example.my-app",
	window = window,
	extensions = [kit::chrome::Chrome],
	harness,
	crate = brayer::window,
	harness_crate = brayer::harness
)]
fn boot(_args: &[String], _mode: Mode) -> Result<MyApp, String> {
	let mut doc = <MyApp as App>::new_ui();
	kit::install(&mut doc, &[&theme::GEIST]);
	doc.add_style(sheet!("app.css"));

	let mut save = NodeId::default();
	let body = doc.body();
	ui!(retain &mut doc, body =>
		<main class="app">
			<p>"Nothing saved yet"</p>
			<button ref={&mut save}></button>
		</main>
	);
	Button::default().label("Save").accent(true).mount_into(&mut doc, save);

	Ok(MyApp { doc })
}
```

运行：

```sh
cargo run -p my-app
```

## 各部分的作用

- `MyApp` 持有 `Document`，也就是窗口所显示的元素树，通过 `Doc` trait 交给框架。
- `preferences` 在启动时和系统设置变化时调用，`Theme::follow` 在这里切换浅色和深色。
- `kit::install` 加入组件的样式表和主题。
- `#[brayer::app]` 生成 `main`、窗口和命令行，其中包括[离屏截图](../testing/)。

## 在其他 workspace 中使用

如果应用不在这个仓库里，只加依赖还不够，需要从仓库复制以下内容：

- `Cargo.toml` 里的 `[patch.crates-io]` 表，因为 Cargo 只读取根 workspace 的 patch；
- `rust-toolchain.toml`，它指定了构建框架所用的 nightly 版本；
- `.cargo/config.toml`，里面有框架需要的构建设置。

## 下一步

用 `ui!` 宏、事件和组件[编写界面](../interface/)。
