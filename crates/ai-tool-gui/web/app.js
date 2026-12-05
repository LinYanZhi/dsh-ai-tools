const TOOLS = [
  ["files", "read", "文件查找、信息、指纹、内容搜索"],
  ["download", "read", "下载与 SHA-256 校验"],
  ["memory", "write", "记忆写入、检索、归档"],
  ["ocr", "read", "窗口 / 图片 OCR"],
  ["desktop", "danger", "窗口、截图、UIA、点击"],
  ["browser", "danger", "CDP 标签页、导航、点击"],
  ["archive", "write", "ZIP 打包与安全解压"],
  ["proxy", "read", "Windows 系统代理状态"],
  ["dsh", "write", "本机 DSH 会话列表 / 改名"],
  ["shell", "danger", "原生命令（仅 --allow-shell）"],
  ["serve", "danger", "HTTP 执行器"],
  ["update", "danger", "SHA-256 校验 + 自更新"],
];
const ALLOWED = ["describe", "files", "download", "memory", "ocr", "desktop", "browser", "dsh", "update", "proxy", "archive"];

const state = { tab: "overview", events: [], serveUp: false, filter: "", selected: null, busy: false };
const $ = (id) => document.getElementById(id);

function esc(value) {
  return String(value == null ? "" : value)
    .replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;").replace(/'/g, "&#39;");
}
function timeOf(ts) {
  if (!ts) return "—";
  const i = ts.indexOf("T");
  return i >= 0 && ts.length >= i + 9 ? ts.slice(i + 1, i + 9) : ts;
}
function status(e) {
  if (e.ok) return '<span class="chip ok">成功</span>';
  if (e.error_class === "denied") return '<span class="chip warn">拒绝</span>';
  return '<span class="chip bad">失败</span>';
}
function danger(k) {
  if (k === "danger") return '<span class="chip bad">高危</span>';
  if (k === "write") return '<span class="chip warn">写入</span>';
  return '<span class="chip ok">只读</span>';
}
function stats() {
  const s = { calls: 0, ok: 0, failed: 0, denied: 0, avg: 0, max: 0 };
  let total = 0;
  for (const e of state.events) {
    s.calls++; total += Number(e.duration_ms) || 0;
    s.max = Math.max(s.max, Number(e.duration_ms) || 0);
    if (e.ok) s.ok++; else if (e.error_class === "denied") s.denied++; else s.failed++;
  }
  if (s.calls) s.avg = Math.round(total / s.calls);
  return s;
}
function lastByTool() {
  const m = new Map();
  for (const e of state.events) m.set(e.tool, e);
  return m;
}
function renderStatus() {
  $("serve-dot").classList.toggle("on", state.serveUp);
  $("serve-text").textContent = state.serveUp ? "serve 在线" : "serve 离线";
  $("footer-conn").textContent = state.serveUp ? "已连接 127.0.0.1:8766" : "等待 serve…";
}

function renderOverview() {
  const s = stats();
  const rate = s.calls ? (s.ok * 100 / s.calls).toFixed(1) : "100.0";
  const cards = [
    ["调用总数", s.calls, "本次会话", "var(--cyan)"],
    ["成功率", rate + "%", `${s.ok} 成功 / ${s.failed} 失败`, "var(--green)"],
    ["平均耗时", s.avg + " ms", `峰值 ${s.max} ms`, "var(--amber)"],
    ["拒绝", s.denied, "权限或白名单", "var(--coral)"],
  ];
  $("cards").innerHTML = cards.map(([label, value, sub, color]) =>
    `<div class="card" style="--accent:${color}"><div class="card-label">${label}</div><div class="card-value">${value}</div><div class="card-sub">${sub}</div></div>`
  ).join("");
  const recent = state.events.slice(-14).reverse();
  $("recent-body").innerHTML = recent.map((e) =>
    `<tr><td class="time">${timeOf(e.ts)}</td><td class="tool">${esc(e.tool)}</td><td>${status(e)}</td><td>${e.duration_ms} ms</td><td class="args">${esc(e.args || "—")}</td></tr>`
  ).join("");
  $("recent-empty").classList.toggle("show", recent.length === 0);
}

function renderTools() {
  const last = lastByTool();
  $("tools-body").innerHTML = TOOLS.map(([name, kind, desc]) => {
    const e = last.get(name);
    return `<tr><td class="tool">${esc(name)}</td><td>${danger(kind)}</td><td class="args">${esc(desc)}</td>` +
      `<td>${e ? status(e) : '<span class="chip muted">未调用</span>'}</td><td>${e ? e.duration_ms + " ms" : "—"}</td></tr>`;
  }).join("");
}

function filteredEvents() {
  const q = state.filter.trim().toLowerCase();
  const list = state.events.slice().reverse().filter((e) =>
    !q || String(e.tool).toLowerCase().includes(q) || String(e.args || "").toLowerCase().includes(q)
  );
  return list.slice(0, 400);
}

function renderCalls() {
  const list = filteredEvents();
  $("call-count").textContent = list.length + " 条";
  $("calls-body").innerHTML = list.map((e, i) =>
    `<tr data-i="${i}" style="cursor:pointer"><td class="time">${timeOf(e.ts)}</td><td class="tool">${esc(e.tool)}</td><td class="args">${esc(e.args || "—")}</td><td>${status(e)}</td><td>${e.duration_ms} ms</td><td>${e.code}</td></tr>`
  ).join("");
  const d = $("detail");
  if (state.selected == null || !list[state.selected]) { d.hidden = true; return; }
  const e = list[state.selected];
  d.hidden = false;
  d.innerHTML = `<h3>调用详情 ${status(e)}</h3><div class="kv"><b>工具</b><span>${esc(e.tool)}</span><b>参数</b><span>${esc(e.args || "—")}</span><b>耗时</b><span>${e.duration_ms} ms</span><b>退出码</b><span>${e.code}</span><b>错误</b><span>${esc(e.error_class || "—")}</span><b>时间</b><span>${esc(e.ts)}</span></div>`;
}

function renderPermissions() {
  $("allow-list").innerHTML = ALLOWED.map((x) => `<div><code>${esc(x)}</code></div>`).join("");
  $("boundary-list").innerHTML = [
    "serve 默认绑定 127.0.0.1，token 鉴权",
    "GUI 只读；不直接执行命令、不改权限",
    "参数中的 --token / --password / --secret / --key 已脱敏",
    "事件只在 serve 内存环中；GUI 关闭即清空",
    "下一阶段才开放开关，且需要二次确认与审计",
  ].map((x) => `<div>${esc(x)}</div>`).join("");
}

function render() {
  renderStatus();
  renderOverview(); renderTools(); renderCalls(); renderPermissions();
  $("footer-events").textContent = state.events.length + " 事件";
}

function setTab(tab) {
  state.tab = tab;
  document.querySelectorAll(".tab").forEach((b) => b.classList.toggle("active", b.dataset.tab === tab));
  document.querySelectorAll(".page").forEach((p) => p.classList.toggle("active", p.id === "page-" + tab));
}

async function refresh() {
  if (state.busy) return;
  state.busy = true;
  try {
    if (!window.__TAURI__ || !window.__TAURI__.core) {
      state.serveUp = false;
      $("footer-conn").textContent = "浏览器预览模式（无 Tauri）";
      render();
      return;
    }
    const data = await window.__TAURI__.core.invoke("snapshot");
    if (data && data.ok) {
      state.serveUp = true;
      state.events = Array.isArray(data.events) ? data.events : [];
    } else {
      state.serveUp = false;
      state.events = [];
    }
  } catch (_) {
    state.serveUp = false;
    state.events = [];
  } finally {
    state.busy = false;
    render();
  }
}

document.addEventListener("DOMContentLoaded", () => {
  $("tabs").addEventListener("click", (ev) => {
    const btn = ev.target.closest(".tab");
    if (btn) setTab(btn.dataset.tab);
  });
  $("filter").addEventListener("input", (ev) => { state.filter = ev.target.value; state.selected = null; renderCalls(); });
  $("calls-body").addEventListener("click", (ev) => {
    const tr = ev.target.closest("tr[data-i]");
    if (!tr) return;
    state.selected = Number(tr.dataset.i);
    renderCalls();
  });
  setTab("overview");
  refresh();
  setInterval(refresh, 800);
});
