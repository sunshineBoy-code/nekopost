const vscode = require("vscode");
const http = require("http");

const IGNORED_CMD_PREFIXES = [
  "cd",
  "ls",
  "dir",
  "cls",
  "clear",
  "pwd",
  "echo",
  "cat",
  "type",
  "code",
  "git status",
  "git diff",
  "git log",
  "git branch",
];

// Strip ANSI escape sequences from terminal output
const ANSI_REGEX = /\x1B(?:[@-Z\\-_]|\[[0-?]*[ -/]*[@-~])/g;

function getConfig() {
  const cfg = vscode.workspace.getConfiguration("progressTown");
  return {
    port: cfg.get("port", 47821),
    captureTerminal: cfg.get("captureTerminal", true),
    minDurationSeconds: Math.max(0, cfg.get("minDurationSeconds", 2)),
  };
}

function getProjectName() {
  if (vscode.workspace.name) return vscode.workspace.name;
  const folders = vscode.workspace.workspaceFolders;
  if (folders && folders.length > 0) return folders[0].name;
  return undefined;
}

function postJson(path, payload) {
  const { port } = getConfig();
  const data = Buffer.from(JSON.stringify(payload), "utf8");
  const req = http.request(
    {
      hostname: "127.0.0.1",
      port,
      path,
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

function classifyCategory(text) {
  const lower = (text || "").toLowerCase();
  if (/\b(test|pytest|vitest|jest|mocha|playwright|cypress|junit)\b/.test(lower)) {
    return "test";
  }
  if (/\b(install|sync|restore|fetch|upgrade|update|yarn|pnpm\s+i|npm\s+i|pip\s+install|uv\s+sync)\b/.test(lower)) {
    return "deps";
  }
  if (/\b(index|eslint|lint|clippy|typecheck|check|analyze|inspect)\b/.test(lower)) {
    return "index";
  }
  if (/\b(build|compile|package|bundle|tsc|vite|webpack|rollup|esbuild|cargo|mvn|gradle|make|cmake|dotnet)\b/.test(lower)) {
    return "build";
  }
  return "run";
}

const DEV_READY_REGEX =
  /(build complete|compiled successfully|ready in\s+\d|built in\s+\d|watching for file changes|watching for changes|local:\s*https?:|listening on|done\s+build|编译成功|构建完成|开发服务器已启动)/i;

function isDevWatchCommand(cmdLine) {
  const lower = (cmdLine || "").toLowerCase();
  return /(?:^|\s|[:_-])(dev|serve|watch)(?:$|\s|[:_-])/.test(lower);
}

function shouldIgnoreCommand(cmdLine) {
  const trimmed = (cmdLine || "").trim().toLowerCase();
  if (!trimmed) return true;
  return IGNORED_CMD_PREFIXES.some(
    (prefix) => trimmed === prefix || trimmed.startsWith(prefix + " ")
  );
}

function shortenTitle(cmdLine, category) {
  const trimmed = (cmdLine || "").trim().replace(/\s+/g, " ");
  if (!trimmed) {
    const fallback = {
      build: "编译构建",
      test: "运行测试",
      deps: "依赖同步",
      index: "代码检查",
      run: "终端任务",
    };
    return fallback[category] || "终端任务";
  }
  return trimmed.length > 36 ? trimmed.slice(0, 35) + "…" : trimmed;
}

function extractProgress(cleanText) {
  // 1. Explicit percentage (e.g. 68%, 42.5%)
  const pctMatches = [...cleanText.matchAll(/(\d{1,3}(?:\.\d+)?)\s*%/g)];
  if (pctMatches.length > 0) {
    const val = parseFloat(pctMatches[pctMatches.length - 1][1]);
    if (val >= 0 && val <= 100) {
      return Math.min(99.9, val);
    }
  }
  // 2. Fraction step indicator (e.g. [12/30] or Step 3/8)
  const fracMatch = cleanText.match(/(?:\[|\bstep\s+)(\d{1,4})\s*\/\s*(\d{1,4})/i);
  if (fracMatch) {
    const cur = parseInt(fracMatch[1], 10);
    const total = parseInt(fracMatch[2], 10);
    if (total > 1 && cur >= 0 && cur <= total) {
      return Math.min(99.9, (cur / total) * 100);
    }
  }
  return null;
}

function extractLastLine(cleanText) {
  const lines = cleanText
    .split(/[\r\n]+/)
    .map((l) => l.trim())
    .filter((l) => l.length > 0);
  if (lines.length === 0) return null;
  const last = lines[lines.length - 1];
  return last.length > 72 ? last.slice(0, 71) + "…" : last;
}

function sendHeartbeat() {
  postJson("/api/heartbeat", {
    sourceApp: "VS Code",
    project: getProjectName() || null,
  });
}

function activate(context) {
  let seq = 0;
  const activeExecutions = new Map();

  // Periodic heartbeat so desktop app displays VS Code online status
  sendHeartbeat();
  const hbTimer = setInterval(sendHeartbeat, 30000);
  context.subscriptions.push({ dispose: () => clearInterval(hbTimer) });

  // 1. VS Code Tasks (Ctrl+Shift+B, tasks.json, npm scripts)
  const startTaskDisp = vscode.tasks.onDidStartTask((e) => {
    const task = e.execution.task;
    const label = task.name || "编译构建";
    const category = classifyCategory(`${task.source || ""} ${label}`);
    const id = `vscode:task:${task.source}:${label}`;
    postJson("/api/task", {
      id,
      category,
      sourceApp: "VS Code",
      project: getProjectName() || null,
      title: label,
      detail: task.source ? `Task · ${task.source}` : null,
      status: "running",
      progress: null,
      startedAt: Math.floor(Date.now() / 1000),
    });
  });

  const endTaskDisp = vscode.tasks.onDidEndTaskProcess((e) => {
    const task = e.execution.task;
    const label = task.name || "编译构建";
    const category = classifyCategory(`${task.source || ""} ${label}`);
    const id = `vscode:task:${task.source}:${label}`;
    const ok = e.exitCode === 0;
    postJson("/api/task", {
      id,
      category,
      sourceApp: "VS Code",
      project: getProjectName() || null,
      title: label,
      detail: ok ? "任务已完成" : `退出码 ${e.exitCode}`,
      status: ok ? "done" : "failed",
      progress: ok ? 100 : null,
    });
  });

  context.subscriptions.push(startTaskDisp, endTaskDisp);

  // 2. Terminal Shell Integration (VS Code 1.93+)
  if (typeof vscode.window.onDidStartTerminalShellExecution === "function") {
    const startTermDisp = vscode.window.onDidStartTerminalShellExecution((e) => {
      const cfg = getConfig();
      if (!cfg.captureTerminal) return;

      const cmdLine = e.execution.commandLine?.value || "";
      if (shouldIgnoreCommand(cmdLine)) return;

      seq += 1;
      const id = `vscode:term:${seq}`;
      const category = classifyCategory(cmdLine);
      const title = shortenTitle(cmdLine, category);
      const startedAt = Math.floor(Date.now() / 1000);
      const project = getProjectName() || null;

      const tracker = {
        id,
        category,
        title,
        project,
        startedAt,
        isDevWatch: isDevWatchCommand(cmdLine),
        devCompleted: false,
        tailBuffer: "",
        reported: false,
        progress: null,
        detail: cmdLine.length > 72 ? cmdLine.slice(0, 71) + "…" : cmdLine,
        lastPushAt: 0,
        timer: null,
      };

      const pushState = (status = "running", overrideDetail = null) => {
        tracker.reported = true;
        tracker.lastPushAt = Date.now();
        postJson("/api/task", {
          id: tracker.id,
          category: tracker.category,
          sourceApp: "VS Code",
          project: tracker.project,
          title: tracker.title,
          detail: overrideDetail ?? tracker.detail,
          status,
          progress: status === "done" ? 100 : tracker.progress,
          startedAt: tracker.startedAt,
        });
      };

      tracker.pushState = pushState;
      const delayMs = cfg.minDurationSeconds * 1000;
      if (delayMs === 0) {
        pushState("running");
      } else {
        tracker.timer = setTimeout(() => {
          tracker.timer = null;
          if (activeExecutions.has(e.execution)) {
            pushState("running");
          }
        }, delayMs);
      }

      activeExecutions.set(e.execution, tracker);

      // Stream command output to parse percentage & latest detail line
      if (typeof e.execution.read === "function") {
        (async () => {
          try {
            for await (const chunk of e.execution.read()) {
              if (!activeExecutions.has(e.execution)) break;
              if (tracker.devCompleted) continue;
              const clean = String(chunk).replace(ANSI_REGEX, "");
              tracker.tailBuffer = (tracker.tailBuffer + clean).slice(-400);
              const pct = extractProgress(clean);
              if (pct !== null) tracker.progress = pct;
              const line = extractLastLine(clean);
              if (line) tracker.detail = line;

              // For dev/serve/watch commands, mark done as soon as initial compile/ready signal appears
              if (tracker.isDevWatch && DEV_READY_REGEX.test(tracker.tailBuffer)) {
                tracker.devCompleted = true;
                if (tracker.timer) {
                  clearTimeout(tracker.timer);
                  tracker.timer = null;
                }
                if (tracker.reported) {
                  pushState("done", tracker.detail || "开发服务已就绪");
                }
                continue;
              }

              if (tracker.reported && Date.now() - tracker.lastPushAt >= 800) {
                pushState("running");
              }
            }
          } catch {
            // Stream closed or unsupported shell
          }
        })();
      }
    });

    const endTermDisp = vscode.window.onDidEndTerminalShellExecution((e) => {
      const tracker = activeExecutions.get(e.execution);
      if (!tracker) return;
      activeExecutions.delete(e.execution);

      if (tracker.timer) {
        clearTimeout(tracker.timer);
        tracker.timer = null;
      }

      if (!tracker.reported || tracker.devCompleted) return;

      const ok = e.exitCode === 0 || e.exitCode === undefined;
      const detail = ok
        ? "命令执行完成"
        : tracker.detail
        ? `exit ${e.exitCode} · ${tracker.detail}`
        : `退出码 ${e.exitCode}`;
      tracker.pushState(ok ? "done" : "failed", detail);
    });

    context.subscriptions.push(startTermDisp, endTermDisp);
  }
}

function deactivate() {}

module.exports = { activate, deactivate };
