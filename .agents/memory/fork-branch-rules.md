---
area: repo
type: decision
status: active
summary: fork(zerx-lab/tern)的分支规则:main 镜像上游,一个主题分支对应一个 PR,next 只用于合成
created: 2026-12-30
verified: 2026-12-30
anchors:
  - fork.json#topics
  - tools/compose.ts#keep?: string
---
- `main`:上游 `main` 的镜像,只快进,不放自己的提交。
- `perf/*`、`fix/*`、`feat/*`:提给上游的改动。从上游 `main` 切出,一个分支对应一个 PR,合并后删除。
- `keep/*`:上游不收、但 Brayer 需要的改动。在 `fork.json` 对应主题的 `keep` 字段写明理由,越少越好。
- `next`:上游 `main` + `fork.json` 的全部主题。不在上面开发,也不直接依赖。
- `brayer-<日期>`(tag):通过验证的 `next`,不可变。

**Why**:主题分支保持独立,才能逐个提给上游;`next` 会被强推,只有 tag 对应的提交能固定。
**How to apply**:新增框架改动时从上游 `main` 切主题分支,并登记到 `fork.json` 的 `topics`。
