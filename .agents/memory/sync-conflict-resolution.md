---
area: repo
type: decision
status: active
summary: 试合成有冲突(退出码 2)时在主题分支上解决,不在 next 上解决
created: 2026-12-30
verified: 2026-12-30
anchors:
  - tools/sync.ts#2 conflict
---
`bun tools/sync.ts` 退出码为 2 表示有冲突,或 `decide` 里有待决定的事(见 `drop-bad-topic`)。有冲突时报告会列出分支和文件。
- 与上游冲突:在主题分支上合并上游 `main` 解决,对应的 PR 随之更新。
- 两个主题互相冲突:让后一个主题基于前一个,并在后一个的 `needs` 里写上前一个。

**Why**:`next` 每次都重新合成,在它上面解决的冲突下次会丢失。
**How to apply**:解决并推送主题分支后重新运行 `bun tools/sync.ts`,直到退出码为 0。
