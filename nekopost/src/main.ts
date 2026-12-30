import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import {
  AppSnapshot,
  CATEGORIES,
  CATEGORY_MAP,
  CompletionAction,
  DEFAULT_CATEGORY_RUNNER,
  RUNNER_OPTIONS,
  TaskCompletedEvent,
  TaskItem,
  UpdateInfo,
  UpdateProgressEvent,
  calcIndeterminatePct,
  escapeHtml,
  formatElapsed,
  getMilestoneBadge,
  getTaskAccent,
} from "./types";
import {
  FLAG_SVG,
  getBuildingSvg,
  getCategoryIconSvg,
  getRunnerSvg,
} from "./sprites";
import { playFailureTone, playVictoryChime } from "./sound";

let currentSnapshot: AppSnapshot | null = null;
let toastTimer: number | null = null;
let sleepTimer: number | null = null;
let sleepRemaining = 60;
let settingsListsInitialized = false;
let pendingDownloadUrl: string | null = null;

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

  const allDone =
    snap.tasks.length > 0 && snap.tasks.every((t) => t.status === "done");
  $("#village").classList.toggle("night", allDone);

  if (sleepTimer !== null && !allDone) {
    cancelSleepCountdown();
    showToast("检测到新任务，已自动取消休眠");
  }

  const terracesEl = $("#terraces");
  terracesEl.classList.toggle("is-empty", snap.tasks.length === 0);

  if (snap.tasks.length === 0) {
    const connectedMap = new Map(
      (snap.connectedIdes || []).map((c) => [c.name, c])
    );
    const vsInfo = connectedMap.get("VS Code");

    if (!terracesEl.querySelector(".empty-village")) {
      terracesEl.innerHTML = `
        <div class="empty-village">
          <div id="standby-icon" style="font-size:30px">🏡</div>
          <h3 id="standby-title">码猫驿站已就绪 · 等待 VS Code 启动</h3>
          <p id="standby-desc">打开 VS Code 即可自动连接，开始编译、测试或依赖同步时信使会自动出发。</p>
          <div id="standby-ides" class="standby-ides"></div>
          <div class="standby-actions">
            <button id="btn-empty-settings" class="primary-btn">插件增强与设置</button>
          </div>
        </div>
      `;
      const setBtn = document.getElementById("btn-empty-settings");
      if (setBtn) {
        setBtn.onclick = () => toggleDrawer(true);
      }
    }

    const titleEl = document.getElementById("standby-title");
    const descEl = document.getElementById("standby-desc");
    const idesEl = document.getElementById("standby-ides");
    if (titleEl && descEl && idesEl) {
      if (vsInfo) {
        const proj =
          vsInfo.projects.length > 0 ? ` · ${vsInfo.projects.length} 项目` : "";
        titleEl.textContent = "已连接 VS Code · 随时待命";
        descEl.textContent =
          "监听已生效！现在运行编译构建、单元测试、依赖同步或终端长命令，小信使会自动出发奔跑。";
        idesEl.innerHTML = `<span class="standby-pill online">● VS Code 在线${escapeHtml(proj)}</span>`;
      } else {
        titleEl.textContent = "码猫驿站已就绪 · 等待 VS Code 启动";
        descEl.textContent =
          "打开 VS Code 即可自动连接并实时捕获构建与终端任务。";
        idesEl.innerHTML = `<span class="standby-pill">○ 打开 VS Code 自动生效</span>`;
      }
    }
  } else {
    const emptyEl = terracesEl.querySelector(".empty-village");
    if (emptyEl) emptyEl.remove();

    const existingMap = new Map<string, HTMLElement>();
    terracesEl
      .querySelectorAll<HTMLElement>(".terrace[data-task-id]")
      .forEach((el) => {
        existingMap.set(el.dataset.taskId!, el);
      });

    const nextIds = new Set(snap.tasks.map((t) => t.id));
    for (const [id, el] of existingMap) {
      if (!nextIds.has(id)) {
        el.remove();
        existingMap.delete(id);
      }
    }

    snap.tasks.forEach((task, idx) => {
      let el = existingMap.get(task.id);
      if (!el) {
        el = createTerraceElement(task);
      }
      updateTerraceElement(el, task);
      const currentAtIdx = terracesEl.children[idx];
      if (currentAtIdx !== el) {
        terracesEl.insertBefore(el, currentAtIdx || null);
      }
    });
  }

  $("#stat-cpu").textContent = `CPU ${snap.stats.cpuPercent}%`;
  $("#stat-mem").textContent = `内存 ${snap.stats.memPercent}%`;
  const milestone = getMilestoneBadge(snap.completedToday);
  $("#stat-completed").textContent = milestone
    ? `今日完成 ${snap.completedToday} 项 · ${milestone}`
    : `今日完成 ${snap.completedToday} 项`;
  $("#app-version").textContent = `v${snap.version}`;

  syncSettingsDrawer(snap);
}

function createTerraceElement(task: TaskItem): HTMLElement {
  const el = document.createElement("div");
  el.className = "terrace";
  el.dataset.taskId = task.id;
  el.innerHTML = `
    <div class="plaque">
      <button class="plaque-remove" title="移除此任务" hidden>×</button>
      <div class="plaque-icon"></div>
      <div class="plaque-text">
        <div class="plaque-title"></div>
        <div class="plaque-value-row">
          <span class="plaque-value"></span>
          <span class="plaque-elapsed" hidden></span>
        </div>
        <div class="plaque-source-row">
          <span class="ide-badge" hidden></span>
          <span class="plaque-source"></span>
        </div>
        <div class="plaque-detail" hidden></div>
      </div>
    </div>

    <div class="track-area">
      <div class="track-road">
        <div class="track-ribbon"></div>
      </div>
      <div class="runner-wrap">
        <div class="dust"></div>
        <div class="runner-sprite"></div>
      </div>
      <div class="finish-flag">${FLAG_SVG}</div>
    </div>

    <div class="building-slot">
      <div class="building-sprite"></div>
    </div>
  `;

  const removeBtn = el.querySelector<HTMLButtonElement>(".plaque-remove")!;
  removeBtn.onclick = (e) => {
    e.stopPropagation();
    const id = el.dataset.taskId;
    if (id) invoke("remove_task", { id });
  };

  // Click icon or title to jump back to VS Code window
  const focusTrigger = () => {
    invoke<boolean>("focus_vscode_window").then((ok) => {
      if (!ok) showToast("未找到打开的 VS Code 窗口");
    });
  };
  el.querySelector<HTMLElement>(".plaque-icon")!.onclick = focusTrigger;
  el.querySelector<HTMLElement>(".plaque-title")!.onclick = focusTrigger;

  // Click detail/error summary to copy to clipboard
  const detailEl = el.querySelector<HTMLElement>(".plaque-detail")!;
  detailEl.onclick = async (e) => {
    e.stopPropagation();
    const txt = detailEl.textContent?.trim();
    if (!txt) return;
    try {
      await navigator.clipboard.writeText(txt);
      showToast(`已复制：${txt.slice(0, 42)}`);
    } catch {
      showToast(txt);
    }
  };
  return el;
}

function updateTerraceElement(el: HTMLElement, task: TaskItem) {
  const meta = CATEGORY_MAP[task.category] ?? CATEGORY_MAP.build;
  const accent = getTaskAccent(task.category, task.sourceApp);
  const isDone = task.status === "done";
  const isFailed = task.status === "failed";
  const isIndeterminate = !isDone && !isFailed && task.progress === null;
  const pct = isDone
    ? 100
    : isIndeterminate
    ? calcIndeterminatePct(task.startedAt)
    : Math.round(task.progress ?? 0);

  el.classList.toggle("done", isDone);
  el.classList.toggle("failed", isFailed);
  el.classList.toggle("indeterminate", isIndeterminate);

  el.style.setProperty("--ink", accent.color);
  el.style.setProperty("--ink-light", accent.colorLight);
  el.style.setProperty("--soft", accent.softBg);
  el.style.setProperty("--p", `${pct}%`);

  el.dataset.startedAt = String(task.startedAt);
  el.dataset.status = task.status;
  el.dataset.indeterminate = isIndeterminate ? "1" : "0";

  const removeBtn = el.querySelector<HTMLButtonElement>(".plaque-remove")!;
  removeBtn.hidden = Boolean(task.isDemo);

  const titleEl = el.querySelector<HTMLElement>(".plaque-title")!;
  if (titleEl.textContent !== task.title) {
    titleEl.textContent = task.title;
    titleEl.title = task.title;
  }

  const elapsed = formatElapsed(task.startedAt);
  const valueEl = el.querySelector<HTMLElement>(".plaque-value")!;
  const elapsedEl = el.querySelector<HTMLElement>(".plaque-elapsed")!;

  if (isDone) {
    valueEl.textContent = "✓ 已完成";
    elapsedEl.hidden = true;
  } else if (isFailed) {
    valueEl.textContent = "✕ 失败";
    elapsedEl.hidden = true;
  } else if (isIndeterminate) {
    valueEl.textContent = elapsed;
    elapsedEl.hidden = true;
  } else {
    valueEl.textContent = `${pct}%`;
    elapsedEl.textContent = elapsed;
    elapsedEl.hidden = false;
  }
  valueEl.classList.toggle("done-text", isDone);
  valueEl.classList.toggle("failed-text", isFailed);
  valueEl.classList.toggle("timer-text", isIndeterminate);

  const badgeEl = el.querySelector<HTMLElement>(".ide-badge")!;
  if (task.sourceApp === "VS Code") {
    badgeEl.hidden = false;
    badgeEl.textContent = "VS";
    badgeEl.className = "ide-badge vs";
  } else if (task.sourceApp === "IntelliJ IDEA") {
    badgeEl.hidden = false;
    badgeEl.textContent = "IJ";
    badgeEl.className = "ide-badge ij";
  } else {
    badgeEl.hidden = true;
  }

  const sourceEl = el.querySelector<HTMLElement>(".plaque-source")!;
  const sourceText = task.project
    ? task.project
    : task.sourceApp;
  if (sourceEl.textContent !== sourceText) {
    sourceEl.textContent = sourceText;
    sourceEl.title = `${task.sourceApp}${task.project ? ` · ${task.project}` : ""}`;
  }

  const detailEl = el.querySelector<HTMLElement>(".plaque-detail")!;
  const detailText = task.detail?.trim() || "";
  detailEl.hidden = !detailText;
  if (detailText && detailEl.textContent !== detailText) {
    detailEl.textContent = detailText;
    detailEl.title = detailText;
  }

  const buildingSlot = el.querySelector<HTMLElement>(".building-slot")!;
  buildingSlot.title = meta.destinationName;

  const runnerOverride =
    currentSnapshot?.settings.categoryRunners?.[task.category] ||
    DEFAULT_CATEGORY_RUNNER[task.category];
  const spriteKey = `${task.category}:${isDone ? "1" : "0"}:${task.sourceApp}:${runnerOverride}`;
  if (el.dataset.spriteKey !== spriteKey) {
    el.dataset.spriteKey = spriteKey;
    el.querySelector(".plaque-icon")!.innerHTML = getCategoryIconSvg(
      task.category,
      accent.color
    );
    el.querySelector(".runner-sprite")!.innerHTML = getRunnerSvg(
      task.category,
      isDone,
      task.sourceApp,
      runnerOverride
    );
    el.querySelector(".building-sprite")!.innerHTML = getBuildingSvg(
      task.category,
      isDone,
      task.sourceApp
    );
  }
}

function tickRunningTimers() {
  const nowSec = Math.floor(Date.now() / 1000);
  document
    .querySelectorAll<HTMLElement>('.terrace[data-status="running"]')
    .forEach((el) => {
      const started = Number(el.dataset.startedAt || 0);
      if (!started) return;
      const elapsed = formatElapsed(started, nowSec);
      if (el.dataset.indeterminate === "1") {
        const valEl = el.querySelector<HTMLElement>(".plaque-value");
        if (valEl) valEl.textContent = elapsed;
        el.style.setProperty("--p", `${calcIndeterminatePct(started, nowSec)}%`);
      } else {
        const elEl = el.querySelector<HTMLElement>(".plaque-elapsed");
        if (elEl) elEl.textContent = elapsed;
      }
    });
}

function syncSettingsDrawer(snap: AppSnapshot) {
  $<HTMLInputElement>("#toggle-sound").checked = snap.settings.soundEnabled;
  $<HTMLInputElement>("#toggle-autostart").checked = snap.settings.autoStart;

  const dismissSelect = $<HTMLSelectElement>("#select-dismiss");
  dismissSelect.value = String(snap.settings.autoDismissSecs ?? 0);

  const actionSelect = $<HTMLSelectElement>("#select-action");
  actionSelect.value = snap.settings.completionAction;
  $("#webhook-row").hidden = snap.settings.completionAction !== "webhook";

  const webhookInput = $<HTMLInputElement>("#input-webhook");
  if (document.activeElement !== webhookInput) {
    webhookInput.value = snap.settings.webhookUrl || "";
  }

  $<HTMLInputElement>("#toggle-autoupdate").checked =
    snap.settings.autoCheckUpdate !== false;

  const catContainer = $("#category-switches");
  const ideContainer = $("#ide-switches");
  const ides = ["VS Code"];

  if (!settingsListsInitialized) {
    settingsListsInitialized = true;

    catContainer.innerHTML = CATEGORIES.map((c) => {
      const opts = RUNNER_OPTIONS.map(
        (r) => `<option value="${r.key}">${r.label}</option>`
      ).join("");
      return `
        <div class="switch-item" style="--soft:${c.softBg}">
          <div class="switch-avatar" data-avatar-cat="${c.key}">${getRunnerSvg(c.key, false)}</div>
          <div class="switch-info">
            <strong>${escapeHtml(c.label)}</strong>
            <select class="runner-pick" data-runner-cat="${c.key}" title="自选此赛道的小动物信使">${opts}</select>
          </div>
          <input type="checkbox" role="switch" data-cat="${c.key}" />
        </div>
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

    catContainer.querySelectorAll<HTMLSelectElement>("select[data-runner-cat]").forEach((sel) => {
      sel.onchange = () => {
        if (!currentSnapshot) return;
        const next = structuredClone(currentSnapshot.settings);
        next.categoryRunners = next.categoryRunners || {};
        next.categoryRunners[sel.dataset.runnerCat!] = sel.value;
        invoke("update_settings", { settings: next });
      };
    });

    ideContainer.innerHTML = ides
      .map((name) => {
        return `
          <label class="ide-item" data-ide-row="${escapeHtml(name)}">
            <div class="ide-meta">
              <span class="ide-name">${escapeHtml(name)}</span>
              <span class="ide-status-dot" data-ide-status="${escapeHtml(name)}">未连接</span>
            </div>
            <input type="checkbox" role="switch" data-ide="${escapeHtml(name)}" />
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

  catContainer.querySelectorAll<HTMLInputElement>("input[data-cat]").forEach((el) => {
    const key = el.dataset.cat!;
    el.checked = snap.settings.enabledCategories[key] !== false;
  });

  catContainer.querySelectorAll<HTMLSelectElement>("select[data-runner-cat]").forEach((sel) => {
    const cat = sel.dataset.runnerCat as keyof typeof DEFAULT_CATEGORY_RUNNER;
    const chosen = snap.settings.categoryRunners?.[cat] || DEFAULT_CATEGORY_RUNNER[cat];
    if (sel.value !== chosen) sel.value = chosen;
    const avatarEl = catContainer.querySelector<HTMLElement>(`[data-avatar-cat="${cat}"]`);
    if (avatarEl && avatarEl.dataset.runnerKey !== chosen) {
      avatarEl.dataset.runnerKey = chosen;
      avatarEl.innerHTML = getRunnerSvg(cat, false, undefined, chosen);
    }
  });

  const connectedMap = new Map(
    (snap.connectedIdes || []).map((c) => [c.name, c])
  );
  ideContainer.querySelectorAll<HTMLInputElement>("input[data-ide]").forEach((el) => {
    const name = el.dataset.ide!;
    el.checked = snap.settings.enabledIdes[name] !== false;
    const statusEl = ideContainer.querySelector<HTMLElement>(
      `[data-ide-status="${CSS.escape(name)}"]`
    );
    if (statusEl) {
      const info = connectedMap.get(name);
      if (info) {
        const projNote =
          info.projects.length > 0 ? ` · ${info.projects.length} 项目` : "";
        statusEl.textContent = `在线${projNote}`;
        statusEl.classList.add("online");
      } else {
        statusEl.textContent = "未连接";
        statusEl.classList.remove("online");
      }
    }
  });
}

function toggleDrawer(open: boolean) {
  $("#settings-drawer").classList.toggle("open", open);
  $("#settings-drawer").setAttribute("aria-hidden", String(!open));
  $("#drawer-backdrop").hidden = !open;
}

function renderChangelogMarkdown(md: string): string {
  const lines = md.replace(/\r\n/g, "\n").split("\n");
  const out: string[] = [];
  let inList = false;

  const formatInline = (text: string) =>
    escapeHtml(text)
      .replace(/\*\*(.+?)\*\*/g, "<strong>$1</strong>")
      .replace(/`([^`]+)`/g, "<code>$1</code>");

  for (const rawLine of lines) {
    const line = rawLine.trim();
    if (!line) {
      if (inList) {
        out.push("</ul>");
        inList = false;
      }
      continue;
    }
    if (line === "---") {
      if (inList) {
        out.push("</ul>");
        inList = false;
      }
      out.push("<hr />");
      continue;
    }
    if (line.startsWith("# ")) {
      if (inList) {
        out.push("</ul>");
        inList = false;
      }
      out.push(`<h1>${formatInline(line.slice(2))}</h1>`);
      continue;
    }
    if (line.startsWith("## ")) {
      if (inList) {
        out.push("</ul>");
        inList = false;
      }
      out.push(`<h2>${formatInline(line.slice(3))}</h2>`);
      continue;
    }
    if (line.startsWith("### ")) {
      if (inList) {
        out.push("</ul>");
        inList = false;
      }
      out.push(`<h3>${formatInline(line.slice(4))}</h3>`);
      continue;
    }
    if (line.startsWith("- ") || line.startsWith("* ")) {
      if (!inList) {
        out.push("<ul>");
        inList = true;
      }
      out.push(`<li>${formatInline(line.slice(2))}</li>`);
      continue;
    }
    if (inList) {
      out.push("</ul>");
      inList = false;
    }
    out.push(`<p>${formatInline(line)}</p>`);
  }

  if (inList) out.push("</ul>");
  return out.join("");
}

function closeUpdateModal() {
  $("#update-modal").hidden = true;
  $("#modal-backdrop").hidden = true;
  $("#update-progress-wrap").hidden = true;
  pendingDownloadUrl = null;
}

function formatDurationZh(totalSecs: number): string {
  if (totalSecs < 60) return `${totalSecs} 秒`;
  const m = Math.floor(totalSecs / 60);
  const s = totalSecs % 60;
  if (m < 60) return s > 0 ? `${m} 分 ${s} 秒` : `${m} 分钟`;
  const h = Math.floor(m / 60);
  const remM = m % 60;
  return `${h} 小时 ${remM} 分`;
}

function openTodayReportModal() {
  const report = currentSnapshot?.todayReport;
  if (!report) return;
  pendingDownloadUrl = null;

  const total = report.completed + report.failed;
  const rate = total > 0 ? Math.round((report.completed / total) * 100) : 100;

  $("#modal-title").textContent = "🏆 今日开发战报";
  $("#modal-sub").textContent =
    total > 0
      ? `今日共追踪 ${total} 次构建与任务`
      : "今天还没有完成记录，开始写代码吧！";

  const historyHtml =
    report.history.length > 0
      ? `<div class="report-list">${report.history
          .slice(0, 10)
          .map((item) => {
            const isFail = item.status === "failed";
            const badgeCls = item.sourceApp === "IntelliJ IDEA" ? "ij" : "vs";
            const badgeTxt = item.sourceApp === "IntelliJ IDEA" ? "IJ" : "VS";
            const proj = item.project ? ` · ${escapeHtml(item.project)}` : "";
            return `
              <div class="report-item ${isFail ? "failed" : ""}">
                <span class="ide-badge ${badgeCls}">${badgeTxt}</span>
                <div class="report-item-main">
                  <div class="report-item-title">${escapeHtml(item.title)}</div>
                  <div class="report-item-meta">${escapeHtml(item.finishedAt)}${proj} · 耗时 ${escapeHtml(formatDurationZh(item.durationSecs))}</div>
                </div>
                <span class="report-status ${isFail ? "failed" : "done"}">${isFail ? "✕ 失败" : "✓ 完成"}</span>
              </div>
            `;
          })
          .join("")}</div>`
      : `<div class="report-empty">🌿 暂无今日任务记录</div>`;

  $("#modal-body").innerHTML = `
    <div class="report-kpis">
      <div class="kpi-card">
        <div class="kpi-val">${report.completed}</div>
        <div class="kpi-label">今日完成</div>
      </div>
      <div class="kpi-card">
        <div class="kpi-val">${total > 0 ? `${rate}%` : "—"}</div>
        <div class="kpi-label">成功率</div>
      </div>
      <div class="kpi-card">
        <div class="kpi-val">${escapeHtml(formatDurationZh(report.totalDurationSecs))}</div>
        <div class="kpi-label">累计耗时</div>
      </div>
    </div>
    <h3 style="margin:12px 0 8px;font-size:12.5px;color:#3b574c">最近记录</h3>
    ${historyHtml}
  `;

  $("#btn-modal-secondary").textContent = "关闭";
  $("#btn-modal-primary").hidden = true;
  $("#modal-backdrop").hidden = false;
  $("#update-modal").hidden = false;
}

function openChangelogModal(markdown: string) {
  pendingDownloadUrl = null;
  $("#modal-title").textContent = "码猫驿站 · 更新日志";
  $("#modal-sub").textContent = `当前版本 v${currentSnapshot?.version ?? "0.0.1"}`;
  $("#modal-body").innerHTML = renderChangelogMarkdown(markdown);
  $("#btn-modal-secondary").textContent = "关闭";
  $("#btn-modal-primary").hidden = true;
  $("#modal-backdrop").hidden = false;
  $("#update-modal").hidden = false;
}

function openUpdateAvailableModal(info: UpdateInfo) {
  pendingDownloadUrl = info.downloadUrl ?? null;
  $("#modal-title").textContent = `发现新版本 v${info.latestVersion}`;
  const datePart = info.publishedAt ? ` · 发布于 ${info.publishedAt}` : "";
  $("#modal-sub").textContent = `当前 v${info.currentVersion} → 最新 v${info.latestVersion}${datePart}`;
  $("#modal-body").innerHTML = renderChangelogMarkdown(info.changelog);
  $("#btn-modal-secondary").textContent = "稍后提醒";
  const primaryBtn = $<HTMLButtonElement>("#btn-modal-primary");
  primaryBtn.hidden = !pendingDownloadUrl;
  primaryBtn.disabled = false;
  primaryBtn.textContent = "立即下载并更新";
  $("#modal-backdrop").hidden = false;
  $("#update-modal").hidden = false;
}

async function runCheckUpdate(silent = false) {
  const btn = $<HTMLButtonElement>("#btn-check-update");
  if (!silent) {
    btn.disabled = true;
    btn.textContent = "检查中...";
  }
  try {
    const info = await invoke<UpdateInfo>("check_update", {
      customUrl: null,
    });
    if (info.hasUpdate) {
      openUpdateAvailableModal(info);
    } else if (!silent) {
      showToast(`✅ 当前已是最新版本（v${info.currentVersion}）`);
    }
  } catch (err) {
    if (!silent) {
      showToast(`⚠️ ${String(err)}`, 4800);
    }
  } finally {
    if (!silent) {
      btn.disabled = false;
      btn.textContent = "检查更新";
    }
  }
}

async function init() {
  // Power-saving: pause CSS animations when window is hidden/minimized
  document.addEventListener("visibilitychange", () => {
    $("#village").classList.toggle("paused", document.hidden);
  });

  // Esc key closes modal or settings drawer
  document.addEventListener("keydown", (e) => {
    if (e.key === "Escape") {
      if (!$("#update-modal").hidden) {
        closeUpdateModal();
      } else if ($("#settings-drawer").classList.contains("open")) {
        toggleDrawer(false);
      }
    }
  });

  // 1-second local elapsed timer tick
  window.setInterval(tickRunningTimers, 1000);

  // Window controls
  $("#btn-mini").onclick = () => invoke("switch_to_mini");
  $("#btn-min").onclick = () => invoke("minimize_main");
  $("#btn-max").onclick = () => invoke("toggle_maximize_main");
  $("#btn-close").onclick = () => invoke("hide_to_tray");

  // Drawer & Modal controls
  $("#btn-settings").onclick = () => toggleDrawer(true);
  $("#btn-today-report").onclick = () => openTodayReportModal();
  $("#btn-close-drawer").onclick = () => toggleDrawer(false);
  $("#drawer-backdrop").onclick = () => toggleDrawer(false);
  $("#btn-close-modal").onclick = () => closeUpdateModal();
  $("#btn-modal-secondary").onclick = () => closeUpdateModal();
  $("#modal-backdrop").onclick = () => closeUpdateModal();

  $("#btn-modal-primary").onclick = async () => {
    if (!pendingDownloadUrl) return;
    const btn = $<HTMLButtonElement>("#btn-modal-primary");
    const progWrap = $("#update-progress-wrap");
    const progFill = $("#update-progress-fill");
    const progText = $("#update-progress-text");
    btn.disabled = true;
    btn.textContent = "正在下载...";
    progWrap.hidden = false;
    progFill.style.width = "4%";
    progText.textContent = "正在连接更新服务器...";
    try {
      const msg = await invoke<string>("install_update", {
        downloadUrl: pendingDownloadUrl,
      });
      showToast(`✅ ${msg}`, 5000);
      closeUpdateModal();
    } catch (err) {
      showToast(`⚠️ ${String(err)}`, 5000);
      progText.textContent = `下载失败：${String(err)}`;
      btn.disabled = false;
      btn.textContent = "重新下载并更新";
    }
  };

  $("#toggle-autoupdate").onchange = (e) => {
    if (!currentSnapshot) return;
    const next = structuredClone(currentSnapshot.settings);
    next.autoCheckUpdate = (e.target as HTMLInputElement).checked;
    invoke("update_settings", { settings: next });
  };

  $("#btn-check-update").onclick = () => runCheckUpdate(false);

  $("#btn-view-changelog").onclick = async () => {
    const md = await invoke<string>("get_changelog");
    toggleDrawer(false);
    openChangelogModal(md);
  };

  $("#btn-install-vscode").onclick = async () => {
    const btn = $<HTMLButtonElement>("#btn-install-vscode");
    btn.disabled = true;
    btn.textContent = "安装中...";
    try {
      const msg = await invoke<string>("install_vscode_extension");
      showToast(`✅ ${msg}`, 4800);
      btn.textContent = "✅ 已安装 VS Code 增强扩展（点击重装）";
    } catch (err) {
      showToast(`⚠️ ${String(err)}`, 4800);
      btn.textContent = "⚡ 一键安装 VS Code 增强扩展";
    } finally {
      btn.disabled = false;
    }
  };
  $("#btn-cancel-sleep").onclick = () => {
    cancelSleepCountdown();
    showToast("已取消自动休眠");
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

  $("#select-dismiss").onchange = (e) => {
    if (!currentSnapshot) return;
    const next = structuredClone(currentSnapshot.settings);
    next.autoDismissSecs = Number((e.target as HTMLSelectElement).value);
    invoke("update_settings", { settings: next });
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

  $("#btn-clear-done").onclick = () => {
    cancelSleepCountdown();
    invoke("clear_completed_tasks");
    showToast("已清除已完成任务");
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

  // Subscribe to backend state, download progress & completion events
  await listen<AppSnapshot>("state-updated", (event) => {
    render(event.payload);
  });

  await listen<UpdateProgressEvent>("update-download-progress", (event) => {
    const p = event.payload;
    const wrap = $("#update-progress-wrap");
    const fill = $("#update-progress-fill");
    const text = $("#update-progress-text");
    wrap.hidden = false;
    const mb = (n: number) => (n / (1024 * 1024)).toFixed(1);
    if (p.percent !== null) {
      fill.style.width = `${Math.max(4, p.percent)}%`;
      const sizeStr =
        p.totalBytes > 0 ? ` · ${mb(p.downloadedBytes)} / ${mb(p.totalBytes)} MB` : "";
      text.textContent = `${p.message} ${p.percent}%${sizeStr}`;
    } else {
      fill.style.width = "35%";
      text.textContent = `${p.message}（已下载 ${mb(p.downloadedBytes)} MB）`;
    }
  });

  await listen<TaskCompletedEvent>("task-completed", (event) => {
    const ev = event.payload;
    if (ev.failed) {
      if (currentSnapshot?.settings.soundEnabled) {
        playFailureTone();
      }
      if (ev.action !== "none") {
        showToast(`⚠️ ${ev.title}（${ev.sourceApp}）执行失败`, 4600);
      }
      return;
    }

    launchConfetti();
    if (currentSnapshot?.settings.soundEnabled) {
      playVictoryChime(ev.allDone);
    }
    if (ev.action !== "none") {
      showToast(`🎉 ${ev.title}（${ev.sourceApp}）已抵达终点！`, 4200);
    }
    if (ev.action === "sleep_after_countdown" && ev.allDone) {
      invoke("switch_to_main");
      startSleepCountdown();
    }
  });

  const initial = await invoke<AppSnapshot>("get_snapshot");
  render(initial);

  // Silent auto-update check 4 seconds after startup if enabled
  if (initial.settings.autoCheckUpdate !== false) {
    window.setTimeout(() => {
      runCheckUpdate(true);
    }, 4000);
  }
}

init();
