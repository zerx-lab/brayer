---
area: repo
type: decision
status: active
summary: 用户只写一行不带 rev 的 git 依赖;第三方 crate 的修复在 fork 里用 path 依赖,不要求用户写 patch
created: 2026-12-30
verified: 2026-12-30
anchors:
  - website/src/lib/setup.ts#the reader's Cargo.lock pins the commit
  - fork.json#keep/vendored-path-deps
---
用户的 `Cargo.toml` 只写 `brayer = { git = "…" }`,提交由 `Cargo.lock` 固定,`cargo update brayer` 会连框架一起更新。本仓库也不写 `[patch.crates-io]`,这样测到的就是用户实际编译的依赖。
**Why**:用户要求全平台可用,且不必每次更新一堆 `rev`。Cargo 只读最外层 workspace 的 patch,框架自己的 patch 对用户无效;path 依赖则会跟随。
**How to apply**:
- 上游给 `vendor/` 新增修复时,若该 crate 只有框架自己直接依赖,就在 fork 的 `keep/vendored-path-deps` 里改成 path 依赖。
- `mio`、`syntect`、`tracing-core` 还被第三方 crate 依赖,path 覆盖不到,用户拿到的是 crates.io 版本。其中 `mio` 的修复针对 Windows 系统资源不足时的崩溃。
- `main` 直接面向用户,推送前必须能用。
