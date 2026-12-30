# 进度小镇 · VS Code 伴侣扩展

零外部依赖的轻量 VS Code 扩展，支持：
- **自动监听 VS Code Tasks**（`Ctrl + Shift + B`、npm scripts、`tasks.json`）
- **自动捕获终端长耗时命令**（基于 VS Code 1.93+ Terminal Shell Integration，默认超过 **5 秒**才上跑道，自动过滤 `ls`/`git status` 等短命令，并从输出中实时解析 `%` 和 `[12/30]` 进度）
- **自动分类 & 附带项目名**：自动归类为 `编译构建 / 运行测试 / 依赖同步 / 索引检查 / 终端长任务`
- **在线心跳**：打开 VS Code 后，桌面端设置面板会显示 `VS Code · 在线`

## 本地安装方式（10 秒搞定）

将整个 `vscode-extension` 文件夹复制到：
```text
%USERPROFILE%\.vscode\extensions\progress-town-vscode-0.3.0
```
重启 VS Code 即可生效。

## 可选配置（VS Code Settings）

| 配置项 | 默认值 | 说明 |
| :--- | :--- | :--- |
| `progressTown.port` | `47821` | 进度小镇桌面端本地 HTTP 端口 |
| `progressTown.captureTerminal` | `true` | 是否自动捕获终端长耗时命令 |
| `progressTown.minDurationSeconds` | `5` | 终端命令运行超过该秒数后才推送到进度小镇 |
