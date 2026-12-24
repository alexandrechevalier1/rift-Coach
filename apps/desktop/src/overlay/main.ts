// Overlay page. Plain DOM on purpose: no framework, no timer, no animation.
// It only repaints when Rust sends a new second.
import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";
import { MOVE_MODE_EVENT, TICK_EVENT } from "../bridge";
import { t } from "../i18n";
import { formatGameTime } from "./format-game-time";
import "./overlay.css";

const clock = document.querySelector<HTMLElement>("#clock")!;
const hint = document.querySelector<HTMLElement>("#hint")!;
hint.textContent = t("overlay.moveHint");

const overlay = getCurrentWebviewWindow();

void overlay.listen<number>(TICK_EVENT, ({ payload }) => {
  clock.textContent = formatGameTime(payload);
});

void overlay.listen<boolean>(MOVE_MODE_EVENT, ({ payload: moving }) => {
  document.body.classList.toggle("moving", moving);
  hint.hidden = !moving;
});
