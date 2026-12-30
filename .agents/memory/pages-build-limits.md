---
area: website
type: gotcha
status: active
summary: 官网由 Cloudflare Pages 的 Git 集成构建,配置不在仓库里;每次全量编译 Rust 约 10 分钟,上限 20 分钟
created: 2026-12-30
verified: 2026-12-30
anchors:
  - website/scripts/pages.ts
  - website/scripts/gallery.ts#gallery_bg.wasm
---
Pages 项目 `brayer`(正式域名 https://brayer.zerx.dev,在 `zerx.dev` zone 里用 CNAME 指向 `brayer.pages.dev`)连接本仓库,`release` 分支发布正式站(见 `one-line-dependency`),`main` 不构建(预览会和正式站排队,拖慢发版),其他分支生成预览。构建命令、输出目录和环境变量存在 Cloudflare 上,用 `cf pages list` 查看,`cf pages edit brayer` 修改。
**Why**:Pages 不缓存 `target/`,每次都要从头编译 gallery,2026-12-30 实测约 10 分钟,超过 20 分钟会被终止;单个文件上限 25 MiB,未压缩的 wasm 约 31 MiB,所以以 gzip 文件发布。
GitHub App「Cloudflare Workers and Pages」只授权了选定的仓库:仓库不在列表里时,推送不触发构建也不报错,手动部署却能成功(公开仓库可以匿名 clone)。
**How to apply**:推送后没有构建,先到 GitHub 的 Settings → Applications 检查该 App 的仓库列表。gallery 依赖明显变多时留意构建时长;接近上限就改为在 GitHub Actions 里构建(可缓存 `target/`)再上传到 Pages。构建日志用 `cf pages deployments history logs get <部署 id> --project-name brayer`。
