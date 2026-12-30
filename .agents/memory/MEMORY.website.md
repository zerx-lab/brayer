# 项目记忆:website

<!-- 生成文件,勿手改:node .agents/skills/project-memory/scripts/memory.mjs index。写入协议:.agents/skills/project-memory/SKILL.md -->

官网与文档站的构建和部署。正文在 `.agents/memory/<id>.md`。
类型:decision 取舍理由 · gotcha 非显然坑 · preference 用户偏好/纠正 · reference 仓外资源位置 · context 进行中约束。

## gotcha

- `pages-build-limits` — 官网由 Cloudflare Pages 的 Git 集成构建,配置不在仓库里;每次全量编译 Rust 约 10 分钟,上限 20 分钟
