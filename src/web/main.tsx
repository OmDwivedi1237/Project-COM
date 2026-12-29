import { createRoot } from "react-dom/client";
import { BrowserRouter, Navigate, Route, Routes } from "react-router";
import type { Health } from "./api-types/Health.ts";
import type { Me } from "./api-types/Me.ts";
import { ChooseCourses } from "./canvas/ChooseCourses.tsx";
import { Courses } from "./canvas/Courses.tsx";
import { AppShell } from "./core/AppShell.tsx";
import { callApi } from "./core/call-api.ts";
import { CallerContext, LIKELY_CALLER } from "./core/caller.ts";
import { ErrorBoundary } from "./core/ErrorBoundary.tsx";
import { useApi } from "./core/use-api.ts";
import { Settings } from "./settings/Settings.tsx";
import "./core/styles.css";
import "./core/screens.css";

// The tests of the real window call routes through this. The installer build leaves the line out.
if (import.meta.env.MODE === "window-test") Object.assign(window, { callApi });

function App() {
  const me = useApi<Me>("/api/me");
  const health = useApi<Health>("/api/health");
  return (
    <CallerContext value={me.data?.caller ?? LIKELY_CALLER}>
      <AppShell health={health}>
        <Routes>
          <Route path="/settings" element={<Settings health={health} />} />
          <Route path="/courses" element={<Courses />} />
          <Route path="/courses/choose" element={<ChooseCourses />} />
          <Route path="*" element={<Navigate to="/courses" replace />} />
        </Routes>
      </AppShell>
    </CallerContext>
  );
}

// Into `body` itself, because it is the grid of the shell.
createRoot(document.body).render(
  <BrowserRouter>
    <ErrorBoundary>
      <App />
    </ErrorBoundary>
  </BrowserRouter>,
);
