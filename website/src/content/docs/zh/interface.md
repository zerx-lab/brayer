---
title: 编写界面
description: 用 Rust 的 ui! 宏描述原生界面，更新元素、处理事件，并使用 Brayer 自带的组件。
order: 3
---

Brayer 的窗口显示的是一个 `Document`，也就是和网页 DOM 类似的元素树。你用标签描述结构，保存要修改的元素 id，之后直接修改它们。框架不会在背后重新渲染整棵树再做对比。

下面的例子都可以写在[快速开始](../getting-started/)那个项目的 `boot` 函数里。例子中的 `doc` 是 `&mut Document`，在 `boot` 里写作 `&mut doc`；`parent` 是要放入内容的元素，最外层用 `doc.body()`。

## 标签

`ui!(retain doc, parent => …)` 在 `parent` 下创建元素：

```rust
let mut status = NodeId::default();
ui!(retain doc, parent =>
	<section class="card">
		<h2>"Upload"</h2>
		<p ref={&mut status}>"Waiting"</p>
	</section>
);
```

- 小写标签是元素，名称和 HTML 一致。
- 文字写在引号里，用 `{表达式}` 插入值。
- `ref={&mut id}` 保存元素的 `NodeId`，之后用它找到这个元素。

## 条件和列表

标签里可以直接写 `if`、`match` 和 `for`。给列表项加上 `key`，列表变化时每一项就能保留原来的元素：

```rust
ui!(retain doc, parent =>
	<ul class="files">
		for file in files, key = file.id {
			<li class:done={file.done}>{file.name.as_str()}</li>
		}
	</ul>
);
```

`class:done={…}` 用来添加或去掉一个 class。

## 修改元素

用 `Document` 的方法，通过 id 修改元素：

```rust
doc.set_text(status, "Uploading");
doc.add_class(status, "busy");
doc.set_attr(status, "aria-busy", "true");
```

窗口会在下一帧显示这些改动。

## 事件

用 `doc.on` 监听元素的事件。处理函数会拿到 document，可以直接修改界面：

```rust
doc.on(add, EventKind::Click, move |doc, _| {
	clicks.set(clicks.get() + 1);
	doc.set_text(count, &clicks.get().to_string());
});
```

处理函数要修改的状态放在它持有的 `Cell` 或 `RefCell` 里，例如这里的 `clicks`。在标签里写 `on:click={…}` 效果相同。

## 组件

`brayer::kit` 提供按钮、菜单、输入框、表格、对话框等组件。先用 setter 设置属性，再挂载：`mount_into` 挂载到已有的元素上，`mount_component` 则追加一个新元素。

```rust
Button::default()
	.label("Save")
	.accent(true)
	.mount_into(doc, save);

let cancel = doc.mount_component::<Button>(actions, Button::default().label("Cancel"));
```

有自身状态的组件会发出 action：

```rust
doc.on_action::<SegmentedAction>(view, move |doc, action| {
	let SegmentedAction::Select(value) = action;
	doc.set_text(status, value);
	true
});
```

[组件页](../../components/)里有每个组件的在线演示和源码。

## 下一步

用 [CSS 和主题](../styling/)设置外观。
