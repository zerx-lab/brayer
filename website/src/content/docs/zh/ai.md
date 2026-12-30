---
title: 用 AI 开发
description: 给 Claude Code、Codex、Cursor 等 AI 编程工具用的 Brayer 开发规则，以及方便它们读取的 Markdown 文档。
order: 7
---

AI 编程工具对 Brayer 了解很少，容易按写网页或其他 Rust 框架的习惯去猜。Brayer skill 包含本页的规则、全部文档、每个组件的代码和支持的 CSS 列表（内容为英文）。它是项目里的一个文件夹，AI 不用打开官网就能读。

## 安装 skill

需要 Node.js。在项目根目录运行，并选择你用的 AI 工具：

```sh
npx skills add zerx-lab/brayer --skill brayer
```

把新增的文件连同 `skills-lock.json` 一起提交，项目里的每个人就都用同一个版本。

## 更新 skill

每个 Brayer 版本都带有对应的 skill。更新到最新版：

```sh
npx skills update brayer
```

skill 的版本应该和项目所用的 Brayer 一致。如果项目还在用旧版本，就安装那个 `tag` 的 skill，这里以 `v0.2.0` 为例。之后 `update` 不会再动它，要换回最新版，重新运行上面的安装命令。

```sh
npx skills add zerx-lab/brayer@v0.2.0 --skill brayer
```

`skills` 本身不会自动更新。不过 skill 里要求 AI 先核对自己的版本和 `Cargo.toml` 里的 `tag`，不一致时安装对应的版本。所以改了 `tag` 之后，下一个在项目里工作的 AI 会把 skill 一起换过来。

## 不安装 skill

能打开网页的 AI 也可以直接读这些地址，内容相同：

| 地址 | 内容 |
| --- | --- |
| [`/zh/llms.txt`](https://brayer.pages.dev/zh/llms.txt) | 全部文档和组件的目录 |
| [`/zh/llms-full.txt`](https://brayer.pages.dev/zh/llms-full.txt) | 全部内容合成的一个文件 |
| [`/css.md`](https://brayer.pages.dev/css.md) | 框架支持和不支持的 CSS（英文） |
| `/zh/docs/testing.md`、`/zh/components/button.md` | 任意文档页或组件页的 Markdown 版本：把网址末尾的 `/` 换成 `.md` |

## 通用规则

- **版本要一致。** 这份规则只对应一个 Brayer 版本。如果 `Cargo.toml` 里的 `tag` 是另一个版本，用 `npx skills add zerx-lab/brayer@<tag> --skill brayer -y` 安装对应的 skill，重新读一遍，并告诉用户。那个版本没有 skill 时，以它的源码为准。
- **先查，不要猜。** 使用组件前先读它的页面，那里的代码都能编译运行。其他 API 直接读 Cargo 下载的源码：运行 `cargo metadata --format-version 1`，`brayer` 和 `stencil-ui` 的 `manifest_path` 就是源码位置。
- **只依赖 `brayer`。** 不要添加 `stencil-*` 的 crate，否则项目里会有两份框架，类型互不兼容。需要的内容都在 `brayer::ui`、`brayer::kit`、`brayer::base`、`brayer::theme`、`brayer::icons`、`brayer::window` 和 `brayer::harness` 里。不要修改 `~/.cargo` 下的文件。
- **这不是网页。** 没有 JavaScript、npm 包、HTML 字符串，也没有 WebView。`ui!` 看起来像 JSX，但只创建一次元素，没有 hook、signal，也不会重新渲染。
- **等构建完成。** 首次构建需要几分钟。出现 `Blocking waiting for file lock` 说明另一个构建正在运行，等它结束，不要杀掉 Cargo 进程。开发时用 debug 构建。
- **修复根本原因。** 不要为了让测试通过而改动界面、放宽断言或加重试。
- **`unsafe` 要说明理由。** 每个 `unsafe` 块前都要写 `// SAFETY:` 注释，说明为什么是安全的。
- **检查结果。** 运行 `cargo test`。改动了外观时，再运行 `cargo run -- shot --theme both`，并查看 `target/shots` 里的截图。不要截取桌面，也不要用系统自动化工具操作窗口。只报告实际运行过的检查。

## 界面代码规则

- 用 `ui!(retain doc, parent => …)` 创建一次结构，用 `ref` 保存需要的 id，之后用 `doc.set_text`、`doc.add_class` 和 `doc.set_attr` 修改这些元素。不要为了改一段文字而重建整个子树。
- `ui!` 里的每个 `for` 都要写 `key`，值取自数据本身，例如文件的 id，不要用列表里的序号。
- 先找现成的组件，再考虑自己写。`brayer::kit` 是带样式的组件；`brayer::base` 只有行为、没有外观，适合自己设计样式。给 `div` 加点击事件并不等于按钮，它没有焦点、键盘操作和无障碍支持。
- 给 `brayer::base` 的组件写样式时，用组件自己设置的属性来选择，例如 `[part='thumb']` 和 `[data-state='open']`，不要给它的内部元素编造 class。
- 事件处理函数在 UI 线程上运行，要尽快返回。耗时的工作放到别处，完成后保存结果并调用 `wake.wake()`。应用在 `waker` 方法里拿到这个 `brayer::window::Wake`，在 `refresh` 里把结果更新到 document。Gallery 的 [`lib.rs`](https://github.com/zerx-lab/brayer/blob/release/examples/gallery/src/lib.rs) 就是这样加载字体的。
- 延时操作用 `doc.after_for(node, ms, …)`，元素移除后它会自动取消。时间从 `doc.now` 读取。动画和定时器不要用 sleep，也不要读系统时间，因为测试推进的是应用自己的时钟。
- 只显示图标的控件必须有名称：`IconButton` 用 `.label(…)`，普通元素用 `aria-label`。也只有这类控件需要悬停提示，用 `title` 设置，并且要注册 `kit::chrome::Chrome` 扩展。
- 保留 `boot` 里的 `kit::install` 和 `preferences` 里的 `Theme::follow`。少了它们，组件会没有样式，或者不跟随系统主题。

## CSS 规则

样式写在 `.css` 文件里，用 `sheet!` 加载。它在编译时检查文件，用了框架不支持的属性会编译失败。框架支持大部分 CSS，但不是全部，用到不常见的写法前先查[支持的 CSS 列表](https://brayer.pages.dev/css.md)。常见的错误有：

| 不支持 | 改用 |
| --- | --- |
| `@media (min-width: 600px)`、`@media (width < 600px)` | 先写宽屏布局，再写 `@media (max-width: 599px)` |
| `@supports (display: grid)` | 不需要，各平台支持的 CSS 相同 |
| `aspect-ratio: 16 / 9` | 分别设置宽和高 |
| `grid-template-areas: "a b"` | 在子元素上写 `grid-column: 1 / 3` |
| `height: 100dvh` | `height: 100vh` |
| `width: fit-content` | `width: max-content` |
| `font-feature-settings: "tnum"` | `font-variant-numeric: tabular-nums` |
| `-webkit-text-fill-color: transparent` | `color: transparent` |
| `counter-reset: item` | 在 Rust 里用 `doc.set_text` 设置数字 |
| `color: lab(50% 40 60)` | `color: oklch(60% 0.1 250)` |

- `@font-face` 会被忽略，而且不报错。字体要在 Rust 里注册。
- 颜色用[主题变量](../styling/#跟随主题的颜色)。自定义颜色写成 `light-dark(…, …)`，不要在 `[data-theme='dark']` 下另写一条规则。
- 不要用 `top`、`margin`、`translate` 或 `vertical-align` 把文字、图标挪动一两个像素来居中，应该裁掉文字上下的空白：

```css
.status {
	display: flex;
	align-items: center;
	gap: 6px;

	.label { text-box: trim-both cap alphabetic; }
}
```

- 用 `hidden` 隐藏的元素，如果有规则设置了它的 `display`，选择器要加上 `:not([hidden])`，否则元素仍会显示。
- `:has()` 要写在有自己的 class、后代不多的元素上，不要写在包含整个窗口的容器上，因为里面每次变化都要重新匹配。

## 默认设计规则

项目有自己的设计规范时，以项目的为准。

- 给人读的文字都用无衬线字体，等宽字体只用于代码和终端输出。会变化或需要按列对齐的数字加上 `font-variant-numeric: tabular-nums`。
- 英文标签只把首字母大写，不要全大写。
- 颜色要有含义。`--accent` 用于主要操作、焦点和已打开的开关，每个视图只有一个主要操作。选中的行用 `--fill-3` 这样的中性背景。浅色和深色主题下，文字对比度都不低于 4.5:1。
- 每组内容只用一层背景，内部用 `1px` 的 `--l1` 分隔线，不要卡片套卡片。
- 不加装饰：圆角框侧边的彩色竖条、发光、渐变按钮、胶囊形的文字按钮、蓝灰色的深色主题。
- `glass()` 和模糊只用于菜单、对话框这类浮层，不要放在需要阅读或编辑的文字后面。
- 除了正常状态，还要设计加载中、空和出错的状态。空状态要说明下一步做什么，出错时要说明哪里失败、可以怎么处理。
- 能撤销的操作就不要弹窗确认。无法恢复的操作用 `Dialog::new(…)` 加 `.alert()` 和 `.danger(true)` 来确认，按钮写明结果（“删除分支”，而不是“确定”），并且不能设为默认按钮。
- 动画要短，只对 `opacity` 和 `transform` 做动画，长列表里不要对尺寸做动画。输入文字、用键盘在列表里移动时不加动画。
- 所有操作都能用键盘完成。Esc 只关闭最上面的一层。重要的内容不能只在悬停时出现，因为触屏没有悬停。
- 同一信息只显示一次，不要在相邻的元素里重复标题、图标或状态。
- 浅色和深色都要看，再用 `size 390 844` 检查手机尺寸。

## 测试规则

- 需要查看的每个状态都写成 [`goldens/` 里的脚本](../testing/#截图)，不要为了截图在应用里加专用代码。
- 脚本里用 `wait 300` 等待。它推进应用的时钟，不会真的等待。
- 在 `cargo test` 里用 `Session` 操作应用，断言用户能察觉的结果：文字、状态、点击后的变化。不要断言样式常量或用户看不到的结构。
- 时好时坏的测试说明有 bug，要找出原因，不要靠重跑。
