---
area: repo
type: decision
status: active
summary: 框架升级走 sync/<日期> 分支:试合成、测试、手动强推 next、打 tag、改 Cargo.toml 的 rev
created: 2026-12-30
verified: 2026-12-30
anchors:
  - tools/sync.ts#Changes no branch, tag or pin
  - Cargo.toml#Every pin below names the
  - website/scripts/rules.ts#--reviewed
---
本仓库在 `main` 上开发,始终能编译,框架固定在一个已验证的版本;`release` 指向最新发布的版本,只由 `tools/release.ts` 移动;`feat/*`、`fix/*` 是短期分支,合并后删除;`sync/<日期>` 专用于升级框架,一次升级一个分支。

升级步骤:
1. `bun run sync` 试合成(只报告)。先处理报告里的 `decide` 和 `left`,见 `drop-bad-topic`。
2. 合成结果测试通过后,手动强推到 fork 的 `next`,并打 tag `brayer-<日期>`。
3. 把 `Cargo.toml` 里所有框架依赖的 `rev` 一起改成该 tag 的提交。同一天打第二个 tag 时加后缀:`brayer-<日期>-2`。
4. 在 `website/` 跑 `bun run rules`:列出 tern 的 AI 规则自上次核对后的改动。与应用开发有关的改到中英文 `ai.md`,再跑 `bun run rules --reviewed`;不处理则官网构建失败。tern 的 skill 有过时说法(如 `:disabled` 不支持、`Dialog::alert()`),以 `cargo test -p brayer` 的结果为准,不照抄。

**Why**:强推和改版本影响所有使用者,所以工具只报告,由人在测试后执行。
**How to apply**:`Cargo.toml` 写的是 `rev` 而不是 tag 名,要核对版本用 `git ls-remote --tags` 查 tag 对应的提交。
