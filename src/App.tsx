import { useState } from "react";
import "./App.css";
import Home from "./pages/Home";
import Backup from "./pages/Backup";
import Restore from "./pages/Restore";
import Inspect from "./pages/Inspect";

export type View = "home" | "backup" | "restore" | "inspect";

export default function App() {
  const [view, setView] = useState<View>("home");

  return (
    <div className="app">
      <header className="topbar">
        <div className="brand" onClick={() => setView("home")}>
          <span className="logo">EM</span>
          <div className="brand-text">
            <span className="brand-title">Env Migrator</span>
            <span className="brand-sub">Windows 环境迁移助手</span>
          </div>
        </div>
        <nav className="tabs">
          <button className={view === "backup" ? "active" : ""} onClick={() => setView("backup")}>
            备份
          </button>
          <button className={view === "restore" ? "active" : ""} onClick={() => setView("restore")}>
            还原
          </button>
          <button className={view === "inspect" ? "active" : ""} onClick={() => setView("inspect")}>
            查看
          </button>
        </nav>
      </header>
      <main className="content">
        {view === "home" && <Home onNavigate={setView} />}
        {view === "backup" && <Backup />}
        {view === "restore" && <Restore />}
        {view === "inspect" && <Inspect />}
      </main>
    </div>
  );
}
