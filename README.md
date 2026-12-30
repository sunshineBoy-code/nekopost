# 码猫驿站 (CodeCat Post)

一款专为 **VS Code & IntelliJ IDEA** 打造的轻量化 Windows 16-bit 像素风开发进度伴侣（Tauri v2 + Rust + TypeScript）。

把你日常开发中的 **编译构建、运行测试、依赖同步、项目建索引（Indexing）、终端长耗时命令** 变成乡村梯田驿站里奔跑的小动物信使。

## 核心特性

- **开箱即用 · 单 IDE 即可生效**：打开 VS Code 或 IntelliJ IDEA 任意一个即自动连接；支持零配置捕获常见构建/测试/依赖子进程，软件内提供「一键安装 VS Code 增强扩展」。
- **5 条 IDE 专属赛道 + 双 IDE 同台区分**：编译构建（VS Code 天蓝 `VS` / IDEA 洋红 `IJ`）、运行测试、依赖同步、索引检查、终端长任务。
- **16-bit 像素梯田日夜双场景 & 屋顶花园迷你模式**：全部完成后自动切入星空弯月夜景庆祝，保留至新任务启动或手动关闭；迷你模式精准避开任务栏并记住拖拽位置。
- **今日开发战报 & 全方位提醒**：点击底部奖杯查看今日完成数、成功率、累计耗时与历史记录；支持 8-bit 胜利/失败提示音、Windows 原生 Toast 通知、飞书/钉钉 Webhook 与自动休眠。
- **内置自动更新 & GitHub Actions 自动发版**：推送 `v*` 标签自动编译 Windows 简体中文安装包并发布 GitHub Release。

## 目录结构

- `progress-town/`：Tauri v2 桌面端完整源码
- `progress-town/vscode-extension/`：零依赖 VS Code 伴侣扩展（详见 [vscode-extension/README.md](progress-town/vscode-extension/README.md)）
- `progress-town/idea-plugin/`：IntelliJ IDEA Kotlin 伴侣插件（详见 [idea-plugin/README.md](progress-town/idea-plugin/README.md)）
- `.github/workflows/release.yml`：GitHub Actions 自动构建与发布工作流
- `CHANGELOG.md`：中文版本更新日志

## 本地开发与发布

```bash
cd progress-town
pnpm install
pnpm tauri dev
```

触发云端自动构建发布：

```bash
git tag v0.0.1
git push origin v0.0.1
```
