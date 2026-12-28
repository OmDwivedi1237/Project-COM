import { type ReactNode, useEffect } from "react";
import { Link, NavLink } from "react-router";
import type { CanvasInfo } from "../api-types/CanvasInfo.ts";
import type { Health } from "../api-types/Health.ts";
import { useCaller } from "./caller.ts";
import { Icon } from "./Icon.tsx";
import { StatusLine } from "./StatusLine.tsx";
import { TitleBar } from "./TitleBar.tsx";
import { type Loaded, refreshAll, useApi } from "./use-api.ts";

const REFRESH_WHILE_SYNCING_MS = 2_000;

/** What is around every screen. `body` is the grid of these parts. */
export function AppShell({ health, children }: { health: Loaded<Health>; children: ReactNode }) {
  const caller = useCaller();
  const canvas = useApi<CanvasInfo>("/api/canvas").data?.connection;
  const isSyncing = canvas?.is_syncing;
  useEffect(() => {
    if (!isSyncing) return;
    const timer = setInterval(refreshAll, REFRESH_WHILE_SYNCING_MS);
    return () => {
      clearInterval(timer);
      void refreshAll();
    };
  }, [isSyncing]);
  return (
    <>
      <a className="skip" href="#content">
        Skip to content
      </a>
      {caller === "window" && <TitleBar />}
      <nav className="nav" aria-label="Main">
        <NavLink to="/courses">
          <Icon name="courses" />
          Courses
        </NavLink>
        <NavLink className="nav-end" to="/settings">
          <Icon name="settings" />
          Settings
        </NavLink>
        {canvas && !canvas.is_problem && (
          <Link className="nav-end desktop-only" to="/settings">
            <Icon name="sync" />
            {canvas.words}
          </Link>
        )}
      </nav>
      <main id="content" tabIndex={-1}>
        <StatusLine health={health} canvas={canvas} />
        {children}
      </main>
    </>
  );
}
