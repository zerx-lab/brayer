---
area: repo
type: decision
status: active
summary: 自有组件走无样式的 brayer-base,直接基于 stencil-ui 写,不包装也不改造 stencil-kit
created: 2026-12-30
verified: 2026-12-30
anchors:
  - crates/base/src/lib.rs#brayer-base
  - crates/base/Cargo.toml#stencil-ui
  - crates/base/src/editor.rs#CodeHandle
---
`crates/base` 参照 gpui-kit 的 base 层:只管行为、焦点、浮层和无障碍,外观由应用的 CSS 决定。它只依赖 `stencil-ui`,不依赖 `stencil-kit`。
唯一例外是 `Editor`:用户决定接入,它包装框架的 `stencil-code`,后者依赖 kit,所以放在默认关闭的 cargo feature `editor` 后面。
**Why**:用户要自己的组件体系,而不是 Tern 的。kit 的行为和样式绑在一起:选中状态从 `.on` class 读,样式表和 token 命名也是 Tern 的,包装它去不掉这些。
**How to apply**:新组件写在 `crates/base`,状态只写到属性上,约定见 `crates/base/src/lib.rs` 的文档。以后的带样式组件层建在 base 之上;gallery 迁完之前保留 `brayer::kit`。
