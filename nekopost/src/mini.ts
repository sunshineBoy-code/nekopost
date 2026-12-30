import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import {
  AppSnapshot,
  DEFAULT_CATEGORY_RUNNER,
  PomodoroTickEvent,
  TaskItem,
  calcSmartProgress,
  formatElapsed,
  getTaskAccent,
} from "./types";
import { getBuildingSvg, getRunnerSvg } from "./sprites";

const $ = <T extends HTMLElement>(sel: string) =>
  document.querySelector<T>(sel)!;

let lastRoofLit: boolean | null = null;
let lastCategoryRunners: Record<string, string> = {};

const MINI_TREE_SVG = `<svg viewBox="0 0 18 24" shape-rendering="crispEdges" class="pixel-svg">
  <rect x="7" y="16" width="4" height="8" fill="#8b5a34" stroke="#223832" stroke-width="0.9"/>
  <rect x="3" y="8" width="12" height="9" fill="#4f9d4c" stroke="#223832" stroke-width="0.9"/>
  <rect x="5" y="4" width="8" height="6" fill="#63b55a" stroke="#223832" stroke-width="0.9"/>
  <rect x="6" y="6" width="3" height="2" fill="#86d474"/>
  <rect x="11" y="11" width="2" height="2" fill="#ffd866"/>
</svg>`;

const MINI_BUSH_SVG = `<svg viewBox="0 0 18 12" shape-rendering="crispEdges" class="pixel-svg">
  <rect x="2" y="5" width="14" height="7" fill="#4b9649" stroke="#223832" stroke-width="0.9"/>
  <rect x="5" y="2" width="8" height="5" fill="#63b55a" stroke="#223832" stroke-width="0.9"/>
  <rect x="5" y="6" width="2" height="2" fill="#ff8fab"/>
  <rect x="11" y="7" width="2" height="2" fill="#fff3b0"/>
</svg>`;

const MINI_WINDMILL_SVG = `<svg viewBox="0 0 22 28" shape-rendering="crispEdges" class="pixel-svg">
  <polygon points="8,11 14,11 16,27 6,27" fill="#e6d6b8" stroke="#223832" stroke-width="0.9"/>
  <rect x="9.5" y="20" width="3" height="7" fill="#8b5a34"/>
  <g class="mini-mill-blades">
    <rect x="9.5" y="1" width="3" height="20" fill="#c9b28d" stroke="#223832" stroke-width="0.8"/>
    <rect x="1" y="9.5" width="20" height="3" fill="#c9b28d" stroke="#223832" stroke-width="0.8"/>
    <circle cx="11" cy="11" r="2" fill="#7c4a26"/>
  </g>
</svg>`;

function renderMini(snap: AppSnapshot) {
  lastCategoryRunners = snap.settings.categoryRunners || {};
  const wrap = document.querySelector<HTMLElement>(".mini-wrap");
  if (wrap) {
    const op = Math.max(65, Math.min(100, snap.settings.miniOpacity ?? 100));
    wrap.style.setProperty("--mini-opacity", String(op / 100));
    wrap.classList.toggle("auto-hide", Boolean(snap.settings.miniAutoHide));
  }
  const allDone =
    snap.tasks.length > 0 && snap.tasks.every((t) => t.status === "done");
  $("#mini-card").classList.toggle("all-done", allDone);

  // Update mini header IDE status pill
  const idePill = $("#mini-ide-status");
  const vsOnline = (snap.connectedIdes || []).some((c) => c.name === "VS Code");
  if (vsOnline) {
    idePill.classList.add("online");
    idePill.textContent = "● VS Code 在线";
  } else {
    idePill.classList.remove("online");
    idePill.textContent = "等待 VS Code";
  }

  // Update rooftop garden buildings only when lit state changes
  const roofEl = $("#roof-buildings");
  const lit = snap.tasks.some((t) => t.status === "done");
  if (lastRoofLit !== lit) {
    lastRoofLit = lit;
    roofEl.innerHTML = `
      <div class="roof-deco roof-tree">${MINI_TREE_SVG}</div>
      <div class="roof-bldg">${getBuildingSvg("build", lit, "VS Code")}</div>
      <div class="roof-deco roof-bush">${MINI_BUSH_SVG}</div>
      <div class="roof-bldg">${getBuildingSvg("test", lit)}</div>
      <div class="roof-deco roof-mill">${MINI_WINDMILL_SVG}</div>
      <div class="roof-bldg">${getBuildingSvg("run", lit)}</div>
      <div class="roof-deco roof-tree">${MINI_TREE_SVG}</div>
    `;
  }

  const rowsEl = $("#mini-rows");
  if (snap.tasks.length === 0) {
    if (!rowsEl.querySelector(".mini-empty")) {
      rowsEl.innerHTML = `<div class="mini-empty">🌿 码猫驿站待命中 · 今日已完成 ${snap.completedToday} 项</div>`;
    } else {
      const empty = rowsEl.querySelector(".mini-empty")!;
      empty.textContent = `🌿 码猫驿站待命中 · 今日已完成 ${snap.completedToday} 项`;
    }
    const moreEl = rowsEl.querySelector(".mini-more");
    if (moreEl) moreEl.remove();
    return;
  }

  const emptyEl = rowsEl.querySelector(".mini-empty");
  if (emptyEl) emptyEl.remove();

  const visible = snap.tasks.slice(0, 3);
  const existingMap = new Map<string, HTMLElement>();
  rowsEl
    .querySelectorAll<HTMLElement>(".mini-row[data-task-id]")
    .forEach((el) => {
      existingMap.set(el.dataset.taskId!, el);
    });

  const nextIds = new Set(visible.map((t) => t.id));
  for (const [id, el] of existingMap) {
    if (!nextIds.has(id)) {
      el.remove();
      existingMap.delete(id);
    }
  }

  visible.forEach((task, idx) => {
    let el = existingMap.get(task.id);
    if (!el) {
      el = createMiniRow(task);
    }
    updateMiniRow(el, task);
    const currentAtIdx = rowsEl.children[idx];
    if (currentAtIdx !== el) {
      rowsEl.insertBefore(el, currentAtIdx || null);
    }
  });

  const overflow = snap.tasks.length - visible.length;
  let moreEl = rowsEl.querySelector<HTMLElement>(".mini-more");
  if (overflow > 0) {
    if (!moreEl) {
      moreEl = document.createElement("div");
      moreEl.className = "mini-more";
      rowsEl.appendChild(moreEl);
    }
    moreEl.textContent = `+ 还有 ${overflow} 项任务`;
  } else if (moreEl) {
    moreEl.remove();
  }
}

function createMiniRow(task: TaskItem): HTMLElement {
  const el = document.createElement("div");
  el.className = "mini-row";
  el.dataset.taskId = task.id;
  el.innerHTML = `
    <div class="mini-info">
      <div class="mini-name-wrap">
        <span class="mini-ide-dot" hidden></span>
        <span class="mini-name"></span>
      </div>
      <div class="mini-sub"></div>
    </div>
    <div class="mini-rail-wrap">
      <div class="mini-rail"><div class="mini-fill"></div></div>
      <div class="mini-runner"></div>
    </div>
    <div class="mini-val"></div>
  `;
  return el;
}

function updateMiniRow(el: HTMLElement, task: TaskItem) {
  const accent = getTaskAccent(task.category, task.sourceApp);
  const isDone = task.status === "done";
  const isFailed = task.status === "failed";
  const isIndeterminate = !isDone && !isFailed && task.progress === null;
  const smart = isIndeterminate
    ? calcSmartProgress(task.startedAt, task.estimatedSecs)
    : null;
  const pct = isDone
    ? 100
    : isIndeterminate
    ? smart!.pct
    : Math.round(task.progress ?? 0);

  el.classList.toggle("done", isDone);
  el.classList.toggle("failed", isFailed);
  el.classList.toggle("indeterminate", isIndeterminate);

  el.style.setProperty("--ink", accent.color);
  el.style.setProperty("--ink-light", accent.colorLight);
  el.style.setProperty("--p", `${pct}%`);

  el.dataset.startedAt = String(task.startedAt);
  el.dataset.status = task.status;
  el.dataset.indeterminate = isIndeterminate ? "1" : "0";
  el.dataset.estimatedSecs = task.estimatedSecs ? String(task.estimatedSecs) : "";

  const dotEl = el.querySelector<HTMLElement>(".mini-ide-dot")!;
  if (task.sourceApp === "VS Code") {
    dotEl.hidden = false;
    dotEl.className = "mini-ide-dot vs";
  } else if (task.sourceApp === "IntelliJ IDEA") {
    dotEl.hidden = false;
    dotEl.className = "mini-ide-dot ij";
  } else {
    dotEl.hidden = true;
  }

  // Primary line: project name when present, else task title; secondary line: task title / detail
  const primaryText = task.project ? task.project : task.title;
  const secondaryText = task.project
    ? task.title
    : task.detail || task.sourceApp;

  const nameEl = el.querySelector<HTMLElement>(".mini-name")!;
  if (nameEl.textContent !== primaryText) {
    nameEl.textContent = primaryText;
  }
  nameEl.title = `${task.sourceApp}${task.project ? ` · ${task.project}` : ""} · ${task.title}`;

  const subEl = el.querySelector<HTMLElement>(".mini-sub")!;
  if (subEl.textContent !== secondaryText) {
    subEl.textContent = secondaryText;
    subEl.title = secondaryText;
  }

  const valEl = el.querySelector<HTMLElement>(".mini-val")!;
  const valText = isDone
    ? "✓ 完成"
    : isFailed
    ? "✕ 失败"
    : isIndeterminate
    ? formatElapsed(task.startedAt)
    : `${pct}%`;
  if (valEl.textContent !== valText) {
    valEl.textContent = valText;
  }
  valEl.classList.toggle("done", isDone);
  valEl.classList.toggle("failed", isFailed);

  const runnerOverride =
    lastCategoryRunners[task.category] || DEFAULT_CATEGORY_RUNNER[task.category];
  const spriteKey = `${task.category}:${isDone ? "1" : "0"}:${task.sourceApp}:${runnerOverride}`;
  if (el.dataset.spriteKey !== spriteKey) {
    el.dataset.spriteKey = spriteKey;
    el.querySelector(".mini-runner")!.innerHTML = getRunnerSvg(
      task.category,
      isDone,
      task.sourceApp,
      runnerOverride
    );
  }
}

function tickMiniTimers() {
  const nowSec = Math.floor(Date.now() / 1000);
  document
    .querySelectorAll<HTMLElement>(
      '.mini-row[data-status="running"][data-indeterminate="1"]'
    )
    .forEach((el) => {
      const started = Number(el.dataset.startedAt || 0);
      if (!started) return;
      const est = Number(el.dataset.estimatedSecs || 0) || null;
      const smart = calcSmartProgress(started, est, nowSec);
      const valEl = el.querySelector<HTMLElement>(".mini-val");
      if (valEl) valEl.textContent = formatElapsed(started, nowSec);
      el.style.setProperty("--p", `${smart.pct}%`);
    });
}

async function init() {
  $("#btn-expand").onclick = () => invoke("switch_to_main");
  window.setInterval(tickMiniTimers, 1000);

  await listen<AppSnapshot>("state-updated", (event) => {
    renderMini(event.payload);
  });

  await listen<PomodoroTickEvent>("pomodoro-tick", (event) => {
    const pill = $("#mini-pomo-pill");
    if (event.payload.active && event.payload.text) {
      pill.textContent = event.payload.text;
      pill.hidden = false;
    } else {
      pill.hidden = true;
    }
  });

  const initial = await invoke<AppSnapshot>("get_snapshot");
  renderMini(initial);
}

init();
