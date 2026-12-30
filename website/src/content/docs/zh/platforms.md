---
title: 各平台构建
description: 用同一套 Rust 代码构建 macOS、Windows、Linux、Web、iOS 和 Android 应用，包括命令、所需工具和各平台使用的图形 API。
order: 5
---

Gallery 在所有平台上用的是同一套代码。它的构建脚本 `tools/gallery.ts` 可以作为打包自己应用的参考。

## 桌面

在 macOS、Windows 和 Linux 上直接用 Cargo 构建：

```sh
cargo run -p gallery
cargo build -p gallery --release
```

## Web、iOS 和 Android

这几个平台的构建脚本用 [Bun](https://bun.sh) 运行。先执行一次 `bun install`，然后：

```sh
bun run gallery web --run
bun run gallery ios --run
bun run gallery android --run
```

| 目标 | 需要 | `--run` 的作用 |
| --- | --- | --- |
| Web | 支持 WebGPU 的浏览器 | 启动本地服务 |
| iOS | Xcode | 安装到 iPhone 模拟器 |
| Android | Android SDK 和 NDK、JDK、Python 3.11 或更新版本，并设置 `ANDROID_HOME` | 安装到已连接的设备或模拟器 |

不加 `--run` 时只构建，产物在 `target/gallery`。加上 `--release` 生成优化后的版本；Web 版始终是优化构建。

## 图形 API

渲染器直接使用各系统的图形 API：

| 平台 | 图形 API |
| --- | --- |
| macOS、iOS | Metal |
| Windows | Direct3D 11，不可用时改用 Vulkan 或 OpenGL |
| Linux、Android | Vulkan 或 OpenGL，按 GPU 的实际表现选择 |
| Web | WebGPU |

## Web 版注意事项

- 浏览器只在 HTTPS 和 `localhost` 下提供 WebGPU。
- 应用画在 `<canvas>` 里，搜索引擎读不到其中的内容。需要被搜索到的文字，请写在外面的普通 HTML 里。
- WebAssembly 文件较大，应当压缩传输，并在需要时再加载，不要随页面一起加载。

## 适配窄屏

手机上显示的是同一个界面，只是尺寸不同。可以用 `@media (max-width: …)` 适配，Gallery 的侧边栏就是这样做的。在桌面上用脚本设置窗口大小就能检查效果：

```txt
size 390 844
wait 300
shot phone
```
