import "./styles.css";
import { invoke } from "@tauri-apps/api/core";

type Theme = "system" | "dark" | "light";
type CompanionStatus = {
  state: string;
  version: string | null;
  process_id: number | null;
  detail: string;
};
type CaptureStatus = {
  running: boolean;
  capture_id: number;
  physics_state: string;
  udp_state: string;
  physics_samples: number;
  physics_missed_slots: number;
  udp_valid_packets: number;
  udp_other_packets: number;
  throttle: number;
  brake: number;
  gear_raw: number;
  rpm: number;
  speed_kmh: number;
  physics_elapsed_ns: number;
  udp_elapsed_ns: number;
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
          <div class="companion-copy"><div class="companion-state" id="companion-state">STOPPED</div><p id="companion-detail">The local companion is not running. Start it before requesting a read-only AC2014 capture.</p><small id="companion-meta">No process attached</small></div>
          <div class="companion-actions"><button class="action-button primary" id="companion-start">Start companion</button><button class="action-button" id="companion-refresh">Check health</button><button class="action-button danger" id="companion-stop">Stop companion</button></div>
        </section>
        <div class="section-heading"><h2>Live acquisition</h2><span class="muted">READ-ONLY · IN-MEMORY PROTOTYPE</span></div>
        <section class="capture-panel">
          <div class="capture-header"><div><div class="capture-state" id="capture-state">INACTIVE</div><p id="capture-detail">Start the companion, then begin a capture in an active Assetto Corsa 2014 session.</p></div><div class="capture-actions"><button class="action-button primary" id="capture-start" disabled>Start capture</button><button class="action-button danger" id="capture-stop" disabled>Stop capture</button></div></div>
          <div class="source-grid">
            <div class="source-card"><div class="card-top">PHYSICS SHARED MEMORY</div><div class="source-state" id="physics-state">NOT STARTED</div><small>Local\acpmf_physics</small><div class="source-foot" id="physics-foot">No samples received</div></div>
            <div class="source-card"><div class="card-top">UDP REMOTE TELEMETRY</div><div class="source-state" id="udp-state">NOT STARTED</div><small>127.0.0.1:9996 · RTCarInfo</small><div class="source-foot" id="udp-foot">No packets received</div></div>
          </div>
          <div class="capture-metrics">
            <div><small>PHYSICS SAMPLES</small><strong id="metric-physics">0</strong></div>
            <div><small>VALID UDP PACKETS</small><strong id="metric-udp">0</strong></div>
            <div><small>SPEED</small><strong id="metric-speed">— km/h</strong></div>
            <div><small>ENGINE RPM</small><strong id="metric-rpm">—</strong></div>
          </div>
          <div class="capture-inputs"><span>Throttle <strong id="metric-throttle">—</strong></span><span>Brake <strong id="metric-brake">—</strong></span><span>Raw gear <strong id="metric-gear">—</strong></span><span>Missed poll slots <strong id="metric-missed">0</strong></span></div>
          <div class="capture-note">Live values are raw prototype telemetry. No telemetry history is saved; units and channel semantics are not yet validated beyond documented fields.</div>
        </section>
        <div class="section-heading"><h2>Prototype boundaries</h2><span class="muted">CURRENT CAPABILITIES</span></div>
        <div class="status-grid">
          <article class="status-card"><div class="card-top"><span>SIMULATOR LINK</span><span class="card-icon">◉</span></div><div class="metric">AC2014</div><p>Read-only shared-memory and UDP acquisition.</p><div class="card-foot"><span class="status-dot"></span> Capture controls available</div></article>
          <article class="status-card"><div class="card-top"><span>COMPANION IPC</span><span class="card-icon">⌁</span></div><div class="metric" id="ipc-metric">Stopped</div><p>Named-pipe health handshake</p><div class="card-foot" id="ipc-foot">Awaiting start</div></article>
          <article class="status-card"><div class="card-top"><span>TELEMETRY</span><span class="card-icon">⌁</span></div><div class="metric">In memory</div><p>Live counters and latest raw values only.</p><div class="card-foot">Durable recording not implemented</div></article>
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
const captureStartButton = document.querySelector<HTMLButtonElement>("#capture-start")!;
const captureStopButton = document.querySelector<HTMLButtonElement>("#capture-stop")!;
const captureButtons = [captureStartButton, captureStopButton];
const captureStateEl = document.querySelector<HTMLElement>("#capture-state")!;
const captureDetailEl = document.querySelector<HTMLElement>("#capture-detail")!;
let companionReady = false;
let captureRefreshInFlight = false;

function renderCapture(status: CaptureStatus): void {
  captureStateEl.textContent = status.running ? `CAPTURING · SESSION ${status.capture_id}` : "INACTIVE";
  captureDetailEl.textContent = status.running
    ? "Acquisition workers are supervised in memory. This is not a durable recording."
    : "No active capture. Start the companion, then begin a capture in an active Assetto Corsa 2014 session.";
  const set = (id: string, value: string) => { document.querySelector<HTMLElement>(id)!.textContent = value; };
  set("#physics-state", status.physics_state.replaceAll("_", " ").toUpperCase());
  set("#udp-state", status.udp_state.replaceAll("_", " ").toUpperCase());
  set("#physics-foot", `${status.physics_samples.toLocaleString()} samples · ${status.physics_missed_slots.toLocaleString()} missed slots`);
  set("#udp-foot", `${status.udp_valid_packets.toLocaleString()} valid · ${status.udp_other_packets.toLocaleString()} other`);
  set("#metric-physics", status.physics_samples.toLocaleString());
  set("#metric-udp", status.udp_valid_packets.toLocaleString());
  set("#metric-speed", `${status.speed_kmh.toFixed(1)} km/h`);
  set("#metric-rpm", status.rpm.toLocaleString());
  set("#metric-throttle", `${(status.throttle * 100).toFixed(1)}%`);
  set("#metric-brake", `${(status.brake * 100).toFixed(1)}%`);
  set("#metric-gear", String(status.gear_raw));
  set("#metric-missed", status.physics_missed_slots.toLocaleString());
  captureStartButton.disabled = !companionReady || status.running;
  captureStopButton.disabled = !companionReady || !status.running;
}
async function refreshCapture(): Promise<void> {
  if (!companionReady || captureRefreshInFlight || captureButtons.some((button) => button.dataset.busy)) return;
  captureRefreshInFlight = true;
  try {
    const status = await invoke<CaptureStatus>("capture_status");
    renderCapture(status);
  } catch (error) {
    captureDetailEl.textContent = `Capture status unavailable: ${String(error)}`;
  } finally {
    captureRefreshInFlight = false;
  }
}
async function runCaptureAction(action: "capture_start" | "capture_stop"): Promise<void> {
  captureButtons.forEach((button) => { button.disabled = true; button.dataset.busy = "true"; });
  try {
    const status = await invoke<CaptureStatus>(action);
    renderCapture(status);
  } catch (error) {
    captureDetailEl.textContent = String(error);
  } finally {
    captureButtons.forEach((button) => { delete button.dataset.busy; });
    await refreshCapture();
  }
}
captureStartButton.addEventListener("click", () => void runCaptureAction("capture_start"));
captureStopButton.addEventListener("click", () => void runCaptureAction("capture_stop"));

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
  companionReady = status.state === "ready";
  captureStartButton.disabled = !companionReady;
  captureStopButton.disabled = !companionReady;
  if (!companionReady) {
    renderCapture({running:false,capture_id:0,physics_state:"not_started",udp_state:"not_started",physics_samples:0,physics_missed_slots:0,udp_valid_packets:0,udp_other_packets:0,throttle:0,brake:0,gear_raw:0,rpm:0,speed_kmh:0,physics_elapsed_ns:0,udp_elapsed_ns:0});
  } else {
    void refreshCapture();
  }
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
// Refresh the live display at 10 Hz. The in-flight guard prevents overlapping IPC requests.
// Acquisition remains independently scheduled by the companion at its configured target rate.
window.setInterval(() => {
  if (companionReady && !captureButtons.some((button) => button.dataset.busy)) void refreshCapture();
}, 100);
