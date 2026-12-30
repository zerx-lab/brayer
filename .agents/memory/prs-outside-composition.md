---
area: repo
type: decision
status: active
summary: 上游 PR #1821、#1977 不属于 Brayer 用到的框架部分,有意不放进 fork.json
created: 2026-12-30
verified: 2026-12-30
anchors:
  - fork.json#topics
---
fork 里的 `bench/retina-display`(stencil-hq/tern#1821)和 `fix/procs-header-overlap`(stencil-hq/tern#1977)也是提给上游的 PR,但不参与合成。
**Why**:它们改的不是 Brayer 用到的框架部分。
**How to apply**:不要因为 `fork.json` 里没有就补上。fork 里还有其他未登记的分支,登记前先确认 Brayer 是否需要。
