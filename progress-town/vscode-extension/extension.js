const vscode = require("vscode");
const http = require("http");

function getPort() {
  return vscode.workspace.getConfiguration("progressTown").get("port", 47821);
}

function postTask(payload) {
  const data = Buffer.from(JSON.stringify(payload), "utf8");
  const req = http.request(
    {
      hostname: "127.0.0.1",
      port: getPort(),
      path: "/api/task",
      method: "POST",
      headers: {
        "Content-Type": "application/json; charset=utf-8",
        "Content-Length": data.length,
      },
      timeout: 1500,
    },
    () => {}
  );
  req.on("error", () => {
    // Progress Town desktop app might not be running; ignore silently
  });
  req.write(data);
  req.end();
}

function activate(context) {
  const startDisp = vscode.tasks.onDidStartTask((e) => {
    const task = e.execution.task;
    const id = `vscode:${task.source}:${task.name}`;
    postTask({
      id,
      category: "compile_code",
      sourceApp: "VS Code",
      title: task.name ? `构建 ${task.name}` : "编译代码",
      status: "running",
      progress: null,
    });
  });

  const endDisp = vscode.tasks.onDidEndTaskProcess((e) => {
    const task = e.execution.task;
    const id = `vscode:${task.source}:${task.name}`;
    const ok = e.exitCode === 0;
    postTask({
      id,
      category: "compile_code",
      sourceApp: "VS Code",
      title: task.name ? `构建 ${task.name}` : "编译代码",
      status: ok ? "done" : "failed",
      progress: ok ? 100 : null,
    });
  });

  context.subscriptions.push(startDisp, endDisp);
}

function deactivate() {}

module.exports = { activate, deactivate };
