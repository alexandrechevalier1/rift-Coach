import { listen } from "@tauri-apps/api/event";
import { useEffect, useState } from "react";
import {
  getState,
  STATUS_EVENT,
  updateSettings,
  type AppState,
  type GameStatus,
  type SettingsPatch,
} from "../bridge";
import { t } from "../i18n";

function statusText(status: GameStatus): string {
  switch (status.kind) {
    case "waiting":
      return t("status.waiting");
    case "inGame":
      return t("status.inGame");
    case "unsupported":
      return t("status.unsupported");
    case "error":
      return `${t("status.error")} ${status.message}`;
  }
}

export function App() {
  const [state, setState] = useState<AppState | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let active = true;
    const load = () =>
      getState().then(
        (next) => active && setState(next),
        (reason) => active && setError(String(reason)),
      );
    // Subscribe first, then read: no status change can slip in between.
    const subscription = listen(STATUS_EVENT, load);
    void subscription.then(load, (reason) => active && setError(String(reason)));
    return () => {
      active = false;
      void subscription.then((unlisten) => unlisten());
    };
  }, []);

  async function save(patch: SettingsPatch) {
    try {
      const settings = await updateSettings(patch);
      setState((current) => current && { ...current, settings });
      setError(null);
    } catch (reason) {
      setError(String(reason));
    }
  }

  if (!state) return <main>{error && <p className="error">{error}</p>}</main>;
  const { settings, status, shortcutErrors } = state;

  return (
    <main>
      <h1>Rift Coach</h1>
      {error && <p className="error">{error}</p>}

      {!settings.borderlessNoticeSeen && (
        <section className="notice">
          <h2>{t("borderless.title")}</h2>
          <p>{t("borderless.body")}</p>
          <button onClick={() => void save({ borderlessNoticeSeen: true })}>
            {t("borderless.done")}
          </button>
        </section>
      )}

      <section>
        <h2>{t("status.title")}</h2>
        <p className={status.kind === "error" ? "error" : undefined}>{statusText(status)}</p>
      </section>

      <section>
        <h2>{t("shortcuts.title")}</h2>
        <dl>
          <dt>{t("shortcuts.toggle")}</dt>
          <dd><kbd>{settings.toggleShortcut}</kbd></dd>
          <dt>{t("shortcuts.move")}</dt>
          <dd><kbd>{settings.moveShortcut}</kbd></dd>
        </dl>
        {shortcutErrors.length > 0 && (
          <p className="error">{t("shortcuts.error")} {shortcutErrors.join(", ")}</p>
        )}
      </section>

      <section>
        <h2>{t("dev.title")}</h2>
        <label>
          <input
            type="checkbox"
            checked={settings.testMode}
            onChange={(event) => void save({ testMode: event.target.checked })}
          />
          {t("dev.testMode")}
        </label>
        <label>
          <input
            type="checkbox"
            checked={settings.recorder}
            onChange={(event) => void save({ recorder: event.target.checked })}
          />
          {t("dev.recorder")}
        </label>
      </section>

      <footer>
        <p>{t("legal.fr")}</p>
        <p lang="en">{t("legal.en")}</p>
      </footer>
    </main>
  );
}
