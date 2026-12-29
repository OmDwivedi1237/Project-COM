import { invoke, isTauri } from "@tauri-apps/api/core";
import type { ErrorCode } from "../api-types/ErrorCode.ts";

/**
 * Calls a route like `fetch` does, from the window and from the phone.
 * In the window there is no address to ask, so the request goes through the command `api`.
 * The other side of the envelope, and its description, is `src-tauri/src/api.rs`.
 */
export async function callApi(path: string, init?: RequestInit): Promise<Response> {
  if (!isTauri()) return fetch(path, init);

  const request = new Request(path, init);
  const headers: Record<string, string> = { "X-Method": request.method, "X-Path": path };
  const contentType = request.headers.get("Content-Type");
  if (contentType) headers["X-Content-Type"] = contentType;
  const fileName = request.headers.get("X-File-Name");
  if (fileName) headers["X-File-Name"] = fileName;
  // Tauri sends a failed call again by itself. The id is how `api.rs` runs a change only once.
  if (request.method !== "GET") headers["X-Request-Id"] = crypto.randomUUID();

  // After one failed call Tauri uses a second way in, which gives bytes as a list of numbers.
  const answer = await invoke<ArrayBuffer | number[]>("api", new Uint8Array(await request.arrayBuffer()), { headers });
  const envelope = new Uint8Array(answer);
  const bodyStart = 4 + new DataView(envelope.buffer).getUint32(0);
  const head: { status: number; content_type: string | null } = JSON.parse(
    new TextDecoder().decode(envelope.subarray(4, bodyStart)),
  );
  // A `Response` with a status like 204 refuses even an empty body.
  const body = envelope.length > bodyStart ? envelope.subarray(bodyStart) : null;
  return new Response(body, {
    status: head.status,
    headers: head.content_type ? { "Content-Type": head.content_type } : {},
  });
}

const LONGEST_READ_MS = 15_000;
const NO_ANSWER = isTauri()
  ? "The app isn't answering. Choose Quit at its icon beside the clock, then open it again."
  : "Your PC isn't answering. Check that it is on, awake and online.";

/** Reads what a route gives. The message of an error is for the student. */
export async function readApi<T>(path: string): Promise<T> {
  let timer: ReturnType<typeof setTimeout> | undefined;
  const isTooLate = new Promise<never>((_, fail) => {
    timer = setTimeout(() => fail(new Error(NO_ANSWER)), LONGEST_READ_MS);
  });
  try {
    return await Promise.race([ask(path).then(readJson<T>), isTooLate]);
  } finally {
    clearTimeout(timer);
  }
}

/** Something between the phone and the app may answer with a page of its own. */
const readJson = <T>(answer: Response): Promise<T> =>
  answer.json().catch((cause: unknown) => {
    throw new Error(NO_ANSWER, { cause });
  });

/** Changes something, without a limit in time: nobody could say then whether it happened. */
export async function changeApi(path: string, body: object): Promise<Response> {
  return ask(path, { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify(body) });
}

/** What the engine refused, and why. */
export class Refusal extends Error {
  code: ErrorCode;
  constructor({ code, message }: { code: ErrorCode; message: string }) {
    super(message);
    this.code = code;
  }
}

async function ask(path: string, init?: RequestInit): Promise<Response> {
  let answer: Response;
  try {
    answer = await callApi(path, init);
  } catch (cause) {
    throw new Error(NO_ANSWER, { cause });
  }
  if (answer.ok) return answer;
  // Not our error shape if something between the phone and the app answered, such as Tailscale.
  const body: { error?: { code: ErrorCode; message: string } } | null = await answer.json().catch(() => null);
  throw body?.error ? new Refusal(body.error) : new Error(NO_ANSWER);
}

export const explain = (error: unknown) => (error instanceof Error ? error.message : String(error));
