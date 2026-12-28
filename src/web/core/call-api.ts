import { invoke, isTauri } from "@tauri-apps/api/core";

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
