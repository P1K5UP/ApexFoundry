import "./styles.css";
import { invoke } from "@tauri-apps/api/core";

type Theme = "system" | "dark" | "light";
type CompanionStatus = {
  state: string;
  version: string | null;
  process_id: number | null;
  detail: string;
};

const app = document.querySelector<HTMLDivElement>("#app");
if (!app) throw new Error("Application root not found");

app.innerHTML = `
  <div class="app-shell">
    <aside class="sidebar">
      <div class="brand"><div class="brand-mark">AF</div><div><div class="brand-name">ApexFoundry</div><div class="brand-caption">RACING ENGINEERING</div></div></div>
      <div class="nav-label">WORKSPACE</div>
      <nav class="navigation" aria-label="Main navigation">
        <button class="nav-item active" data-view="Overview"><span>◫</span> Overview</button>
        <button class="nav-item" data-view="Live Engineering"><span>◉</span> Live Engineering</button>
        <button class="nav-item" data-view="Telemetry"><span>⌁</span> Telemetry</button>
        <button class="nav-item" data-view="Vehicle Setup"><span>⚙</span> Vehicle Setup</button>
        <button class="nav-item" data-view="Circuits"><span>◎</span> Circuits</button>
        <button class="nav-item" data-view="Reports"><span>▤</span> Reports</button>
      </nav>
      <div class="sidebar-bottom">
        <div class="connection"><span class="status-dot offline" id="sidebar-dot"></span><div><strong id="sidebar-state">Companion stopped</strong><small id="sidebar-detail">Local acquisition unavailable</small></div></div>
        <button class="nav-item" data-view="Settings"><span>⚙</span> Settings</button>
        <div class="version">APEXFOUNDRY · DEVELOPMENT BUILD</div>
      </div>
    </aside>
    <main class="main-content">
      <header class="topbar"><div class="breadcrumb">WORKSPACE <span>/</span> <strong id="current-view">Overview</strong></div><div class="topbar-right"><span class="environment-tag">LOCAL ENVIRONMENT</span><button class="theme-button" id="theme-toggle" aria-label="Change theme">◐ <span>System</span></button></div></header>
      <section class="page">
        <div class="page-heading"><div><div class="eyebrow">ENGINEERING WORKSPACE</div><h1 id="page-title">Overview</h1><p class="subtitle">Local race-engineering systems and acquisition health.</p></div><div class="build-label"><span class="status-dot"></span> FOUNDATION PROTOTYPE</div></div>
        <div class="welcome-panel"><div class="welcome-copy"><div class="eyebrow orange">APEXFOUNDRY / AC2014</div><h2>Precision. Performance. Progress.</h2><p>A unified workspace for vehicle analysis, telemetry and race engineering.</p></div><div class="welcome-mark" aria-hidden="true">AF<span>.</span></div></div>
        <div class="section-heading"><h2>Local companion process</h2><span class="muted">P1 INTEGRATION TEST</span></div>
        <section class="companion-panel">
          <div class="companion-copy"><div class="companion-state" id="companion-state">STOPPED</div><p id="companion-detail">The local companion is not running. Starting it performs a health/version handshake only; simulator capture remains disabled.</p><small id="companion-meta">No process attached</small></div>
          <div class="companion-actions"><button class="action-button primary" id="companion-start">Start companion</button><button class="action-button" id="companion-refresh">Check health</button><button class="action-button danger" id="companion-stop">Stop companion</button></div>
        </section>
        <div class="section-heading"><h2>Prototype boundaries</h2><span class="muted">CURRENT CAPABILITIES</span></div>
        <div class="status-grid">
          <article class="status-card"><div class="card-top"><span>SIMULATOR LINK</span><span class="card-icon">◉</span></div><div class="metric">Not connected</div><p>AC2014 acquisition is not wired into this host.</p><div class="card-foot"><span class="status-dot offline"></span> No session capture</div></article>
          <article class="status-card"><div class="card-top"><span>COMPANION IPC</span><span class="card-icon">⌁</span></div><div class="metric" id="ipc-metric">Stopped</div><p>Named-pipe health handshake</p><div class="card-foot" id="ipc-foot">Awaiting start</div></article>
          <article class="status-card"><div class="card-top"><span>TELEMETRY</span><span class="card-icon">⌁</span></div><div class="metric">Disabled</div><p>No recorder is implemented.</p><div class="card-foot">No recording in progress</div></article>
          <article class="status-card"><div class="card-top"><span>ENGINEERING CORE</span><span class="card-icon">◇</span></div><div class="metric">Prototype</div><p>Shared Rust core</p><div class="card-foot"><span class="status-dot"></span> Core prototype verified</div></article>
        </div>
        <footer class="footer"><span>APEXFOUNDRY · INDEPENDENT PROJECT</span><span>LOCAL-FIRST · PRIVATE BY DEFAULT</span></footer>
      </section>
    </main>
  </div>
`;

const themeButton = document.querySelector<HTMLButtonElement>("#theme-toggle");
const themes: Theme[] = ["system", "dark", "light"];
let themeIndex = 0;
function applyTheme(theme: Theme): void {
  document.documentElement.dataset.theme = theme;
  if (themeButton) themeButton.innerHTML = `◐ <span>${theme[0].toUpperCase() + theme.slice(1)}</span>`;
}
themeButton?.addEventListener("click", () => { themeIndex = (themeIndex + 1) % themes.length; applyTheme(themes[themeIndex]); });

document.querySelectorAll<HTMLButtonElement>(".nav-item[data-view]").forEach((button) => {
  button.addEventListener("click", () => {
    document.querySelectorAll(".nav-item").forEach((item) => item.classList.remove("active"));
    button.classList.add("active");
    const view = button.dataset.view ?? "Overview";
    document.querySelector("#current-view")!.textContent = view;
    document.querySelector("#page-title")!.textContent = view;
  });
});

const stateEl = document.querySelector<HTMLElement>("#companion-state")!;
const detailEl = document.querySelector<HTMLElement>("#companion-detail")!;
const metaEl = document.querySelector<HTMLElement>("#companion-meta")!;
const ipcMetric = document.querySelector<HTMLElement>("#ipc-metric")!;
const ipcFoot = document.querySelector<HTMLElement>("#ipc-foot")!;
const sidebarState = document.querySelector<HTMLElement>("#sidebar-state")!;
const sidebarDetail = document.querySelector<HTMLElement>("#sidebar-detail")!;
const sidebarDot = document.querySelector<HTMLElement>("#sidebar-dot")!;
const actionButtons = [...document.querySelectorAll<HTMLButtonElement>(".companion-actions button")];

function renderCompanion(status: CompanionStatus): void {
  const label = status.state.toUpperCase();
  stateEl.textContent = label;
  detailEl.textContent = status.detail;
  metaEl.textContent = [status.version ? `Version ${status.version}` : null, status.process_id ? `PID ${status.process_id}` : null].filter(Boolean).join(" · ") || "No process attached";
  ipcMetric.textContent = label;
  ipcFoot.textContent = status.version ? `Protocol v1 · Companion ${status.version}` : status.detail;
  sidebarState.textContent = status.state === "ready" ? "Companion ready" : `Companion ${status.state}`;
  sidebarDetail.textContent = status.detail;
  sidebarDot.classList.toggle("offline", status.state !== "ready");
}
async function runAction(action: "companion_start" | "companion_status" | "companion_shutdown"): Promise<void> {
  actionButtons.forEach((button) => { button.disabled = true; });
  try {
    const status = await invoke<CompanionStatus>(action);
    renderCompanion(status);
  } catch (error) {
    detailEl.textContent = String(error);
    stateEl.textContent = "ERROR";
    ipcMetric.textContent = "Error";
    ipcFoot.textContent = String(error);
  } finally {
    actionButtons.forEach((button) => { button.disabled = false; });
  }
}
document.querySelector("#companion-start")?.addEventListener("click", () => void runAction("companion_start"));
document.querySelector("#companion-refresh")?.addEventListener("click", () => void runAction("companion_status"));
document.querySelector("#companion-stop")?.addEventListener("click", () => void runAction("companion_shutdown"));
applyTheme("system");
void runAction("companion_status");
window.setInterval(() => {
  if (!actionButtons.some((button) => button.disabled)) void runAction("companion_status");
}, 3000);
