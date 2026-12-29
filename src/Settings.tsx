import { useCallback, useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { t } from "./i18n";
import { keyNames, shortcutFrom } from "./shortcut";

export function Settings() {
  const [shortcut, setShortcut] = useState<{ keys: string; active: boolean } | null>(null);
  const [recording, setRecording] = useState(false);
  const [failed, setFailed] = useState(false);

  const refresh = useCallback(
    () => invoke<{ keys: string; active: boolean }>("shortcut").then(setShortcut),
    []
  );
  useEffect(() => {
    refresh().catch(console.error);
  }, [refresh]);

  const start = async () => {
    setFailed(false);
    await invoke("suspend_shortcut");
    setRecording(true);
  };

  /** Without keys, the current shortcut stays. */
  const finish = async (keys: string | null) => {
    setRecording(false);
    await invoke("set_shortcut", { keys }).catch(() => setFailed(true));
    await refresh();
  };

  const onKeyDown = (e: React.KeyboardEvent) => {
    if (!recording) return;
    e.preventDefault();
    e.stopPropagation();
    const keys = shortcutFrom(e.nativeEvent);
    if (e.key === "Escape") void finish(null);
    else if (keys) void finish(keys);
  };

  if (!shortcut) return null;
  return (
    <div className="settings">
      <div className="setting">
        <div>
          <b>{t.shortcut}</b>
          <small>{t.shortcutHint}</small>
        </div>
        <button
          className="recorder"
          aria-label={t.shortcut}
          aria-pressed={recording}
          onClick={() => void (recording ? finish(null) : start())}
          onKeyDown={onKeyDown}
          onBlur={() => recording && void finish(null)}
        >
          {recording ? t.pressKeys : keyNames(shortcut.keys).map((key) => <kbd key={key}>{key}</kbd>)}
        </button>
      </div>
      <p role="alert">{!recording && (failed ? t.shortcutFailed : !shortcut.active && t.shortcutTaken)}</p>
    </div>
  );
}
