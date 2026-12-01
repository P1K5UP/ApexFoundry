import "./styles.css";

type Theme = "system" | "dark" | "light";

const app = document.querySelector<HTMLDivElement>("#app");
if (!app) throw new Error("Application root not found");

app.innerHTML = `
  <div class="app-shell">
    <aside class="sidebar">
      <div class="brand">
        <div class="brand-mark">AF</div>
        <div><div class="brand-name">ApexFoundry</div><div class="brand-caption">RACING ENGINEERING</div></div>
      </div>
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
        <div class="connection"><span class="status-dot offline"></span><div><strong>Simulator disconnected</strong><small>Local acquisition unavailable</small></div></div>
        <button class="nav-item" data-view="Settings"><span>⚙</span> Settings</button>
        <div class="version">APEXFOUNDRY · DEVELOPMENT BUILD</div>
      </div>
    </aside>
    <main class="main-content">
      <header class="topbar">
        <div class="breadcrumb">WORKSPACE <span>/</span> <strong id="current-view">Overview</strong></div>
        <div class="topbar-right"><span class="environment-tag">LOCAL ENVIRONMENT</span><button class="theme-button" id="theme-toggle" aria-label="Change theme">◐ <span>System</span></button></div>
      </header>
      <section class="page">
        <div class="page-heading">
          <div><div class="eyebrow">ENGINEERING WORKSPACE</div><h1 id="page-title">Overview</h1><p class="subtitle">Your racing engineering workspace. All systems are currently local.</p></div>
          <div class="build-label"><span class="status-dot"></span> FOUNDATION PROTOTYPE</div>
        </div>
        <div class="welcome-panel">
          <div class="welcome-copy"><div class="eyebrow orange">APEXFOUNDRY / AC2014</div><h2>Precision. Performance. Progress.</h2><p>A unified workspace for vehicle analysis, telemetry and race engineering.</p></div>
          <div class="welcome-mark" aria-hidden="true">AF<span>.</span></div>
        </div>
        <div class="section-heading"><h2>System overview</h2><span class="muted">CURRENT ENVIRONMENT</span></div>
        <div class="status-grid">
          <article class="status-card"><div class="card-top"><span>SIMULATOR LINK</span><span class="card-icon">◉</span></div><div class="metric">Offline</div><p>Assetto Corsa 2014</p><div class="card-foot"><span class="status-dot offline"></span> No active session</div></article>
          <article class="status-card"><div class="card-top"><span>VEHICLE PROFILE</span><span class="card-icon">⌁</span></div><div class="metric">Not loaded</div><p>Vehicle intelligence</p><div class="card-foot">Awaiting vehicle data</div></article>
          <article class="status-card"><div class="card-top"><span>TELEMETRY</span><span class="card-icon">⌁</span></div><div class="metric">No data</div><p>Acquisition and analysis</p><div class="card-foot">No recording in progress</div></article>
          <article class="status-card"><div class="card-top"><span>ENGINEERING CORE</span><span class="card-icon">◇</span></div><div class="metric">Prototype</div><p>Shared Rust core</p><div class="card-foot"><span class="status-dot"></span> Core prototype verified</div></article>
        </div>
        <div class="section-heading lower-heading"><h2>Engineering workspace</h2><span class="muted">FEATURES UNDER DEVELOPMENT</span></div>
        <div class="workspace-grid">
          <article class="workspace-card"><div class="workspace-icon">⌁</div><h3>Live race engineering</h3><p>Session monitoring, driver inputs and live vehicle information.</p><span class="feature-state">NOT CONNECTED</span></article>
          <article class="workspace-card"><div class="workspace-icon">⚙</div><h3>Vehicle intelligence</h3><p>Vehicle configuration, setup parameters and capability analysis.</p><span class="feature-state">UNDER DEVELOPMENT</span></article>
          <article class="workspace-card"><div class="workspace-icon">◎</div><h3>Telemetry analysis</h3><p>Lap comparisons, channel analysis and driver performance.</p><span class="feature-state">UNDER DEVELOPMENT</span></article>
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
  const label = theme[0].toUpperCase() + theme.slice(1);
  if (themeButton) themeButton.innerHTML = `◐ <span>${label}</span>`;
}

themeButton?.addEventListener("click", () => {
  themeIndex = (themeIndex + 1) % themes.length;
  applyTheme(themes[themeIndex]);
});

document.querySelectorAll<HTMLButtonElement>(".nav-item[data-view]").forEach((button) => {
  button.addEventListener("click", () => {
    document.querySelectorAll(".nav-item").forEach((item) => item.classList.remove("active"));
    button.classList.add("active");
    const view = button.dataset.view ?? "Overview";
    document.querySelector("#current-view")!.textContent = view;
    document.querySelector("#page-title")!.textContent = view;
  });
});

applyTheme("system");
