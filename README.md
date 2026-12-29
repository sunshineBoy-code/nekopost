# 进度小镇 (Progress Town)

一款轻量的 Windows 16-bit 像素风跨软件任务进度伴侣（Tauri v2 + Rust + TypeScript）。

把你电脑里正在进行的 **Steam 下载、7-Zip/WinRAR 解压、资源管理器拷贝、MSI 软件安装、VS Code / IntelliJ IDEA 代码编译** 等任务，变成乡村梯田小镇里奔跑的小动物信使。

## 目录结构

- `progress-town/`：Tauri v2 桌面端完整源码（含主界面、右下角迷你模式、Rust 状态引擎与 Windows 采集器）
- `progress-town/vscode-extension/`：零依赖 VS Code 实时编译上报伴侣扩展
- `01-进度小镇-比赛中.png` / `02-进度小镇-迷你模式.png` / `03-进度小镇-任务完成.png`：UI 概念设计图
- `提示词.txt`：UI 概念图生成提示词

## 本地开发与编译

```bash
cd progress-town
pnpm install
pnpm tauri dev
```

打包独立 Release 可执行文件：

```bash
cd progress-town
pnpm tauri build --no-bundle
```
