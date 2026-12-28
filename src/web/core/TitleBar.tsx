import { isTauri } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { useSyncExternalStore } from "react";

/** The window has no frame of its own. Dragging works everywhere but on the buttons. */
export function TitleBar() {
  return (
    <header className="titlebar" data-tauri-drag-region="deep">
      <span className="app-name">Project COM</span>
      {isTauri() && <WindowButtons />}
    </header>
  );
}

/** Asking the window itself would need a sixth permission. Maximized, it leaves the bottom line of the screen free. */
const fillsScreen = () => innerWidth >= screen.availWidth - 1 && innerHeight >= screen.availHeight - 1;

function watchSize(tell: () => void) {
  window.addEventListener("resize", tell);
  return () => window.removeEventListener("resize", tell);
}

/** Not in the tab order: Windows has its own keys for these, such as Alt F4. */
function WindowButtons() {
  const own = getCurrentWindow();
  const isMaximized = useSyncExternalStore(watchSize, fillsScreen);
  return (
    <div className="window-buttons">
      <button type="button" aria-label="Minimize" tabIndex={-1} onClick={() => own.minimize()}>
        <svg viewBox="0 0 10 10" aria-hidden="true">
          <path d="M0 5h10" />
        </svg>
      </button>
      <button
        type="button"
        aria-label={isMaximized ? "Restore" : "Maximize"}
        tabIndex={-1}
        onClick={() => own.toggleMaximize()}
      >
        <svg viewBox="0 0 10 10" aria-hidden="true">
          {isMaximized ? (
            <path d="M.5 2.5h7v7h-7zM2.5 2.5v-2h7v7h-2" />
          ) : (
            <rect x=".5" y=".5" width="9" height="9" rx="1" />
          )}
        </svg>
      </button>
      <button type="button" aria-label="Close" tabIndex={-1} onClick={() => own.close()}>
        <svg viewBox="0 0 10 10" aria-hidden="true">
          <path d="m0 0 10 10M10 0 0 10" />
        </svg>
      </button>
    </div>
  );
}
