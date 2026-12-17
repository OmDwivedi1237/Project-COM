import { useEffect, useRef, useState } from "react";
import type { Db } from "./db/db";
import { getDb } from "./db/open";
import { getSetting } from "./db/repo";
import { canvasReady, loadConfig, type AppConfig } from "./lib/config";
import { afterChange, runSync } from "./app/actions";
import { isTauri } from "./platform/env";
import { AppProvider, describeChange, useApp } from "./ui/AppContext";
import { CalendarScreen } from "./ui/CalendarScreen";
import { CoursesScreen } from "./ui/CoursesScreen";
import { ChatScreen } from "./ui/ChatScreen";
import { SetupScreen } from "./ui/SetupScreen";
import { CheckinModal } from "./ui/CheckinModal";

type Tab = "plan" | "courses" | "chat" | "setup";
const TABS: { id: Tab; label: string }[] = [
  { id: "plan", label: "Plan" },
  { id: "courses", label: "Courses" },
  { id: "chat", label: "Chat" },
  { id: "setup", label: "Setup" },
];

export default function App() {
  const [boot, setBoot] = useState<{ db: Db; cfg: AppConfig } | { error: string } | null>(null);
  useEffect(() => {
    (async () => {
      try {
        const db = await getDb();
        setBoot({ db, cfg: await loadConfig(db) });
      } catch (e) {
        setBoot({ error: (e as Error).message });
      }
    })();
  }, []);
  if (!boot) return <div className="boot">Loading…</div>;
  if ("error" in boot) return <div className="boot error">Failed to start: {boot.error}</div>;
  return (
    <AppProvider db={boot.db} initialCfg={boot.cfg}>
      <Shell />
    </AppProvider>
  );
}

const SYNC_EVERY_MS = 6 * 3600_000;

function Shell() {
  const { db, cfg, busy, toasts, run, toast } = useApp();
  const [tab, setTab] = useState<Tab>(canvasReady(cfg) ? "plan" : "setup");
  const started = useRef(false);

  // On launch: sync Canvas if stale, otherwise just re-plan (this also schedules the next ~3 days of phone pings).
  useEffect(() => {
    if (started.current) return;
    started.current = true;
    (async () => {
      if (!canvasReady(cfg)) return;
      const last = await getSetting(db, "last_sync");
      const stale = !last || Date.now() - new Date(last).getTime() > SYNC_EVERY_MS;
      const r = await run(stale ? "Syncing Canvas…" : "Updating plan…", async () =>
        stale ? (await runSync(db, cfg)).change : afterChange(db, cfg),
      );
      if (r && (r.replan.added.length || r.replan.removed.length || r.notify?.errors.length)) toast(describeChange(r));
    })();
  }, [db, cfg, run, toast]);

  return (
    <div className="app">
      <header className="topbar">
        <div className="brand">Project COM <span className="tag">alpha</span></div>
        <nav>
          {TABS.map((t) => (
            <button key={t.id} className={tab === t.id ? "active" : ""} onClick={() => setTab(t.id)}>
              {t.label}
            </button>
          ))}
        </nav>
        <div className="busy">{busy && <><span className="spinner" /> {busy}</>}</div>
      </header>
      {!isTauri() && (
        <div className="banner">
          Browser preview mode: data and secrets live in this browser's localStorage, and real Canvas calls are blocked by CORS.
          Use <code>npm run tauri dev</code> for the real app (or <code>npm run mock</code> to try it against fake data).
        </div>
      )}
      <main>
        {tab === "plan" && <CalendarScreen />}
        {tab === "courses" && <CoursesScreen />}
        {tab === "chat" && <ChatScreen />}
        {tab === "setup" && <SetupScreen />}
      </main>
      <CheckinModal />
      <div className="toasts">
        {toasts.slice(-4).map((t) => (
          <div key={t.id} className={`toast ${t.kind}`}>{t.text}</div>
        ))}
      </div>
    </div>
  );
}
