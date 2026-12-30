---
title: Building an interface
description: Describe a native interface in Rust with the ui! macro, update elements, handle events and mount Brayer's ready-made components.
order: 3
---

A Brayer window shows a `Document`: a tree of elements like a web page's DOM. You describe it with markup, keep the ids of the elements you want to change, and change them directly. Nothing is re-rendered or compared behind your back.

You can try the examples below in the `boot` function of the project from [Getting started](../getting-started/). In them, `doc` is a `&mut Document`, which `boot` writes as `&mut doc`. `parent` is the element to put things in; at the top level that is `doc.body()`.

## Markup

`ui!(retain doc, parent => …)` creates elements under `parent`:

```rust
let mut status = NodeId::default();
ui!(retain doc, parent =>
	<section class="card">
		<h2>"Upload"</h2>
		<p ref={&mut status}>"Waiting"</p>
	</section>
);
```

- Lowercase tags are elements, with the names you know from HTML.
- Text goes in quotes. `{expression}` inserts a value.
- `ref={&mut id}` stores the element's `NodeId`, so you can reach it later.

## Conditions and lists

`if`, `match` and `for` work inside the markup. Give list items a `key`, so that each keeps its element when the list changes:

```rust
ui!(retain doc, parent =>
	<ul class="files">
		for file in files, key = file.id {
			<li class:done={file.done}>{file.name.as_str()}</li>
		}
	</ul>
);
```

`class:done={…}` turns a class on or off.

## Change what is there

Methods on `Document` change an element through its id:

```rust
doc.set_text(status, "Uploading");
doc.add_class(status, "busy");
doc.set_attr(status, "aria-busy", "true");
```

The window shows the change with its next frame.

## Events

Listen on an element with `doc.on`. The handler gets the document, so it can change it:

```rust
doc.on(add, EventKind::Click, move |doc, _| {
	clicks.set(clicks.get() + 1);
	doc.set_text(count, &clicks.get().to_string());
});
```

State that a handler changes lives in a `Cell` or `RefCell` it owns, as `clicks` does here. In markup, `on:click={…}` does the same.

## Components

`brayer::kit` has buttons, menus, fields, tables, dialogs and more. A component is built with setters and then mounted. `mount_into` puts it into an element you made, `mount_component` appends a new one:

```rust
Button::default()
	.label("Save")
	.accent(true)
	.mount_into(doc, save);

let cancel = doc.mount_component::<Button>(actions, Button::default().label("Cancel"));
```

Components with their own state report actions:

```rust
doc.on_action::<SegmentedAction>(view, move |doc, action| {
	let SegmentedAction::Select(value) = action;
	doc.set_text(status, value);
	true
});
```

The [component pages](../../components/) show each of them with a live demo and its source.

## Next

Give it a look with [CSS and themes](../styling/).
