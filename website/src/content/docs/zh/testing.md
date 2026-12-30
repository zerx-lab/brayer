---
title: 无窗口测试
description: 用脚本离屏操作 Rust 原生应用：点击、输入、截图，浅色和深色都能测，再用 cargo test 检查状态。
order: 5
---

每个 Brayer 应用都可以离屏运行：用脚本模拟用户操作并截图。运行时需要 GPU 或软件图形驱动，但不需要显示器。

## 截图

脚本是文本文件，每行一条命令。下面这个脚本操作[快速开始](../getting-started/)里的计数器，把它保存为项目里的 `goldens/counter.txt`：

```txt
# Three clicks count to three.
shot start
click "#add"
click "#add"
click "#add"
hover "#count"
wait 300
shot counted
```

用 `shot` 运行应用的全部脚本：

```sh
cargo run -- shot
cargo run -- shot --theme both
```

截图输出到 `target/shots`，每张图附带一个记录布局的 JSON 文件。加上 `--theme both`，每个脚本会分别用浅色和深色运行一遍。

脚本所在的目录由 `#[brayer::app(…)]` 里的 `goldens = "goldens"` 指定，也可以直接传文件：`shot path/to/script.txt`。

## 常用命令

| 命令 | 作用 |
| --- | --- |
| `size 390 844` | 调整窗口大小，这里是手机尺寸 |
| `click "#add"` | 点击元素，用 CSS 选择器查找 |
| `hover "#count"` | 把指针移到元素上 |
| `type "hello"` | 在当前聚焦的输入框里输入文字 |
| `key Escape` | 按下一个键 |
| `wait 300` | 让时间前进 300 毫秒，不会真的等待 |
| `shot name` | 截图 |

`cargo run -- help dev` 会打印测试工具自带的帮助。

## 在 `cargo test` 里断言

`Session` 可以在测试里执行同样的命令，并读取 document 的内容。把测试写在 `main.rs` 末尾的 `#[cfg(test)] mod tests { … }` 里，用 `cargo test` 运行：

```rust
use std::path::PathBuf;

use brayer::harness::{Session, Viewport};

use super::*;

#[test]
fn clicks_on_the_button_count_up() {
	let mut session = Session::<MyApp>::new(Vec::new()).expect("a GPU");
	let viewport = Viewport { width: 480.0, height: 320.0, scale: 1.0 };
	session
		.open("my-app", PathBuf::new(), viewport, false, "")
		.expect("boots");

	for _ in 0..3 {
		session.control("click \"#add\"").0.expect("clicks");
	}

	let doc = session.app().ui();
	let count = doc.get_element_by_id("count").expect("mounted");
	assert_eq!(doc.text_content(count), "3");
}
```

`open` 里的 `false` 表示主题，深色传 `true`。

## 下一步

为桌面、Web 和手机[构建应用](../platforms/)。
