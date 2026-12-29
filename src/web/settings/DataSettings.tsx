import { type RefObject, useId, useRef, useState } from "react";
import type { BackupAge } from "../api-types/BackupAge.ts";
import type { Export } from "../api-types/Export.ts";
import { ActionButton } from "../core/ActionButton.tsx";
import { Moment, RESTARTS } from "./BackupSettings.tsx";
import { ChangeProblem, focusOnce, type Row, RowAnswer, RowButton, useChange, useRowWithPart } from "./use-change.tsx";

/** `copies`: the folder with those of course files that the student saved. */
type Props = { ages: BackupAge[]; copies: string | null };

/** Taking everything along, and deleting it. */
export function DataSettings({ ages, copies }: Props) {
  const heading = useRef<HTMLHeadingElement>(null);
  return (
    <section aria-labelledby="data-title">
      <h2 id="data-title" ref={heading} tabIndex={-1}>
        Your data
      </h2>
      <ul className="rows">
        <ExportEverything hasCopies={copies !== null} />
        <DeleteEverything ages={ages} copies={copies} heading={heading} />
      </ul>
    </section>
  );
}

function ExportEverything({ hasCopies }: { hasCopies: boolean }) {
  const row = useChange();
  const [isExported, setIsExported] = useState(false);
  return (
    <li>
      <div>
        <b>Export everything</b>
        <small>A copy that other programs can read, with your files. It holds your scores.</small>
      </div>
      <div className="actions">
        <ActionButton
          busyWords="Exporting..."
          onPress={() => row.change("/api/export", {}, describeExport, () => setIsExported(true))}
        >
          Export
        </ActionButton>
        {(isExported || hasCopies) && (
          <ActionButton
            busyWords="Opening..."
            onPress={() => row.change("/api/open", { folder: "exports" }, "The folder is open.")}
          >
            Open the folder<span className="sr-only"> with the exports</span>
          </ActionButton>
        )}
      </div>
      <RowAnswer {...row} />
    </li>
  );
}

async function describeExport(answer: Response): Promise<string> {
  const { folder, missing_files }: Export = await answer.json();
  const missing =
    missing_files > 0 ? ` Not in it, because the app couldn't copy them safely: ${missing_files} of your files.` : "";
  return `The export is in ${folder}.${missing}`;
}

function DeleteEverything({ ages, copies, heading }: Props & { heading: RefObject<HTMLElement | null> }) {
  const row = useRowWithPart(heading);
  return (
    <li>
      <div>
        <b>Delete everything</b>
        <small>Empties the app on this PC</small>
      </div>
      <RowButton isBusy={row.isBusy} isExpanded={row.isOpen} onPress={row.toggle}>
        Delete...
      </RowButton>
      <RowAnswer {...row} />
      {row.isOpen && <ConfirmDeletion row={row} ages={ages} copies={copies} />}
    </li>
  );
}

function ConfirmDeletion({ row, ages, copies }: Props & { row: Row }) {
  const [word, setWord] = useState("");
  const [with_backups, setWithBackups] = useState(false);
  const id = useId();
  return (
    <div className="fields">
      {/* The first stop of the keyboard, and not the tick, which a second press of the space bar would set. */}
      <p id={`${id}-help`} ref={focusOnce} tabIndex={-1}>
        This deletes your courses, plans, files, settings, exports and logs, and the passwords and tokens in Windows.
        The app then restarts and is empty.{" "}
        {with_backups ? (
          "The app can't bring it back then. Backups in a folder you used before stay there."
        ) : (
          <WayBack ages={ages} />
        )}
        {copies && ` Copies of course files that you saved stay in ${copies}. Delete them there.`}
      </p>
      <label className="check-line">
        <input
          className="check"
          type="checkbox"
          checked={with_backups}
          onChange={(event) => setWithBackups(event.target.checked)}
        />
        <span>Also delete the backups on this PC and in the second folder</span>
      </label>
      <div className="field">
        <label htmlFor={id}>Type DELETE to confirm</label>
        <input
          className="input"
          id={id}
          value={word}
          onChange={(event) => setWord(event.target.value)}
          aria-describedby={`${id}-help ${id}-problem`}
          aria-invalid={row.problem ? true : undefined}
          autoComplete="off"
          spellCheck={false}
        />
      </div>
      <ChangeProblem words={row.problem} id={`${id}-problem`} />
      <div className="actions">
        <ActionButton
          busyWords="Deleting..."
          onPress={() => row.change("/api/delete-everything", { word, with_backups }, RESTARTS, row.close)}
        >
          Delete everything
        </ActionButton>
        <RowButton isBusy={row.isBusy} onPress={row.cancel}>
          Cancel
        </RowButton>
      </div>
    </div>
  );
}

function WayBack({ ages }: { ages: BackupAge[] }) {
  // As text they are in the order of time.
  const last = ages
    .flatMap((age) => age.last_good_at ?? [])
    .sort()
    .at(-1);
  if (!last) return "Only a backup can bring it back. There is no backup yet.";
  return (
    <>
      Only a backup can bring it back. The last one is from <Moment at={last} />. The app keeps the newest 14, so the
      old ones go away as new ones come.
    </>
  );
}
