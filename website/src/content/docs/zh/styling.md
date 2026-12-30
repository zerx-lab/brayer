---
title: CSS 与主题
description: 用标准 CSS 设置 Rust 原生应用的样式。介绍 Brayer 支持和不支持的属性、选择器和 at-rule，以及浅色、深色主题的用法。
order: 4
---

Brayer 直接解析标准 CSS 并自行布局，不依赖浏览器。把样式写在 `.css` 文件里，再加到 document 上：

```rust
doc.add_style(sheet!("app.css"));
```

`sheet!` 会把文件编译进应用，发布时不需要附带样式文件。

## 改样式不重新编译

开发时可以让打开的窗口直接读取改过的 CSS。先编译，再带上 `--control` 打开窗口：

```sh
cargo build
./target/debug/my-app --control /tmp/my-app.sock
```

保存 CSS 后，在另一个终端的项目目录里运行：

```sh
./target/debug/my-app ctl css reload
```

窗口会立即换上新样式，应用的状态不变。`my-app` 是快速开始里的项目名，请换成你的应用名。这里直接运行编译好的程序，因为 `cargo run` 发现 CSS 有改动会重新编译。

Windows 上改用端口：两条命令都加上 `--control 7420`，端口号可以自选，例如 `my-app ctl --control 7420 css reload`。

## 支持的功能

| 类别 | 支持 |
| --- | --- |
| 布局 | block、inline、flexbox、grid、表格、浮动、`position`（包括 `sticky` 和 `fixed`） |
| 值 | `calc()`、`min()`、`max()`、`clamp()`、带默认值的自定义属性 |
| 颜色 | 十六进制、`rgb()`、`hsl()`、`oklab()`、`oklch()`、相对颜色、`color-mix()`、`light-dark()` |
| 效果 | 阴影、渐变、滤镜、`backdrop-filter`、混合模式、`clip-path`、遮罩、3D 变换 |
| 动画 | 过渡、关键帧、滚动驱动动画、`spring()` 缓动 |
| 选择器 | 嵌套、属性选择器、`:has()`、`:is()`、`:not()`、`:nth-child()`、`:focus-visible` |
| at-rule | `@media`、`@container`、`@layer`、`@scope`、`@keyframes`、`@starting-style` |

## 与浏览器的差异

- `@media` 只支持以 px 为单位的 `max-width` 和 `max-height`，不支持 `min-width` 和 `width < 600px` 这样的范围写法。请先写宽屏布局，再逐步适配窄屏。
- 不支持 `aspect-ratio`、`grid-template-areas`、`@supports`、`@import` 和 `@property`。
- `@font-face` 会被忽略，字体需要在 Rust 里注册。
- 在网页上，应用用不了电脑里安装的字体，内置字体又不含中文、日文、韩文和阿拉伯文。显示这些文字要自己注册字体，否则会变成方框。Gallery 的做法是用到时再下载，见 [`fonts.rs`](https://github.com/zerx-lab/brayer/blob/release/examples/gallery/src/fonts.rs)。
- 没有 `dvh`、`svh` 和 `lvh`。窗口没有地址栏，用 `vh` 就可以。

遇到不认识的属性或错误的值，只会丢弃这一条声明，并在错误信息里给出行号和列号，其余样式照常生效。

## 跟随主题的颜色

`kit::install(&mut doc, &[&theme::GEIST])` 定义了组件使用的变量。自己的样式也用这些变量，界面就会和组件一起切换主题：

| 变量 | 用途 |
| --- | --- |
| `--bg-1` 到 `--bg-6` | 背景层次，从凹陷的输入区到弹出层表面 |
| `--fill-1` 到 `--fill-4` | 半透明底色：默认、悬停、按下 |
| `--l1` 到 `--l4` | 边框和分隔线 |
| `--t1` 到 `--t4` | 文字颜色，从最强到最弱 |
| `--accent` | 强调色 |

```css
.card {
	border: 1px solid var(--l1);
	background: var(--bg-4);
	color: var(--t1);

	&:hover { background: var(--bg-5); }
	p { color: var(--t2); }
}
```

全部变量见 [Color 颜色页](../../components/color/)。

## 浅色与深色

主题由根元素的 `data-theme` 属性决定。要跟随系统，在系统设置变化时调用 `Theme::follow`：

```rust
fn preferences(&mut self, system: Preferences) -> Preferences {
	Theme::follow(&mut self.doc, system)
}
```

也可以自行指定，比如在菜单里切换：

```rust
Theme::Dark.apply(doc);
```

自定义颜色用 `light-dark()` 同时写出浅色和深色两个值：

```css
.up { color: light-dark(#0a7a45, #4cc38a); }
```

## 下一步

[不打开窗口](../testing/)也能检查界面的外观和行为。
