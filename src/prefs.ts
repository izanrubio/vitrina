export interface App {
  id: string;
  name: string;
}

/** The settings, as the backend keeps them. */
export interface Prefs {
  theme: "auto" | "light" | "dark";
  glow: "off" | "soft" | "vivid";
  /** Null follows what is selected. */
  glow_color: string | null;
  size: "small" | "normal" | "large";
  language: "auto" | "es" | "en";
  at_cursor: boolean;
  single_click: boolean;
  suggestions: boolean;
  max_items: number;
  /** Zero never deletes by age. */
  keep_days: number;
  /** Nothing copied in these apps is recorded. */
  excluded: App[];
}

/** Excluded apps first, then the open ones, each once. */
export function appChoices(excluded: App[], open: App[]): App[] {
  return [...excluded, ...open.filter((app) => !excluded.some(({ id }) => id === app.id))];
}

const DAY = 24 * 60 * 60 * 1000;

/** How many items new limits would delete. The backend applies the same rule. */
export function wouldDelete(
  items: { pinned: boolean; at: number }[],
  { max_items, keep_days }: Pick<Prefs, "max_items" | "keep_days">,
  now: number
): number {
  const unpinned = items.filter((item) => !item.pinned);
  const kept = unpinned.filter(
    (item, i) => i < max_items && (!keep_days || item.at + keep_days * DAY >= now)
  );
  return unpinned.length - kept.length;
}
