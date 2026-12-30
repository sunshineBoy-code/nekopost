<div align="center">
  <img src="docs/assets/码猫驿站-LOGO.png" width="108" height="108" alt="码猫驿站 LOGO" />
  <h1>码猫驿站 (NekoPost)</h1>
  <p>专为 <strong>VS Code &amp; IntelliJ IDEA</strong> 打造的 Windows 16-bit 像素风开发进度伴侣</p>

  <p>
    <img src="https://img.shields.io/badge/version-v0.0.1-23825c?style=flat-square" alt="Version" />
    <img src="https://img.shields.io/badge/platform-Windows-2b8ae2?style=flat-square" alt="Platform" />
    <img src="https://img.shields.io/badge/Tauri-v2%20%2B%20Rust-d63f6e?style=flat-square" alt="Tauri v2" />
    <img src="https://img.shields.io/badge/license-MIT-c59310?style=flat-square" alt="License" />
  </p>
</div>

---

把你日常开发中的 **编译构建、运行测试、依赖同步、项目建索引（Indexing）、终端长耗时命令**，变成乡村梯田驿站里奔跑的小动物信使。

## 界面预览

| 主界面 · 赛跑中 | 双 IDE 同台构建竞速 |
| :---: | :---: |
| ![比赛中](docs/assets/01-IDE版-比赛中.png) | ![双IDE同时构建](docs/assets/04-IDE版-双IDE同时构建.png) |

| 右下角 · 屋顶花园迷你模式 | 全部完成 · 星空夜景庆祝 |
| :---: | :---: |
| ![迷你模式](docs/assets/02-IDE版-迷你模式.png) | ![任务完成](docs/assets/03-IDE版-任务完成.png) |

## 核心特性

- **开箱即用 · 单 IDE 即刻生效**：打开 VS Code 或 IntelliJ IDEA 任意一个即自动连接，零配置捕获常见构建/测试/依赖子进程；设置内提供 **「一键安装 VS Code 增强扩展」**。
- **5 条 IDE 专属赛道 + 双 IDE 视觉区分**：编译构建（VS Code 天蓝 `VS` / IDEA 洋红 `IJ`）、运行测试、依赖同步、索引检查、终端长任务，双 IDE 同台构建一目了然。
- **16-bit 像素梯田日夜双场景**：全部完成后自动切入星空弯月夜景并保留庆祝画面，直到发起新任务或手动关闭。
- **屋顶花园迷你模式**：自带像素小树/风车屋顶花园，通过 Win32 `SPI_GETWORKAREA` 精准避开任务栏并记住拖拽位置。
- **今日开发战报 & 全方位提醒**：点击底部「🏆 今日完成」查看今日统计与耗时记录；支持 8-bit 胜利/失败提示音、Windows 原生 Toast 通知、飞书/钉钉 Webhook 与自动休眠。
- **内置自动更新 & 自动发版**：支持启动自动检查更新、软件内查看中文 [CHANGELOG.md](CHANGELOG.md)，并通过 GitHub Actions 在推送 `v*` 标签时自动构建发布安装包。

## 目录结构

```text
nekopost/
├── .github/
│   ├── ISSUE_TEMPLATE/         # 中文 Bug 反馈与功能建议模板
│   └── workflows/release.yml   # Windows 自动构建与 Release 发布流水线
├── docs/
│   ├── assets/                 # LOGO 与 v0.0.1 预览图
│   └── archive/                # 早期概念设计图与提示词归档
├── progress-town/              # Tauri v2 桌面端源码
│   ├── src/                    # TypeScript + CSS 前端（主界面与迷你模式）
│   ├── src-tauri/              # Rust 状态引擎、零配置进程检测、自动更新
│   ├── vscode-extension/       # 零依赖 VS Code 伴侣扩展（已内嵌支持一键安装）
│   └── idea-plugin/            # IntelliJ IDEA Kotlin 伴侣插件
├── CHANGELOG.md                # 中文更新日志
├── LICENSE                     # MIT 开源协议
└── README.md
```

## 快速开始

### 直接使用
前往 [Releases](https://github.com/sunshineBoy-code/nekopost/releases) 下载最新版的 **`码猫驿站_*_x64-setup.exe`** 安装包或免安装绿色版 **`码猫驿站.exe`** 即可使用。

### 本地开发

```bash
cd progress-town
pnpm install
pnpm tauri dev
```

### 发布新版本

1. 更新版本号与中文 [CHANGELOG.md](CHANGELOG.md)；
2. 推送版本标签，GitHub Actions 将自动编译并创建 Release：

```bash
git tag v0.0.2
git push origin v0.0.2
```

## 开源协议

本项目基于 [MIT License](LICENSE) 开源。
