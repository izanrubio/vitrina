import { Fragment, useCallback, useEffect, useMemo, useRef, useState } from "react";
import { convertFileSrc, invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { Code2, Copy, Image, Link2, Palette, Pin, PinOff, Search, Settings2, Trash2, Type } from "lucide-react";
import { ago, setLanguage, t } from "./i18n";
import { Settings } from "./Settings";
import { filterItems, KINDS, kindOf, type Filter, type Item, type Kind } from "./items";
import type { Prefs } from "./prefs";
import { suggest, type Target } from "./suggest";

const FILTERS: (Filter | null)[] = [null, "pinned", ...KINDS];
/** What each kind glows like; colors glow like themselves. */
const GLOWS = { text: "#8f6bff", link: "#2fa4ff", code: "#22dba0", image: "#ff5fae" };
const glow = (item: Item, kind: Kind, fixed: string | null) =>
  ({
    "--glow": fixed ?? (kind === "color" ? item.text!.trim() : GLOWS[kind])
  }) as React.CSSProperties;
const ICONS = { text: Type, link: Link2, code: Code2, color: Palette, image: Image };

function Thumb({ item, kind }: { item: Item; kind: Kind }) {
  const Icon = ICONS[kind];
  if (item.image)
    return <img className="thumb" src={convertFileSrc(item.id, "clip")} alt="" loading="lazy" />;
  if (kind === "color") return <span className="thumb" style={{ background: item.text!.trim() }} />;
  return (
    <span className="thumb">
      <Icon size={16} />
    </span>
  );
}

function Preview({ item, kind }: { item: Item; kind: Kind }) {
  if (item.image) return <img className="preview-image" src={convertFileSrc(item.id, "clip")} alt="" />;
  if (kind === "color")
    return (
      <div className="preview-color" style={{ background: item.text!.trim() }}>
        <span>{item.text!.trim()}</span>
      </div>
    );
  return <pre className={`preview-text ${kind}`}>{item.text}</pre>;
}

export function App({ initialPrefs }: { initialPrefs: Prefs }) {
  const [prefs, setPrefs] = useState(initialPrefs);
  // The texts are read while rendering, so the language goes before them.
  setLanguage(prefs.language);
  const [items, setItems] = useState<Item[]>([]);
  const [query, setQuery] = useState("");
  const [filter, setFilter] = useState<Filter | null>(null);
  const [selected, setSelected] = useState(0);
  const [settings, setSettings] = useState(false);
  const [target, setTarget] = useState<Target | null>(null);
  const input = useRef<HTMLInputElement>(null);
  const list = useRef<HTMLDivElement>(null);

  const refresh = useCallback(() => {
    invoke<Item[]>("list").then(setItems).catch(console.error);
  }, []);

  useEffect(() => {
    refresh();
    const changed = listen("changed", refresh);
    const opened = listen<Target | null>("opened", (event) => {
      setTarget(event.payload);
      setSettings(false);
      setQuery("");
      setFilter(null);
      setSelected(0);
      input.current?.focus();
    });
    return () => {
      void changed.then((off) => off());
      void opened.then((off) => off());
    };
  }, [refresh]);

  useEffect(() => {
    const root = document.documentElement;
    root.style.colorScheme = prefs.theme === "auto" ? "" : prefs.theme;
    root.dataset.glow = prefs.glow;
  }, [prefs]);

  // Searching or filtering already says what is wanted, so no guessing then.
  const [results, suggested] = useMemo(
    () => (query || filter ? [filterItems(items, query, filter), 0] : suggest(items, prefs.suggestions ? target : null)),
    [items, query, filter, target, prefs.suggestions]
  );
  const index = Math.min(selected, Math.max(0, results.length - 1));
  const current = results[index];

  useEffect(() => {
    list.current?.querySelector("[aria-selected=true]")?.scrollIntoView({ block: "nearest" });
  }, [index, results]);

  // Leaving settings removes the focused control, and with it the keyboard.
  useEffect(() => {
    if (!settings) input.current?.focus();
  }, [settings]);

  const run = (command: string, item?: Item) => {
    if (item) invoke(command, { id: item.id, kind: kindOf(item) }).then(refresh).catch(console.error);
  };

  const cycleFilter = (step: number) => {
    setFilter(FILTERS[(FILTERS.indexOf(filter) + step + FILTERS.length) % FILTERS.length]);
    setSelected(0);
  };

  const onKeyDown = (e: KeyboardEvent) => {
    if (settings) {
      if (e.key === "Escape") setSettings(false);
      return;
    }
    const quick = e.ctrlKey && /^[1-9]$/.test(e.key) ? results[Number(e.key) - 1] : undefined;
    if (e.key === "ArrowDown") setSelected(Math.min(index + 1, results.length - 1));
    else if (e.key === "ArrowUp") setSelected(Math.max(index - 1, 0));
    else if (e.key === "Tab") cycleFilter(e.shiftKey ? -1 : 1);
    else if (e.key === "Enter") run("paste", current);
    else if (e.key === "Escape") void invoke("hide");
    else if (e.ctrlKey && e.key === "p") run("toggle_pin", current);
    else if (e.ctrlKey && e.key === "Delete") run("remove", current);
    else if (quick) run("paste", quick);
    else return;
    e.preventDefault();
  };

  // On the window, because the focus is lost when a clicked button goes away.
  useEffect(() => {
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  });

  const currentKind = current && kindOf(current);

  return (
    <main style={current && currentKind && glow(current, currentKind, prefs.glow_color)}>
      <header>
        <Search size={18} />
        <input
          ref={input}
          autoFocus
          value={query}
          placeholder={t.search}
          aria-label={t.search}
          onChange={(e) => {
            setQuery(e.target.value);
            setSettings(false);
            setSelected(0);
          }}
        />
        <button
          title={t.settings}
          aria-label={t.settings}
          aria-pressed={settings}
          tabIndex={-1}
          onClick={() => setSettings(!settings)}
        >
          <Settings2 size={17} />
        </button>
      </header>

      <nav>
        {FILTERS.map((k) => (
          <button
            key={k ?? "all"}
            tabIndex={-1}
            aria-pressed={!settings && filter === k}
            onClick={() => {
              setSettings(false);
              setFilter(k);
              setSelected(0);
              input.current?.focus();
            }}
          >
            {t[k ?? "all"]}
          </button>
        ))}
      </nav>

      {settings ? (
        <Settings items={items} prefs={prefs} onChange={setPrefs} />
      ) : current && currentKind ? (
        <div className="body">
          <div className="list" role="listbox" ref={list}>
            {results.map((item, i) => {
              const itemKind = kindOf(item);
              return (
                <Fragment key={item.id}>
                {suggested > 0 && i === 1 && <h2>{t.forApp(target!.name)}</h2>}
                {suggested > 0 && i === suggested + 1 && <h2>{t.recent}</h2>}
                <div
                  className="row"
                  role="option"
                  style={glow(item, itemKind, prefs.glow_color)}
                  aria-selected={i === index}
                  onClick={() => {
                    if (prefs.single_click) return run("paste", item);
                    setSelected(i);
                    input.current?.focus();
                  }}
                  onDoubleClick={() => !prefs.single_click && run("paste", item)}
                >
                  <Thumb item={item} kind={itemKind} />
                  <span className="row-text">
                    <b className={itemKind}>
                      {item.image
                        ? `${item.image.width} × ${item.image.height}`
                        : item.text!.trim().slice(0, 120)}
                    </b>
                    <small>{ago(item.at)}</small>
                  </span>
                  {item.pinned && <Pin className="pinned" size={13} />}
                  {i < 9 && <kbd>{i + 1}</kbd>}
                </div>
                </Fragment>
              );
            })}
          </div>

          <section>
            <div className="preview" key={current.id}>
              <Preview item={current} kind={currentKind} />
            </div>
            <div className="actions">
              <small>
                {current.image
                  ? `${current.image.width} × ${current.image.height}`
                  : `${current.text!.length} ${t.characters}`}
              </small>
              <button title={t.copy} aria-label={t.copy} onClick={() => run("copy", current)}>
                <Copy size={15} />
              </button>
              <button
                title={`${current.pinned ? t.unpin : t.pin} (Ctrl+P)`}
                aria-label={current.pinned ? t.unpin : t.pin}
                onClick={() => run("toggle_pin", current)}
              >
                {current.pinned ? <PinOff size={15} /> : <Pin size={15} />}
              </button>
              <button
                title={`${t.remove} (${t.removeKey})`}
                aria-label={t.remove}
                onClick={() => run("remove", current)}
              >
                <Trash2 size={15} />
              </button>
              <button className="primary" onClick={() => run("paste", current)}>
                {t.paste} <kbd>↵</kbd>
              </button>
            </div>
          </section>
        </div>
      ) : (
        <p className="empty">{items.length ? t.noResults : t.empty}</p>
      )}
    </main>
  );
}
