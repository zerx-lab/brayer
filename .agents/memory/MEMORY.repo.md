# 项目记忆:repo

<!-- 生成文件,勿手改:node .agents/skills/project-memory/scripts/memory.mjs index。写入协议:.agents/skills/project-memory/SKILL.md -->

本仓库与框架 fork 的分工、分支规则、框架版本合成与升级。正文在 `.agents/memory/<id>.md`。
类型:decision 取舍理由 · gotcha 非显然坑 · preference 用户偏好/纠正 · reference 仓外资源位置 · context 进行中约束。

## decision

- `base-over-kit` — 自有组件走无样式的 brayer-base,直接基于 stencil-ui 写,不包装也不改造 stencil-kit
- `drop-bad-topic` — 未合并的上游 PR 作为 Brayer 增强保留,每个主题都必须能单独去掉;出问题用 off + sync --pinned
- `fork-branch-rules` — fork(zerx-lab/tern)的分支规则:main 镜像上游,一个主题分支对应一个 PR,next 只用于合成
- `framework-upgrade-flow` — 框架升级走 sync/<日期> 分支:试合成、测试、手动强推 next、打 tag、改 Cargo.toml 的 rev
- `one-line-dependency` — 用户只写一行带版本 tag 的 git 依赖,用 bun run release 发版;第三方 crate 的修复在 fork 里用 path 依赖
- `prs-outside-composition` — 上游 PR #1821、#1977 不属于 Brayer 用到的框架部分,有意不放进 fork.json
- `sync-conflict-resolution` — 试合成有冲突(退出码 2)时在主题分支上解决,不在 next 上解决
- `two-repo-split` — 框架改动只在 zerx-lab/tern(fork)里做,本仓库只用框架的公开 API
