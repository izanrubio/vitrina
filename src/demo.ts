import { emit } from "@tauri-apps/api/event";
import { mockIPC } from "@tauri-apps/api/mocks";
import type { Item } from "./items";
import type { Prefs } from "./prefs";

// Sample history for `bun run dev` in a plain browser: design work and
// screenshots without exposing anyone's real clipboard.
const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="960" height="540"><defs><linearGradient id="g" x2="1" y2="1"><stop stop-color="#ff8a5c"/><stop offset=".5" stop-color="#c95cff"/><stop offset="1" stop-color="#3b5bff"/></linearGradient></defs><rect width="960" height="540" fill="url(#g)"/><circle cx="700" cy="180" r="90" fill="#fff" opacity=".85"/><path d="M0 540 280 250 470 430 640 300 960 540z" fill="#14102b" opacity=".75"/></svg>`;

const texts: [string, boolean?][] = [
  ["#7C5CFF"],
  ["https://github.com/tauri-apps/tauri"],
  [
    `export function debounce(fn, ms = 200) {\n  let timer;\n  return (...args) => {\n    clearTimeout(timer);\n    timer = setTimeout(() => fn(...args), ms);\n  };\n}`
  ],
  ["Calle Mayor 12, 3.º B, 28013 Madrid", true],
  ["Nos vemos el jueves a las 10:30. Llevo yo la presentación."],
  ["hsl(162 72% 46%)"],
  ["SELECT name, total FROM orders WHERE total >= 100 && paid = 1;"],
  ["https://v2.tauri.app/start/"]
];

let items: Item[] = texts.map(([text, pinned = false], i) => ({
  id: String(i),
  text,
  image: null,
  pinned,
  at: Date.now() - i * i * 9 * 60_000,
  pasted_in: []
}));
items.splice(2, 0, {
  id: "img",
  text: null,
  image: { width: 960, height: 540 },
  pinned: false,
  at: Date.now() - 12 * 60_000,
  pasted_in: []
});

let prefs: Prefs = {
  theme: "auto",
  glow: "vivid",
  glow_color: null,
  size: "normal",
  language: "auto",
  at_cursor: false,
  single_click: false,
  suggestions: true,
  max_items: 500,
  keep_days: 0,
  excluded: [{ id: "keepass", name: "KeePass" }]
};
const shortcut = { keys: "Alt+KeyV", active: true };

export function installDemo() {
  mockIPC(
    (command, args) => {
      const id = (args as { id?: string })?.id;
      if (command === "list") return items;
      if (command === "shortcut") return shortcut;
      if (command === "settings") return prefs;
      if (command === "open_apps")
        return ["Discord", "Google Chrome", "Spotify", "Visual Studio Code", "WhatsApp"].map((name) => ({
          id: name.toLowerCase(),
          name
        }));
      if (command === "save_settings") prefs = (args as { settings: Prefs }).settings;
      if (command === "set_shortcut") shortcut.keys = (args as { keys: string | null }).keys ?? shortcut.keys;
      if (command === "toggle_pin")
        items = items.map((i) => (i.id === id ? { ...i, pinned: !i.pinned } : i));
      if (command === "remove") items = items.filter((i) => i.id !== id);
      return null;
    },
    { shouldMockEvents: true }
  );
  window.__TAURI_INTERNALS__.convertFileSrc = () => `data:image/svg+xml,${encodeURIComponent(svg)}`;
  document.documentElement.classList.add("demo");
  setTimeout(() => emit("opened", { id: "code", name: "Visual Studio Code", habits: {} }), 300);
}

declare global {
  interface Window {
    __TAURI_INTERNALS__: { convertFileSrc: () => string };
  }
}
