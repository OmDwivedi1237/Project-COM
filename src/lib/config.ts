import type { Db } from "../db/db";
import { getJsonSetting, getSetting } from "../db/repo";
import { getSecret } from "../platform/secrets";
import { DEFAULT_AVAILABILITY, type Availability } from "./types";

export interface AppConfig {
  canvasBaseUrl: string | null;
  canvasToken: string | null;
  llmBaseUrl: string | null;
  llmModel: string | null;
  llmApiKey: string | null;
  ntfyServer: string;
  ntfyTopic: string | null;
  availability: Availability;
}

export async function loadConfig(db: Db): Promise<AppConfig> {
  const [canvasBaseUrl, llmBaseUrl, llmModel, ntfyServer, ntfyTopic, availability, canvasToken, llmApiKey] =
    await Promise.all([
      getSetting(db, "canvas_base_url"),
      getSetting(db, "llm_base_url"),
      getSetting(db, "llm_model"),
      getSetting(db, "ntfy_server"),
      getSetting(db, "ntfy_topic"),
      getJsonSetting<Availability>(db, "availability", DEFAULT_AVAILABILITY),
      getSecret("canvas_token"),
      getSecret("llm_api_key"),
    ]);
  return {
    canvasBaseUrl,
    canvasToken,
    llmBaseUrl,
    llmModel,
    llmApiKey,
    ntfyServer: ntfyServer || "https://ntfy.sh",
    ntfyTopic,
    availability: { ...DEFAULT_AVAILABILITY, ...availability },
  };
}

export const canvasReady = (c: AppConfig) => Boolean(c.canvasBaseUrl && c.canvasToken);
export const llmReady = (c: AppConfig) => Boolean(c.llmBaseUrl && c.llmModel);
export const ntfyReady = (c: AppConfig) => Boolean(c.ntfyTopic);
