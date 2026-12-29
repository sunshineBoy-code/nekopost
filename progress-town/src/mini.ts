import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { AppSnapshot, CATEGORY_MAP, TaskItem } from "./types";
import { getBuildingSvg, getRunnerSvg } from "./sprites";

const $ = <T extends HTMLElement>(sel: string) =>
  document.querySelector<T>(sel)!;

function renderMini(snap: AppSnapshot) {
  const roofEl = $("#roof-buildings");
  const lit = snap.tasks.some((t) => t.status === "done");
  roofEl.innerHTML = `
    <div class="roof-bldg">${getBuildingSvg("download_game", lit)}</div>
    <div class="roof-bldg">${getBuildingSvg("export_video", lit)}</div>
    <div class="roof-bldg">${getBuildingSvg("backup_photo", lit)}</div>
  `;

  const rowsEl = $("#mini-rows");
  if (snap.tasks.length === 0) {
    rowsEl.innerHTML = `<div class="mini-empty">🌿 小镇休息中，暂无进行中的任务</div>`;
    return;
  }

  // Show up to 3 compact rows (matching the mini mode concept art)
  const visible = snap.tasks.slice(0, 3);
  rowsEl.innerHTML = visible.map(renderRow).join("");
}

function renderRow(task: TaskItem): string {
  const meta = CATEGORY_MAP[task.category];
  const isDone = task.status === "done";
  const isIndeterminate = !isDone && task.progress === null;
  const pct = isDone ? 100 : Math.round(task.progress ?? 0);

  const cls = [
    "mini-row",
    isDone ? "done" : "",
    isIndeterminate ? "indeterminate" : "",
  ]
    .filter(Boolean)
    .join(" ");

  const rightHtml = isDone
    ? `<div class="mini-val done">✓ 完成</div>`
    : isIndeterminate
    ? `<div class="mini-val">${meta.indeterminateText}</div>`
    : `<div class="mini-val">${pct}%</div>`;

  return `
    <div class="${cls}" style="--ink:${meta.color};--ink-light:${meta.colorLight};--p:${pct}%">
      <div class="mini-name" title="${task.title}">${task.title}</div>
      <div class="mini-rail-wrap">
        <div class="mini-rail"><div class="mini-fill"></div></div>
        <div class="mini-runner">${getRunnerSvg(task.category, isDone)}</div>
      </div>
      ${rightHtml}
    </div>
  `;
}

async function init() {
  $("#btn-expand").onclick = () => invoke("switch_to_main");

  await listen<AppSnapshot>("state-updated", (event) => {
    renderMini(event.payload);
  });

  const initial = await invoke<AppSnapshot>("get_snapshot");
  renderMini(initial);
}

init();
