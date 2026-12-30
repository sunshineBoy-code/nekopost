# 进度小镇 · IntelliJ IDEA 伴侣插件

轻量、零额外运行时依赖的 IntelliJ Platform 插件（支持 IntelliJ IDEA 2023.3 及以上版本），自动监听：

- **建立项目索引（Indexing / Dumb Mode）**：打开大项目建立索引时小熊猫自动开跑，索引就绪立刻冲线提醒
- **编译构建（Build / Compile）**：实时捕获编译阶段、进度与成功/失败状态
- **Maven / Gradle 依赖同步与任务**：自动上报依赖解析、刷新与构建任务
- **单元测试（JUnit / TestNG 等）**：自动捕获测试运行与退出码
- **在线心跳**：打开项目后，桌面端设置面板显示 `IntelliJ IDEA · 在线`

## 编译与安装

在 `progress-town/idea-plugin` 目录下执行（需 JDK 17+ 与 Gradle）：

```bash
gradle buildPlugin
```

编译完成后，在 IntelliJ IDEA 中打开：
`Settings → Plugins → ⚙️ → Install Plugin from Disk...`
选择 `build/distributions/progress-town-idea-0.3.0.zip` 安装并重启即可。

## 自定义端口

默认推送到 `http://127.0.0.1:47821`。如需修改，可在 IDEA 的 `Help → Edit Custom VM Options` 中添加：
```text
-DprogressTown.port=47821
```
