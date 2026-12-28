import { type RefObject, useId, useRef, useState } from "react";
import type { BackupAge } from "../api-types/BackupAge.ts";
import type { BackupSettings as BackupState } from "../api-types/BackupSettings.ts";
import type { FoundBackup } from "../api-types/FoundBackup.ts";
import { ActionButton } from "../core/ActionButton.tsx";
import { Icon } from "../core/Icon.tsx";
import { showLocalMoment } from "../core/show-time.ts";
import { useApi } from "../core/use-api.ts";
import { ChangeProblem, focusOnce, type Row, RowAnswer, RowButton, useChange, useRowWithPart } from "./use-change.tsx";

export const RESTARTS = "The app restarts now and opens again by itself.";
/** Not a path, so it can't be one of the list. */
const ANOTHER_FOLDER = "another";

type HeadingRef = RefObject<HTMLHeadingElement | null>;

export function BackupSettings({ backup, ages }: { backup: BackupState; ages: BackupAge[] }) {
  const heading: HeadingRef = useRef(null);
  return (
    <section aria-labelledby="backup-title">
      <h2 id="backup-title" ref={heading} tabIndex={-1}>
        Backups
      </h2>
      <ul className="rows">
        <OnThisPc age={ages.find((age) => !age.is_second)} />
        <SecondFolder folder={backup.second_folder} age={ages.find((age) => age.is_second)} heading={heading} />
        <Restore restoredAt={backup.restored_at} oldData={backup.old_data} heading={heading} />
      </ul>
      <MissingSecrets labels={backup.missing_secrets} />
    </section>
  );
}

function OnThisPc({ age }: { age: BackupAge | undefined }) {
  const row = useChange();
  return (
    <li>
      <div>
        <b>On this PC</b>
        <LastBackup age={age} />
      </div>
      <div className="actions">
        <ActionButton
          busyWords="Backing up..."
          onPress={() => row.change("/api/backups/now", {}, "The backup is made.")}
        >
          Back up now
        </ActionButton>
        <ActionButton
          busyWords="Opening..."
          onPress={() => row.change("/api/open", { folder: "backups" }, "The folder is open.")}
        >
          Open the folder<span className="sr-only"> with the backups</span>
        </ActionButton>
      </div>
      <RowAnswer {...row} />
    </li>
  );
}

type SecondFolderProps = { folder: string | null; age: BackupAge | undefined; heading: HeadingRef };

function SecondFolder({ folder, age, heading }: SecondFolderProps) {
  const row = useRowWithPart(heading);
  const stop = () => {
    // Else an error would stand at the field of the part, which has nothing to do with it.
    if (row.isOpen) row.toggle();
    return row.change(
      "/api/backups/second-folder",
      { path: null },
      "There is no second folder now. The backups in it stay there.",
      row.close,
    );
  };
  return (
    <li>
      <div>
        <b>Second folder</b>
        {folder ? (
          <>
            <LastBackup age={age} />
            <small>In {folder}</small>
          </>
        ) : (
          <small>None. If this PC breaks, its backups are gone too.</small>
        )}
      </div>
      <div className="actions">
        <RowButton isBusy={row.isBusy} isExpanded={row.isOpen} onPress={row.toggle}>
          {folder ? "Change" : "Choose a folder"}
          <span className="sr-only"> for a second backup</span>
        </RowButton>
        {folder && (
          <ActionButton isOff={row.isBusy} onPress={stop}>
            Stop using it
          </ActionButton>
        )}
      </div>
      <RowAnswer {...row} />
      {row.isOpen && <ChooseSecondFolder row={row} folder={folder} />}
    </li>
  );
}

type RestoreProps = { restoredAt: string | null; oldData: string[]; heading: HeadingRef };

export function Restore({ restoredAt, oldData, heading }: RestoreProps) {
  const row = useRowWithPart(heading);
  return (
    <li>
      <div>
        <b>Restore a backup</b>
        <small>
          {restoredAt ? (
            <span>
              Last restored <Moment at={restoredAt} />
            </span>
          ) : (
            "Goes back to an earlier day"
          )}
        </small>
        {oldData.map((folder) => (
          <small key={folder}>Old data is still in {folder}. It holds course data and scores.</small>
        ))}
      </div>
      <RowButton isBusy={row.isBusy} isExpanded={row.isOpen} onPress={row.toggle}>
        Choose a backup
      </RowButton>
      <RowAnswer {...row} />
      {row.isOpen && <ChooseBackup row={row} />}
    </li>
  );
}

export function Moment({ at }: { at: string }) {
  return <time dateTime={at}>{showLocalMoment(at)}</time>;
}

function LastBackup({ age }: { age: BackupAge | undefined }) {
  if (!age) return null; // not read yet
  if (!age.last_good_at) return <small>No backup yet</small>;
  const moment = <Moment at={age.last_good_at} />;
  if (!age.is_late)
    return (
      <small>
        <span>Last backup {moment}</span>
      </small>
    );
  return (
    <small className="urgent">
      <Icon name="alert" />
      <span>The last backup is from {moment}</span>
    </small>
  );
}

function MissingSecrets({ labels }: { labels: string[] | null }) {
  if (labels?.length === 0) return null;
  return (
    <p>
      {labels
        ? `Missing on this PC: ${labels.join(", ")}. No backup holds passwords or tokens, so enter them again.`
        : "Windows didn't open its store for passwords, so the app can't say whether one is missing."}
    </p>
  );
}

function ChooseSecondFolder({ row, folder }: { row: Row; folder: string | null }) {
  const [path, setPath] = useState(folder ?? "");
  const id = useId();
  return (
    <div className="fields">
      <div className="field">
        <label htmlFor={id}>Folder for the second backup</label>
        <input
          className="input"
          id={id}
          ref={focusOnce}
          value={path}
          onChange={(event) => setPath(event.target.value)}
          aria-describedby={`${id}-help ${id}-problem`}
          aria-invalid={row.problem ? true : undefined}
          placeholder="D:\Backups"
          spellCheck={false}
        />
        <p id={`${id}-help`}>
          It will hold all your course data and scores. Whoever can open this folder can read them, also in a cloud
          drive. Take one on another drive, or one that a cloud drive copies. Use a folder of its own for each PC. Two
          PCs in one folder delete each other's backups.
        </p>
      </div>
      <ChangeProblem words={row.problem} id={`${id}-problem`} />
      <div className="actions">
        <ActionButton
          busyWords="Backing up..."
          onPress={() => row.change("/api/backups/second-folder", { path }, "The second backup is made.", row.close)}
        >
          Use this folder
        </ActionButton>
        <RowButton isBusy={row.isBusy} onPress={row.cancel}>
          Cancel
        </RowButton>
      </div>
    </div>
  );
}

function ChooseBackup({ row }: { row: Row }) {
  const found = useApi<FoundBackup[]>("/api/backups");
  const [choice, setChoice] = useState<string>();
  const [typed, setTyped] = useState("");
  const id = useId();
  const cancel = (
    <RowButton isBusy={row.isBusy} onPress={row.cancel}>
      Cancel
    </RowButton>
  );
  if (!found.data) {
    return (
      <div className="fields">
        {found.error ? (
          <ChangeProblem words={`The list of backups can't be read. ${found.error}`} />
        ) : (
          <div role="status" aria-label="Loading your backups">
            <div className="waiting" />
          </div>
        )}
        <div className="actions">{cancel}</div>
      </div>
    );
  }
  const chosen = choice ?? found.data[0]?.path ?? ANOTHER_FOLDER;
  const path = chosen === ANOTHER_FOLDER ? typed : chosen;
  return (
    <div className="fields">
      <div className="field">
        <label htmlFor={id}>Backup</label>
        <select
          className="input"
          id={id}
          ref={focusOnce}
          value={chosen}
          onChange={(event) => setChoice(event.target.value)}
          aria-describedby={`${id}-problem`}
        >
          {found.data.map((backup) => (
            <option key={backup.path} value={backup.path}>
              {showLocalMoment(backup.made_at)}
              {backup.is_second && ", from your second folder"}
            </option>
          ))}
          <option value={ANOTHER_FOLDER}>Another folder</option>
        </select>
      </div>
      {chosen === ANOTHER_FOLDER && (
        <div className="field">
          <label htmlFor={`${id}-path`}>Folder of the backup</label>
          <input
            className="input"
            id={`${id}-path`}
            value={typed}
            onChange={(event) => setTyped(event.target.value)}
            aria-describedby={`${id}-help ${id}-problem`}
            aria-invalid={row.problem ? true : undefined}
            spellCheck={false}
          />
          <p id={`${id}-help`}>
            The one with a date as its name, such as D:\Backups\study-app-backups\2026-10-06T12-00-00Z.
          </p>
        </div>
      )}
      <p>
        Everything in the app goes back to the moment of this backup, also your settings, and what you did after it is
        gone. Phone access is off after that, and the second folder stays as it is now.
      </p>
      <p>
        The app first makes a backup of now, so you can come back. If it can't save everything, it keeps the old data
        and shows here where it is. Then it restarts.
      </p>
      <ChangeProblem words={row.problem} id={`${id}-problem`} />
      <div className="actions">
        <ActionButton
          busyWords="Restoring..."
          onPress={() => row.change("/api/backups/restore", { path }, RESTARTS, row.close)}
        >
          Restore this backup
        </ActionButton>
        {cancel}
      </div>
    </div>
  );
}
