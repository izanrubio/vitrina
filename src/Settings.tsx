import { EyeOff } from "lucide-react";
import { useCallback, useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { t } from "./i18n";
import type { Item } from "./items";
import { appChoices, wouldDelete, type App, type Prefs } from "./prefs";
import { keyNames, shortcutFrom } from "./shortcut";

function ShortcutSetting() {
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
    <>
      <Row label={t.shortcut} hint={t.shortcutHint}>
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
      </Row>
      {!recording && (failed || !shortcut.active) && (
        <p role="alert">{failed ? t.shortcutFailed : t.shortcutTaken}</p>
      )}
    </>
  );
}

function Row({ label, hint, children }: { label: string; hint?: string; children: React.ReactNode }) {
  return (
    <div className="setting">
      <div>
        <b>{label}</b>
        {hint && <small>{hint}</small>}
      </div>
      {children}
    </div>
  );
}

function Choice<T extends string | number | boolean>(props: {
  label: string;
  hint?: string;
  value: T;
  options: [T, string][];
  onChange: (value: T) => void;
}) {
  return (
    <Row label={props.label} hint={props.hint}>
      <div className="choice" role="group" aria-label={props.label}>
        {props.options.map(([value, name]) => (
          <button
            key={String(value)}
            aria-pressed={value === props.value}
            onClick={() => value !== props.value && props.onChange(value)}
          >
            {name}
          </button>
        ))}
      </div>
    </Row>
  );
}

function Switch(props: { label: string; hint?: string; on: boolean; onChange: (on: boolean) => void }) {
  return (
    <Row label={props.label} hint={props.hint}>
      <button
        className="switch"
        role="switch"
        aria-label={props.label}
        aria-checked={props.on}
        onClick={() => props.onChange(!props.on)}
      />
    </Row>
  );
}

const SWATCHES = ["#8f6bff", "#2fa4ff", "#22dba0", "#ffb02e", "#ff6a3d", "#ff5fae", "#e8e6f5"];

export function Settings(props: { items: Item[]; prefs: Prefs; onChange: (prefs: Prefs) => void }) {
  const { items, prefs } = props;
  const [autostart, setAutostart] = useState(false);
  const [openApps, setOpenApps] = useState<App[]>([]);
  const [failed, setFailed] = useState(false);
  /** Limits waiting for a yes, because they delete something. */
  const [pending, setPending] = useState<Partial<Prefs> | null>(null);

  useEffect(() => {
    invoke<boolean>("autostart").then(setAutostart).catch(console.error);
    invoke<App[]>("open_apps").then(setOpenApps).catch(console.error);
  }, []);

  const save = (change: Partial<Prefs>) => {
    const next = { ...prefs, ...change };
    setPending(null);
    setFailed(false);
    invoke("save_settings", { settings: next })
      .then(() => props.onChange(next))
      .catch(() => setFailed(true));
  };
  const limit = (change: Partial<Prefs>) =>
    wouldDelete(items, { ...prefs, ...change }, Date.now()) ? setPending(change) : save(change);

  const isExcluded = (app: App) => prefs.excluded.some(({ id }) => id === app.id);
  const toggleExcluded = (app: App) =>
    save({
      excluded: isExcluded(app)
        ? prefs.excluded.filter(({ id }) => id !== app.id)
        : [...prefs.excluded, app]
    });

  const toggleAutostart = async (on: boolean) => {
    setFailed(false);
    await invoke("set_autostart", { on })
      .then(() => setAutostart(on))
      .catch(() => setFailed(true));
  };

  return (
    <div className="settings">
      {failed && <p role="alert">{t.saveFailed}</p>}
      <h2>{t.appearance}</h2>
      <Choice
        label={t.theme}
        value={prefs.theme}
        options={[["auto", t.auto], ["light", t.light], ["dark", t.dark]]}
        onChange={(theme) => save({ theme })}
      />
      <Choice
        label={t.glow}
        value={prefs.glow}
        options={[["off", t.off], ["soft", t.soft], ["vivid", t.vivid]]}
        onChange={(glow) => save({ glow })}
      />
      {prefs.glow !== "off" && (
        <Row label={t.glowColor}>
          <div className="swatches" role="group" aria-label={t.glowColor}>
            <button
              className="by-content"
              title={t.glowByContent}
              aria-label={t.glowByContent}
              aria-pressed={prefs.glow_color === null}
              onClick={() => save({ glow_color: null })}
            />
            {SWATCHES.map((color) => (
              <button
                key={color}
                style={{ background: color }}
                title={color}
                aria-label={color}
                aria-pressed={prefs.glow_color === color}
                onClick={() => save({ glow_color: color })}
              />
            ))}
          </div>
        </Row>
      )}
      <Choice
        label={t.size}
        value={prefs.size}
        options={[["small", t.small], ["normal", t.normal], ["large", t.large]]}
        onChange={(size) => save({ size })}
      />
      <Choice
        label={t.language}
        value={prefs.language}
        options={[["auto", t.auto], ["es", "Español"], ["en", "English"]]}
        onChange={(language) => save({ language })}
      />

      <h2>{t.behavior}</h2>
      <ShortcutSetting />
      <Choice
        label={t.opensAt}
        value={prefs.at_cursor}
        options={[[false, t.center], [true, t.cursor]]}
        onChange={(at_cursor) => save({ at_cursor })}
      />
      <Choice
        label={t.pasteWith}
        value={prefs.single_click}
        options={[[false, t.doubleClick], [true, t.singleClick]]}
        onChange={(single_click) => save({ single_click })}
      />
      <Switch
        label={t.suggestions}
        hint={t.suggestionsHint}
        on={prefs.suggestions}
        onChange={(suggestions) => save({ suggestions })}
      />
      <Switch label={t.autostart} on={autostart} onChange={(on) => void toggleAutostart(on)} />

      <h2>{t.history}</h2>
      <Choice
        label={t.maxItems}
        hint={t.maxItemsHint}
        value={pending?.max_items ?? prefs.max_items}
        options={[[100, "100"], [500, "500"], [1000, "1000"], [2000, "2000"]]}
        onChange={(max_items) => limit({ max_items })}
      />
      <Choice
        label={t.keepFor}
        value={pending?.keep_days ?? prefs.keep_days}
        options={[[0, t.never], [1, t.days(1)], [7, t.days(7)], [30, t.days(30)]]}
        onChange={(keep_days) => limit({ keep_days })}
      />

      <h2>{t.privacy}</h2>
      <Row label={t.excluded} hint={t.excludedHint}>{null}</Row>
      <div className="apps" role="group" aria-label={t.excluded}>
        {appChoices(prefs.excluded, openApps).map((app) => (
          <button key={app.id} aria-pressed={isExcluded(app)} onClick={() => toggleExcluded(app)}>
            {isExcluded(app) && <EyeOff size={14} aria-hidden />}
            {app.name}
          </button>
        ))}
      </div>
      {pending && (
        <div className="confirm" role="alert">
          <span>{t.confirmDelete(wouldDelete(items, { ...prefs, ...pending }, Date.now()))}</span>
          <button onClick={() => setPending(null)}>{t.cancel}</button>
          <button className="danger" onClick={() => save(pending)}>
            {t.remove}
          </button>
        </div>
      )}
    </div>
  );
}
