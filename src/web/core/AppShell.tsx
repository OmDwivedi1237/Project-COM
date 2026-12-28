import type { ReactNode } from "react";
import { NavLink } from "react-router";
import type { Health } from "../api-types/Health.ts";
import { useCaller } from "./caller.ts";
import { Icon } from "./Icon.tsx";
import { StatusLine } from "./StatusLine.tsx";
import { TitleBar } from "./TitleBar.tsx";
import type { Loaded } from "./use-api.ts";

/** What is around every screen. `body` is the grid of these parts. */
export function AppShell({ health, children }: { health: Loaded<Health>; children: ReactNode }) {
  const caller = useCaller();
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
      </nav>
      <main id="content" tabIndex={-1}>
        <StatusLine health={health} />
        {children}
      </main>
    </>
  );
}
