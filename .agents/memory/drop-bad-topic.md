---
area: repo
type: decision
status: active
summary: 未合并的上游 PR 作为 Brayer 增强保留,每个主题都必须能单独去掉;出问题用 off + sync --pinned
created: 2026-12-30
verified: 2026-12-30
anchors:
  - tools/sync.ts#--pinned
  - tools/compose.ts#export function stuck
  - fork.json#needs
---
未合并的性能 PR 通过 `fork.json` 的主题进入 Brayer。上游的处理结果不影响发布:
- 已合并:sync 自动改用上游的版本,并提示从 `fork.json` 删除该主题。
- 关闭未合并:sync 退出码为 2,必须写 `keep` 说明继续保留的理由,或写 `off` 去掉。
- 发现问题:在 `fork.json` 给该主题写 `off`(值为原因),跑 `bun run sync --pinned`。结果只比当前固定的版本少了该主题和依赖它的主题。测试后按 `framework-upgrade-flow` 打 tag、改 `rev`,发补丁版本。

**Why**:用户要求这些改动随时能去掉,同时不能顺带引入无关的上游改动;普通 sync 总是基于最新的上游 `main`,不适合紧急修复。
**How to apply**:一个主题离开另一个就没有意义或会出错时,写进 `needs`(如 #1829 依赖 #1828)。不要直接删除 `fork.json` 里的条目来代替 `off`:`--pinned` 只看 `off`,而且原因会丢失。
