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

const state = { tab: "overview", events: [], serveUp: false, filter: "", filterStatus: "all", selected: null, busy: false, lastFirst: "" };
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
  $("st-serve").textContent = state.serveUp ? "在线" : "离线";
  $("st-serve").style.color = state.serveUp ? "var(--green)" : "var(--coral)";
  $("st-policy").textContent = "只读观察";
  $("st-events").textContent = state.events.length;
}

function sparkline(color) {
  const pts = state.events.slice(-20);
  if (pts.length < 2) return "";
  const max = Math.max(...pts.map((e) => Number(e.duration_ms) || 1), 1);
  const d = pts.map((e, i) => {
    const x = (i / (pts.length - 1)) * 80 + 2;
    const y = 26 - (Number(e.duration_ms) / max) * 20;
    return `${i ? "L" : "M"}${x.toFixed(1)},${y.toFixed(1)}`;
  }).join(" ");
  return `<svg viewBox="0 0 84 30" fill="none"><path d="${d}" stroke="${color}" stroke-width="1.55" stroke-linecap="round" stroke-linejoin="round" opacity=".9"/></svg>`;
}

function renderKpi() {
  const s = stats();
  const rate = s.calls ? (s.ok * 100 / s.calls).toFixed(1) : "100.0";
  const cards = [
    ["调用总数", s.calls, "本次会话", "var(--cyan)", sparkline("#4cc2ff")],
    ["成功率", rate + "%", `${s.ok} 成功 / ${s.failed} 失败`, "var(--green)", sparkline("#4fd18b")],
    ["平均耗时", s.avg + " ms", `峰值 ${s.max} ms`, "var(--amber)", sparkline("#f4b446")],
    ["拒绝", s.denied, "权限或白名单", "var(--coral)", sparkline("#ff6a5c")],
  ];
  $("kpi-grid").innerHTML = cards.map(([label, value, sub, color, line]) =>
    `<div class="kpi" style="--accent:${color}"><div class="label">${label}</div><div class="value">${value}</div><div class="sub">${sub}</div>${line}</div>`
  ).join("");
}

function renderChart() {
  const svg = $("chart");
  const pts = state.events.slice(-30);
  $("chart-empty").classList.toggle("hide", pts.length > 0);
  svg.innerHTML = "";
  if (!pts.length) return;
  const w = 700, h = 180, pad = 12;
  const max = Math.max(...pts.map((e) => Number(e.duration_ms) || 1), 1);
  const x = (i) => pad + (i / Math.max(1, pts.length - 1)) * (w - pad * 2);
  const y = (v) => h - pad - (v / max) * (h - pad * 2);
  const line = pts.map((e, i) => `${i ? "L" : "M"}${x(i).toFixed(1)},${y(Number(e.duration_ms) || 0).toFixed(1)}`).join(" ");
  const area = `${line} L${x(pts.length - 1).toFixed(1)},${h - pad} L${x(0).toFixed(1)},${h - pad} Z`;
  const grid = [0.25, 0.5, 0.75].map((r) => `<line x1="${pad}" x2="${w - pad}" y1="${(h * r).toFixed(0)}" y2="${(h * r).toFixed(0)}" stroke="#1c2531" stroke-width="1"/>`).join("");
  const dots = pts.map((e, i) =>
    `<circle cx="${x(i).toFixed(1)}" cy="${y(Number(e.duration_ms) || 0).toFixed(1)}" r="2.8" fill="${e.ok ? "#4fd18b" : e.error_class === "denied" ? "#f4b446" : "#ff6a5c"}" stroke="#0f141b" stroke-width="1.5"/>`
  ).join("");
  svg.innerHTML = `<defs><linearGradient id="area" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#4cc2ff" stop-opacity=".18"/><stop offset="1" stop-color="#4cc2ff" stop-opacity="0"/></linearGradient></defs>${grid}<path d="${area}" fill="url(#area)"/><path d="${line}" fill="none" stroke="#4cc2ff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>${dots}<text x="${pad}" y="12" fill="#4f5b6c" font-size="9">峰值 ${max} ms</text><text x="${pad}" y="${h - 1}" fill="#4f5b6c" font-size="9">最近 ${pts.length} 次调用</text>`;
}

function renderHeat() {
  const counts = new Map();
  for (const e of state.events) counts.set(e.tool, (counts.get(e.tool) || 0) + 1);
  const list = [...counts.entries()].sort((a, b) => b[1] - a[1]).slice(0, 6);
  const max = Math.max(...list.map((x) => x[1]), 1);
  $("tool-heat").innerHTML = list.length
    ? list.map(([name, n]) => `<div class="heat-row"><span>${esc(name)}</span><div class="heat-bar"><i style="width:${(n / max * 100).toFixed(0)}%"></i></div><b>${n}</b></div>`).join("")
    : '<div class="empty-inline">暂无调用</div>';
}

function renderOverview() {
  renderKpi();
  renderChart();
  renderStatus();
  renderHeat();
  const recent = state.events.slice(-12).reverse();
  $("recent-body").innerHTML = recent.map((e) =>
    `<tr><td class="time">${timeOf(e.ts)}</td><td class="tool">${esc(e.tool)}</td><td>${status(e)}</td><td>${e.duration_ms} ms</td><td class="args">${esc(e.args || "—")}</td></tr>`
  ).join("");
  $("recent-empty").classList.toggle("show", recent.length === 0);
}

function renderTools() {
  const last = lastByTool();
  $("tools-body").innerHTML = TOOLS.map(([name, kind, desc]) => {
    const e = last.get(name);
    return `<tr><td class="tool">${esc(name)}</td><td>${danger(kind)}</td><td>${esc(desc)}</td>` +
      `<td>${e ? status(e) : '<span class="chip muted">未调用</span>'}</td><td>${e ? e.duration_ms + " ms" : "—"}</td></tr>`;
  }).join("");
}

function filteredEvents() {
  const q = state.filter.trim().toLowerCase();
  return state.events.slice().reverse().filter((e) => {
    if (state.filterStatus === "ok" && !e.ok) return false;
    if (state.filterStatus === "denied" && e.error_class !== "denied") return false;
    if (state.filterStatus === "bad" && (e.ok || e.error_class === "denied")) return false;
    return !q || String(e.tool).toLowerCase().includes(q) || String(e.args || "").toLowerCase().includes(q);
  }).slice(0, 400);
}

function renderCalls() {
  const list = filteredEvents();
  $("call-count").textContent = list.length + " 条";
  if (state.selected == null && list.length) state.selected = 0;
  $("calls-body").innerHTML = list.map((e, i) =>
    `<tr data-i="${i}" class="${i === 0 ? "latest" : ""}"><td class="time">${timeOf(e.ts)}</td><td class="tool">${esc(e.tool)}</td><td class="args">${esc(e.args || "—")}</td><td>${status(e)}</td><td>${e.duration_ms} ms</td><td>${e.code}</td></tr>`
  ).join("");
  $("calls-empty").classList.toggle("show", list.length === 0);
  const d = $("detail");
  if (state.selected == null || !list[state.selected]) {
    d.innerHTML = '<div class="empty-inline">选择一条调用查看详情</div>';
    return;
  }
  const e = list[state.selected];
  d.innerHTML = `<h3>调用详情 ${status(e)}</h3><div class="kv"><b>工具</b><span>${esc(e.tool)}</span><b>参数</b><span>${esc(e.args || "—")}</span><b>耗时</b><span>${e.duration_ms} ms</span><b>退出码</b><span>${e.code}</span><b>错误</b><span>${esc(e.error_class || "—")}</span><b>时间</b><span>${esc(e.ts)}</span></div>`;
}
function renderPermissions() {
  $("allow-list").innerHTML = ALLOWED.map((x) => `<div><code>${esc(x)}</code><span class="chip ok">允许</span></div>`).join("");
}

function render() {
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
  const win = () => window.__TAURI__ && window.__TAURI__.window && window.__TAURI__.window.getCurrentWindow ? window.__TAURI__.window.getCurrentWindow() : null;
  $("win-min").addEventListener("click", () => { const w = win(); if (w) w.minimize(); });
  $("win-max").addEventListener("click", () => { const w = win(); if (w) w.toggleMaximize(); });
  $("win-close").addEventListener("click", () => { const w = win(); if (w) w.close(); });
  $("tabs").addEventListener("click", (ev) => {
    const btn = ev.target.closest(".tab");
    if (btn) setTab(btn.dataset.tab);
  });
  $("filters").addEventListener("click", (ev) => {
    const btn = ev.target.closest(".filter");
    if (!btn) return;
    state.filterStatus = btn.dataset.status;
    document.querySelectorAll(".filter").forEach((b) => b.classList.toggle("active", b === btn));
    state.selected = null;
    renderCalls();
  });
  $("filter").addEventListener("input", (ev) => { state.filter = ev.target.value; state.selected = null; renderCalls(); });
  $("calls-body").addEventListener("click", (ev) => {
    const tr = ev.target.closest("tr[data-i]");
    if (!tr) return;
    state.selected = Number(tr.dataset.i);
    renderCalls();
  });
  document.querySelectorAll("[data-go]").forEach((b) => b.addEventListener("click", () => setTab(b.dataset.go)));
  window.addEventListener("keydown", (ev) => {
    if (ev.ctrlKey && ev.key.toLowerCase() === "f") {
      ev.preventDefault();
      setTab("calls");
      const input = $("filter");
      if (input) { input.focus(); input.select(); }
      return;
    }
    if (ev.ctrlKey && ["1", "2", "3", "4"].includes(ev.key)) {
      ev.preventDefault();
      setTab(["overview", "tools", "calls", "permissions"][Number(ev.key) - 1]);
      return;
    }
    if (ev.key === "Escape" && document.activeElement === $("filter")) {
      state.filter = ""; $("filter").value = ""; state.selected = null; renderCalls(); $("filter").blur();
    }
  });
  setTab("overview");
  refresh();
  setInterval(refresh, 800);
});
