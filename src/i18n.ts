const en = {
  search: "Search your clipboard…",
  all: "All",
  pinned: "Pinned",
  text: "Text",
  link: "Links",
  code: "Code",
  color: "Colors",
  image: "Images",
  empty: "Copy something and it will show up here",
  noResults: "Nothing matches your search",
  paste: "Paste",
  copy: "Copy",
  pin: "Pin",
  unpin: "Unpin",
  remove: "Delete",
  removeKey: "Ctrl+Del",
  forApp: (app: string) => `For ${app}`,
  recent: "Recent",
  settings: "Settings",
  shortcut: "Shortcut to open Vitrina",
  shortcutHint: "Click it and press the keys you want",
  pressKeys: "Press the keys… (Esc cancels)",
  shortcutFailed: "Windows or another app already uses those keys, so nothing changed",
  shortcutTaken: "Another app is using this shortcut. Choose a different one",
  characters: "characters"
};

const es: typeof en = {
  search: "Busca en tu portapapeles…",
  all: "Todo",
  pinned: "Fijados",
  text: "Texto",
  link: "Enlaces",
  code: "Código",
  color: "Colores",
  image: "Imágenes",
  empty: "Copia algo y aparecerá aquí",
  noResults: "No hay nada que coincida",
  paste: "Pegar",
  copy: "Copiar",
  pin: "Fijar",
  unpin: "Desfijar",
  remove: "Eliminar",
  removeKey: "Ctrl+Supr",
  forApp: (app: string) => `Para ${app}`,
  recent: "Recientes",
  settings: "Ajustes",
  shortcut: "Atajo para abrir Vitrina",
  shortcutHint: "Haz clic y pulsa las teclas que quieras",
  pressKeys: "Pulsa las teclas… (Esc cancela)",
  shortcutFailed: "Windows u otra app ya usa esas teclas, así que no ha cambiado nada",
  shortcutTaken: "Otra app está usando este atajo. Elige uno distinto",
  characters: "caracteres"
};

export const t = navigator.language.startsWith("es") ? es : en;

const relative = new Intl.RelativeTimeFormat(navigator.language, { numeric: "auto", style: "short" });

export function ago(at: number): string {
  const minutes = Math.round((at - Date.now()) / 60_000);
  if (minutes > -60) return relative.format(minutes, "minute");
  if (minutes > -60 * 24) return relative.format(Math.round(minutes / 60), "hour");
  return relative.format(Math.round(minutes / 1440), "day");
}
