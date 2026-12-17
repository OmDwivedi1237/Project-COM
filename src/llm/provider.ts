import type { z } from "zod";
import { httpFetch, type FetchLike } from "../platform/http";

/**
 * Bring-your-own LLM: anything that speaks the OpenAI chat-completions format.
 *   Ollama (local):  http://localhost:11434/v1   model e.g. "llama3.2:3b" / "qwen2.5:7b"
 *   OpenAI:          https://api.openai.com/v1
 *   Others (Groq, OpenRouter, LM Studio, ...) work the same way.
 */
export interface LlmConfig {
  baseUrl: string;
  model: string;
  apiKey?: string | null;
}

export interface ChatMessage {
  role: "system" | "user" | "assistant";
  content: string;
}

export class LlmError extends Error {}

export async function llmChat(
  cfg: LlmConfig,
  messages: ChatMessage[],
  opts: { json?: boolean; temperature?: number } = {},
  fetchImpl: FetchLike = httpFetch,
): Promise<string> {
  const headers: Record<string, string> = { "Content-Type": "application/json" };
  if (cfg.apiKey) headers.Authorization = `Bearer ${cfg.apiKey}`;
  const body: Record<string, unknown> = {
    model: cfg.model,
    messages,
    temperature: opts.temperature ?? 0.2,
    stream: false,
  };
  if (opts.json) body.response_format = { type: "json_object" };
  const res = await fetchImpl(`${cfg.baseUrl.replace(/\/+$/, "")}/chat/completions`, {
    method: "POST",
    headers,
    body: JSON.stringify(body),
  });
  if (!res.ok) throw new LlmError(`LLM ${res.status}: ${(await res.text().catch(() => "")).slice(0, 200)}`);
  const data = (await res.json()) as { choices?: { message?: { content?: string } }[] };
  const content = data.choices?.[0]?.message?.content;
  if (typeof content !== "string") throw new LlmError("LLM returned no message content");
  return content;
}

/** Pull the first JSON object/array out of a model reply (handles ```json fences and chatter). */
export function extractJson(text: string): unknown {
  const fenced = text.match(/```(?:json)?\s*([\s\S]*?)```/i);
  const src = (fenced ? fenced[1] : text).trim();
  try {
    return JSON.parse(src);
  } catch {
    /* fall through to bracket scan */
  }
  const start = src.search(/[[{]/);
  if (start < 0) throw new LlmError("No JSON found in model reply");
  const open = src[start];
  const close = open === "{" ? "}" : "]";
  let depth = 0;
  let inStr = false;
  for (let i = start; i < src.length; i++) {
    const ch = src[i];
    if (inStr) {
      if (ch === "\\") i++;
      else if (ch === '"') inStr = false;
      continue;
    }
    if (ch === '"') inStr = true;
    else if (ch === open) depth++;
    else if (ch === close && --depth === 0) return JSON.parse(src.slice(start, i + 1));
  }
  throw new LlmError("Unterminated JSON in model reply");
}

/** Ask for JSON, validate with zod, retry once with the validation error if the model got it wrong. */
export async function llmJson<T>(
  cfg: LlmConfig,
  messages: ChatMessage[],
  schema: z.ZodType<T>,
  fetchImpl: FetchLike = httpFetch,
): Promise<T> {
  let convo = messages;
  let lastErr = "";
  for (let attempt = 0; attempt < 2; attempt++) {
    const text = await llmChat(cfg, convo, { json: true }, fetchImpl);
    try {
      return schema.parse(extractJson(text));
    } catch (e) {
      lastErr = (e as Error).message.slice(0, 500);
      convo = [
        ...messages,
        { role: "assistant", content: text },
        { role: "user", content: `That was not valid. Error: ${lastErr}\nReply with ONLY valid JSON in the requested format.` },
      ];
    }
  }
  throw new LlmError(`Model did not return valid JSON: ${lastErr}`);
}
