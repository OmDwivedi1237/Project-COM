import { isTauri } from "@tauri-apps/api/core";
import { createContext, useContext } from "react";
import type { Caller } from "../api-types/Caller.ts";

/** Until `/api/me` has answered, and if it never does. */
export const LIKELY_CALLER: Caller = isTauri() ? "window" : "phone";
export const CallerContext = createContext(LIKELY_CALLER);

/** So that a screen leaves out what only works in the window. The route refuses it anyway. */
export const useCaller = () => useContext(CallerContext);
