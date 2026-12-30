---
area: repo
type: decision
status: active
summary: 用户只写一行带版本 tag 的 git 依赖,用 bun run release 发版;第三方 crate 的修复在 fork 里用 path 依赖
created: 2026-12-30
verified: 2026-12-30
anchors:
  - website/src/lib/setup.ts#The tag of the last release
  - tools/release.ts#HEAD:refs/heads/release
  - fork.json#keep/vendored-path-deps
  - website/scripts/skill.ts#Only tools/release.ts runs it
---
用户的 `Cargo.toml` 只写 `brayer = { git = "…", tag = "v0.1.0" }`,改 `tag` 就连框架一起更新。跟随 `main` 会让每个提交(包括只改官网的)都变成一次更新,用户也看不出版本。暂时不能发布到 crates.io:它不接受 git 依赖。本仓库也不写 `[patch.crates-io]`,这样测到的就是用户实际编译的依赖。
**Why**:用户要求全平台可用,且不必每次更新一堆 `rev`。Cargo 只读最外层 workspace 的 patch,框架自己的 patch 对用户无效;path 依赖则会跟随。
**How to apply**:
- 上游给 `vendor/` 新增修复时,若该 crate 只有框架自己直接依赖,就在 fork 的 `keep/vendored-path-deps` 里改成 path 依赖。
- `mio`、`syntect`、`tracing-core` 还被第三方 crate 依赖,path 覆盖不到,用户拿到的是 crates.io 版本。其中 `mio` 的修复针对 Windows 系统资源不足时的崩溃。
- 发版只用 `bun run release <版本>`:它检查、打 tag、把 `release` 分支移到该 tag 并推送,再建 GitHub Release。已发布的 tag 不移动。1.0 之前,不兼容的改动升中间一位。
- 用户要求文档始终对应最新 release。官网正式站从 `release` 分支构建,不要手动推这个分支。只改文档也要发一个修订版才会上线。
- 官网里指向本仓库源码的链接用 `release` 分支,不用 `main`。
- 给 AI 用的 skill 在 `skills/brayer`,由发版脚本从官网英文文档生成,用户用 `npx skills` 从 `main` 或 tag 安装。不要手改,也不要在两次发版之间重新生成,否则 `main` 上的 skill 会超前于已发布的版本。
