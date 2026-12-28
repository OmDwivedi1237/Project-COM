import type { Health } from "../api-types/Health.ts";
import type { PcSettings } from "../api-types/PcSettings.ts";
import type { Settings as SettingsData } from "../api-types/Settings.ts";
import { CanvasSettings } from "../canvas/ReplaceToken.tsx";
import { ActionButton } from "../core/ActionButton.tsx";
import { useCaller } from "../core/caller.ts";
import { ReadProblem } from "../core/Problem.tsx";
import { type Loaded, useApi } from "../core/use-api.ts";
import { BackupSettings } from "./BackupSettings.tsx";
import { DataSettings } from "./DataSettings.tsx";
import { PhoneSettings } from "./PhoneSettings.tsx";
import { RowAnswer, useChange } from "./use-change.tsx";

export function Settings({ health }: { health: Loaded<Health> }) {
  const isWindow = useCaller() === "window";
  const settings = useApi<SettingsData>("/api/settings");
  return (
    <>
      {/* If the whole app doesn't answer, the status line says it. */}
      {settings.error && !health.error && (
        <ReadProblem loaded={settings} role="alert">
          Your settings can't be read.
        </ReadProblem>
      )}
      <div className="page">
        <title>Settings - Project COM</title>
        <header className="page-head">
          <div>
            <h1>Settings</h1>
            <p>{isWindow ? "Changes are saved at once." : "Phone access can only be changed in the app on your PC."}</p>
          </div>
        </header>
        <div className="column">
          <CanvasSettings />
          {health.data && (
            <ThisPc title={isWindow ? "This PC" : "Your PC"} version={health.data.version} pc={settings.data?.pc} />
          )}
          {settings.data?.phone && <PhoneSettings phone={settings.data.phone} />}
          {settings.data?.backup && <BackupSettings backup={settings.data.backup} ages={health.data?.backups ?? []} />}
          {settings.data?.backup && (
            <DataSettings ages={health.data?.backups ?? []} copies={settings.data.backup.saved_copies} />
          )}
          {settings.loading && (
            <div role="status" aria-label="Loading your settings">
              <div className="waiting" />
              <div className="waiting" />
            </div>
          )}
        </div>
      </div>
    </>
  );
}

function ThisPc({ title, version, pc }: { title: string; version: string; pc: PcSettings | null | undefined }) {
  const { problem, result, change } = useChange();
  return (
    <section aria-labelledby="this-pc-title">
      <h2 id="this-pc-title">{title}</h2>
      <ul className="rows">
        {pc && (
          <li>
            <div>
              <b>Start with Windows</b>
              <small>{pc.starts_with_windows ? "On, in the background after you sign in" : "Off"}</small>
            </div>
            <ActionButton
              onPress={() =>
                change(
                  "/api/settings/autostart",
                  { is_on: !pc.starts_with_windows },
                  pc.starts_with_windows ? "The app no longer starts with Windows." : "The app starts with Windows.",
                )
              }
            >
              {pc.starts_with_windows ? "Turn off" : "Turn on"}
              <span className="sr-only"> starting with Windows</span>
            </ActionButton>
            <RowAnswer problem={problem} result={result} />
          </li>
        )}
        {pc && (
          <li>
            <div>
              <b>Where your data is</b>
              <small>
                In the folder {pc.data_folder}. If you uninstall the app, this folder stays, and so do the logins that
                Windows keeps for it. To remove them too, use "Delete everything" first.
              </small>
            </div>
          </li>
        )}
        <li>
          <div>
            <b>Project COM</b>
            <small>Version {version}</small>
          </div>
        </li>
      </ul>
    </section>
  );
}
