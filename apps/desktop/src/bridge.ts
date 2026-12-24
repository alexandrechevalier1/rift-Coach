// Everything exchanged with the Rust side. Keep in sync with src-tauri/src.
import { invoke } from "@tauri-apps/api/core";

export interface Settings {
  borderlessNoticeSeen: boolean;
  testMode: boolean;
  recorder: boolean;
  toggleShortcut: string;
  moveShortcut: string;
}

export type GameStatus =
  | { kind: "waiting" }
  | { kind: "inGame" }
  | { kind: "unsupported" }
  | { kind: "error"; message: string };

export interface AppState {
  settings: Settings;
  status: GameStatus;
  shortcutErrors: string[];
}

export type SettingsPatch = Partial<
  Pick<Settings, "borderlessNoticeSeen" | "testMode" | "recorder">
>;

export const STATUS_EVENT = "game-status";
export const TICK_EVENT = "game-tick";
export const MOVE_MODE_EVENT = "move-mode";

export const getState = () => invoke<AppState>("get_state");
export const updateSettings = (patch: SettingsPatch) =>
  invoke<Settings>("update_settings", { patch });
