type Press = Pick<KeyboardEvent, "code" | "ctrlKey" | "altKey" | "shiftKey" | "metaKey">;

/** Keys that can end a shortcut; anything else is still being pressed or unsupported. */
const KEY = /^(Key[A-Z]|Digit\d|F\d{1,2}|Space|Backquote|Insert|Home|End|PageUp|PageDown|Arrow\w+)$/;

/**
 * The shortcut being pressed, as the backend writes it, or null if it isn't
 * one yet. Plain keys and Shift alone would get in the way of typing, so only
 * function keys may go without Ctrl, Alt or Win.
 */
export function shortcutFrom(e: Press): string | null {
  const alone = !e.ctrlKey && !e.altKey && !e.metaKey;
  if (!KEY.test(e.code) || (alone && !/^F\d/.test(e.code))) return null;
  return [
    e.ctrlKey && "Control",
    e.altKey && "Alt",
    e.shiftKey && "Shift",
    e.metaKey && "Super",
    e.code
  ]
    .filter(Boolean)
    .join("+");
}

const NAMES: Record<string, string> = {
  Control: "Ctrl",
  Super: "Win",
  Backquote: "`",
  ArrowUp: "↑",
  ArrowDown: "↓",
  ArrowLeft: "←",
  ArrowRight: "→"
};

/** The keys as they read on the keyboard: `Alt+KeyV` becomes `Alt`, `V`. */
export const keyNames = (shortcut: string) =>
  shortcut.split("+").map((key) => NAMES[key] ?? key.replace(/^(Key|Digit)/, ""));
