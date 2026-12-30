---
area: repo
type: decision
status: active
summary: 框架改动只在 zerx-lab/tern(fork)里做,本仓库只用框架的公开 API
created: 2026-12-30
verified: 2026-12-30
anchors:
  - fork.json#https://github.com/zerx-lab/tern
  - crates/brayer/src/lib.rs#stencil_kit
---
`zerx-lab/brayer` 放门面 crate、自有组件、示例和同步工具,只使用框架的公开 API。`zerx-lab/tern` 是框架源码的 fork,与上游 `stencil-hq/tern` 共享 git 历史,所有框架改动都在那里做。
**Why**:共享历史才能直接向上游提 PR;框架层的改进要提交回上游。
**How to apply**:需要改框架时去 fork 开主题分支(见 `fork-branch-rules`),不要把框架源码复制进本仓库,也不要在本仓库绕过公开 API。
