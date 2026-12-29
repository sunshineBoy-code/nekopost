import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import {
  AppSnapshot,
  CATEGORIES,
  CATEGORY_MAP,
  CompletionAction,
  TaskCompletedEvent,
  TaskItem,
} from "./types";
import {
  FLAG_SVG,
  getBuildingSvg,
  getCategoryIconSvg,
  getRunnerSvg,
} from "./sprites";
import { playVictoryChime } from "./sound";

let currentSnapshot: AppSnapshot | null = null;
let testCounter = 0;
let toastTimer: number | null = null;
let sleepTimer: number | null = null;
let sleepRemaining = 60;

const $ = <T extends HTMLElement>(sel: string) =>
  document.querySelector<T>(sel)!;

function showToast(msg: string, durationMs = 3200) {
  const el = $("#toast-banner");
  el.textContent = msg;
  el.hidden = false;
  if (toastTimer !== null) window.clearTimeout(toastTimer);
  toastTimer = window.setTimeout(() => {
    el.hidden = true;
  }, durationMs);
}

function launchConfetti() {
  const layer = $("#confetti-layer");
  const colors = ["#ff7676", "#ffd866", "#6ee7b7", "#93c5fd", "#c4b5fd", "#f6a64c"];
  for (let i = 0; i < 28; i++) {
    const bit = document.createElement("div");
    bit.className = "confetti-bit";
    bit.style.left = `${10 + Math.random() * 80}%`;
    bit.style.top = `${6 + Math.random() * 24}%`;
    bit.style.background = colors[i % colors.length];
    bit.style.animationDelay = `${Math.random() * 0.25}s`;
    layer.appendChild(bit);
    window.setTimeout(() => bit.remove(), 1900);
  }
}

function cancelSleepCountdown() {
  if (sleepTimer !== null) {
    window.clearInterval(sleepTimer);
    sleepTimer = null;
  }
  $("#sleep-banner").hidden = true;
}

function startSleepCountdown() {
  cancelSleepCountdown();
  sleepRemaining = 60;
  const banner = $("#sleep-banner");
  const text = $("#sleep-text");
  banner.hidden = false;
  text.textContent = `🌙 全部任务已完成，将在 ${sleepRemaining} 秒后自动休眠`;

  sleepTimer = window.setInterval(() => {
    sleepRemaining -= 1;
    if (sleepRemaining <= 0) {
      cancelSleepCountdown();
      invoke("trigger_system_sleep");
    } else {
      text.textContent = `🌙 全部任务已完成，将在 ${sleepRemaining} 秒后自动休眠`;
    }
  }, 1000);
}

function render(snap: AppSnapshot) {
  currentSnapshot = snap;

  const isDemoShowing =
    snap.tasks.length > 0 && snap.tasks.every((t) => t.isDemo);
  $("#demo-badge").hidden = !isDemoShowing;

  const allDone =
    snap.tasks.length > 0 && snap.tasks.every((t) => t.status === "done");
  $("#village").classList.toggle("night", allDone);

  const terracesEl = $("#terraces");
  if (snap.tasks.length === 0) {
    terracesEl.innerHTML = `
      <div class="empty-village">
        <div style="font-size:32px">🌿</div>
        <h3>小镇正在休息中</h3>
        <p>当 Steam 下载、7-Zip 解压、资源管理器拷贝、MSI 安装或 VS Code 编译开始时，小信使会自动出发。</p>
        <button id="btn-empty-demo" class="soft-btn">开启演示赛跑看看效果</button>
      </div>
    `;
    const demoBtn = document.getElementById("btn-empty-demo");
    if (demoBtn) {
      demoBtn.onclick = () => invoke("set_demo_mode", { enabled: true });
    }
  } else {
    terracesEl.innerHTML = snap.tasks.map(renderTerrace).join("");
    terracesEl.querySelectorAll<HTMLButtonElement>(".plaque-remove").forEach((btn) => {
      btn.onclick = () => {
        const id = btn.dataset.removeId;
        if (id) invoke("remove_task", { id });
      };
    });
  }

  $("#stat-cpu").textContent = `CPU ${snap.stats.cpuPercent}%`;
  $("#stat-mem").textContent = `内存 ${snap.stats.memPercent}%`;
  $("#stat-completed").textContent = `今日完成 ${snap.completedToday} 项`;
  $("#app-version").textContent = `v${snap.version}`;

  syncSettingsDrawer(snap);
}

function renderTerrace(task: TaskItem): string {
  const meta = CATEGORY_MAP[task.category];
  const isDone = task.status === "done";
  const isIndeterminate = !isDone && task.progress === null;
  const pct = isDone ? 100 : Math.round(task.progress ?? 0);

  const classes = [
    "terrace",
    isDone ? "done" : "",
    isIndeterminate ? "indeterminate" : "",
  ]
    .filter(Boolean)
    .join(" ");

  const valueHtml = isDone
    ? `<div class="plaque-value done-text">✓ 已完成</div>`
    : isIndeterminate
    ? `<div class="plaque-value done-text">${meta.indeterminateText}</div>`
    : `<div class="plaque-value">${pct}%</div>`;

  const sourceLine =
    task.category === "compile_code" || !task.isDemo
      ? `<div class="plaque-source">${task.sourceApp}</div>`
      : "";

  const removeBtn = !task.isDemo
    ? `<button class="plaque-remove" data-remove-id="${task.id}" title="移除此任务">×</button>`
    : "";

  return `
    <div class="${classes}" style="--ink:${meta.color};--ink-light:${meta.colorLight};--soft:${meta.softBg};--p:${pct}%">
      <div class="plaque">
        ${removeBtn}
        <div class="plaque-icon">${getCategoryIconSvg(task.category, meta.color)}</div>
        <div class="plaque-text">
          <div class="plaque-title" title="${task.title}">${task.title}</div>
          ${valueHtml}
          ${sourceLine}
        </div>
      </div>

      <div class="track-area">
        <div class="track-road">
          <div class="track-ribbon"></div>
        </div>
        <div class="runner-wrap">
          <div class="dust"></div>
          <div class="runner-sprite">${getRunnerSvg(task.category, isDone)}</div>
        </div>
        <div class="finish-flag">${FLAG_SVG}</div>
      </div>

      <div class="building-slot" title="${meta.destinationName}">
        <div class="building-sprite">${getBuildingSvg(task.category, isDone)}</div>
      </div>
    </div>
  `;
}

function syncSettingsDrawer(snap: AppSnapshot) {
  $<HTMLInputElement>("#toggle-demo").checked = snap.settings.demoMode;
  $<HTMLInputElement>("#toggle-sound").checked = snap.settings.soundEnabled;
  $<HTMLInputElement>("#toggle-autostart").checked = snap.settings.autoStart;

  const actionSelect = $<HTMLSelectElement>("#select-action");
  actionSelect.value = snap.settings.completionAction;
  $("#webhook-row").hidden = snap.settings.completionAction !== "webhook";

  const webhookInput = $<HTMLInputElement>("#input-webhook");
  if (document.activeElement !== webhookInput) {
    webhookInput.value = snap.settings.webhookUrl || "";
  }

  const doneBtn = $("#btn-demo-done");
  doneBtn.textContent = snap.settings.demoAllDone
    ? "恢复白天赛跑"
    : "模拟全部完成（夜景）";

  $("#api-endpoint").textContent = `POST http://127.0.0.1:${snap.apiPort}/api/task`;

  const catContainer = $("#category-switches");
  catContainer.innerHTML = CATEGORIES.map((c) => {
    const checked = snap.settings.enabledCategories[c.key] !== false;
    return `
      <label class="switch-item" style="--soft:${c.softBg}">
        <div class="switch-avatar">${getRunnerSvg(c.key, false)}</div>
        <div class="switch-info">
          <strong>${c.label}</strong>
          <small>${c.runnerName} → ${c.destinationName}</small>
        </div>
        <input type="checkbox" role="switch" data-cat="${c.key}" ${checked ? "checked" : ""} />
      </label>
    `;
  }).join("");

  catContainer.querySelectorAll<HTMLInputElement>("input[data-cat]").forEach((el) => {
    el.onchange = () => {
      if (!currentSnapshot) return;
      const next = structuredClone(currentSnapshot.settings);
      next.enabledCategories[el.dataset.cat!] = el.checked;
      invoke("update_settings", { settings: next });
    };
  });

  const ideContainer = $("#ide-switches");
  const ides = ["VS Code", "IntelliJ IDEA"];
  ideContainer.innerHTML = ides
    .map((name) => {
      const checked = snap.settings.enabledIdes[name] !== false;
      return `
        <label class="ide-item">
          <span>${name}</span>
          <input type="checkbox" role="switch" data-ide="${name}" ${checked ? "checked" : ""} />
        </label>
      `;
    })
    .join("");

  ideContainer.querySelectorAll<HTMLInputElement>("input[data-ide]").forEach((el) => {
    el.onchange = () => {
      if (!currentSnapshot) return;
      const next = structuredClone(currentSnapshot.settings);
      next.enabledIdes[el.dataset.ide!] = el.checked;
      invoke("update_settings", { settings: next });
    };
  });
}

function toggleDrawer(open: boolean) {
  $("#settings-drawer").classList.toggle("open", open);
  $("#settings-drawer").setAttribute("aria-hidden", String(!open));
  $("#drawer-backdrop").hidden = !open;
}

async function init() {
  $("#app-logo").innerHTML = getRunnerSvg("download_game", false);

  // Power-saving: pause CSS animations when window is hidden/minimized
  document.addEventListener("visibilitychange", () => {
    $("#village").classList.toggle("paused", document.hidden);
  });

  // Window controls
  $("#btn-mini").onclick = () => invoke("switch_to_mini");
  $("#btn-min").onclick = () => invoke("minimize_main");
  $("#btn-max").onclick = () => invoke("toggle_maximize_main");
  $("#btn-close").onclick = () => invoke("hide_to_tray");

  // Drawer controls
  $("#btn-settings").onclick = () => toggleDrawer(true);
  $("#btn-close-drawer").onclick = () => toggleDrawer(false);
  $("#drawer-backdrop").onclick = () => toggleDrawer(false);
  $("#btn-cancel-sleep").onclick = () => {
    cancelSleepCountdown();
    showToast("已取消自动休眠");
  };

  $("#toggle-demo").onchange = (e) => {
    invoke("set_demo_mode", { enabled: (e.target as HTMLInputElement).checked });
  };

  $("#toggle-sound").onchange = (e) => {
    if (!currentSnapshot) return;
    const next = structuredClone(currentSnapshot.settings);
    next.soundEnabled = (e.target as HTMLInputElement).checked;
    invoke("update_settings", { settings: next });
    if (next.soundEnabled) playVictoryChime(false);
  };

  $("#toggle-autostart").onchange = (e) => {
    if (!currentSnapshot) return;
    const next = structuredClone(currentSnapshot.settings);
    next.autoStart = (e.target as HTMLInputElement).checked;
    invoke("update_settings", { settings: next });
    showToast(next.autoStart ? "已开启随 Windows 启动" : "已关闭开机自启");
  };

  $("#select-action").onchange = (e) => {
    if (!currentSnapshot) return;
    const next = structuredClone(currentSnapshot.settings);
    next.completionAction = (e.target as HTMLSelectElement).value as CompletionAction;
    invoke("update_settings", { settings: next });
  };

  $("#input-webhook").onchange = (e) => {
    if (!currentSnapshot) return;
    const next = structuredClone(currentSnapshot.settings);
    next.webhookUrl = (e.target as HTMLInputElement).value.trim();
    invoke("update_settings", { settings: next });
  };

  $("#btn-test-webhook").onclick = async () => {
    const url = $<HTMLInputElement>("#input-webhook").value.trim();
    try {
      const msg = await invoke<string>("test_webhook", { url });
      showToast(`✅ ${msg}`);
    } catch (err) {
      showToast(`⚠️ ${String(err)}`);
    }
  };

  $("#btn-demo-done").onclick = () => {
    if (!currentSnapshot) return;
    const nextDone = !currentSnapshot.settings.demoAllDone;
    invoke("set_demo_all_done", { allDone: nextDone });
    if (nextDone) {
      launchConfetti();
      if (currentSnapshot.settings.soundEnabled) playVictoryChime(true);
    }
  };

  $("#btn-clear-done").onclick = () => {
    cancelSleepCountdown();
    invoke("clear_completed_tasks");
    showToast("已清除已完成任务");
  };

  $("#btn-push-test").onclick = async () => {
    testCounter += 1;
    const id = `test:compile:${testCounter}`;
    await invoke("upsert_task", {
      task: {
        id,
        category: "compile_code",
        sourceApp: "IntelliJ IDEA",
        title: "编译代码",
        status: "running",
        progress: 35,
      },
    });
    setTimeout(() => {
      invoke("upsert_task", {
        task: {
          id,
          category: "compile_code",
          sourceApp: "IntelliJ IDEA",
          title: "编译代码",
          status: "running",
          progress: 78,
        },
      });
    }, 1500);
    setTimeout(() => {
      invoke("upsert_task", {
        task: {
          id,
          category: "compile_code",
          sourceApp: "IntelliJ IDEA",
          title: "编译代码",
          status: "done",
          progress: 100,
        },
      });
    }, 3000);
  };

  $("#btn-all-on").onclick = () => {
    if (!currentSnapshot) return;
    const next = structuredClone(currentSnapshot.settings);
    for (const c of CATEGORIES) next.enabledCategories[c.key] = true;
    invoke("update_settings", { settings: next });
  };

  $("#btn-all-off").onclick = () => {
    if (!currentSnapshot) return;
    const next = structuredClone(currentSnapshot.settings);
    for (const c of CATEGORIES) next.enabledCategories[c.key] = false;
    invoke("update_settings", { settings: next });
  };

  // Subscribe to backend state & completion events
  await listen<AppSnapshot>("state-updated", (event) => {
    render(event.payload);
  });

  await listen<TaskCompletedEvent>("task-completed", (event) => {
    const ev = event.payload;
    launchConfetti();
    if (currentSnapshot?.settings.soundEnabled) {
      playVictoryChime(ev.allDone);
    }
    if (ev.action !== "none") {
      showToast(`🎉 ${ev.title}（${ev.sourceApp}）已抵达终点！`, 4200);
    }
    if (ev.action === "sleep_after_countdown" && ev.allDone) {
      startSleepCountdown();
    }
  });

  const initial = await invoke<AppSnapshot>("get_snapshot");
  render(initial);
}

init();
