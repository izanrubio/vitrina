import { kindOf, type Item, type Kind } from "./items";

/** The app things will be pasted into, and how often each kind went there. */
export interface Target {
  id: string;
  name: string;
  habits: Partial<Record<Kind, number>>;
}

const MAX_SUGGESTIONS = 3;
/** How sure to be that a kind belongs in an app before suggesting it. */
const THRESHOLD = 0.35;
/** A starting guess weighs as much as this many real pastes. */
const GUESS = 3;

const GUESSES: [Kind[], string[]][] = [
  [
    ["code"],
    // prettier-ignore
    ["code", "code - insiders", "cursor", "windsurf", "zed", "devenv", "rider64", "idea64", "pycharm64", "webstorm64", "phpstorm64", "sublime_text", "notepad++", "windowsterminal", "powershell", "pwsh", "cmd"]
  ],
  [["color", "image"], ["photoshop", "illustrator", "figma", "gimp", "canva", "paintdotnet"]],
  [["image"], ["mspaint", "powerpnt"]],
  [["link"], ["chrome", "msedge", "firefox", "brave", "opera", "vivaldi", "arc"]]
];

function confidence(target: Target, kind: Kind): number {
  const guesses = GUESSES.find(([, apps]) => apps.includes(target.id))?.[0] ?? [];
  const pastes = Object.values(target.habits).reduce((sum, n) => sum + n, 0);
  const own = (target.habits[kind] ?? 0) + (guesses.includes(kind) ? GUESS : 0);
  return own / (pastes + guesses.length * GUESS + 2);
}

/**
 * Moves what suits the target app right below the latest copy, which always
 * stays first so opening and pressing Enter never surprises. Returns the new
 * order and how many items after the first are suggestions.
 */
export function suggest(items: Item[], target: Target | null): [Item[], number] {
  if (!target || items.length < 3) return [items, 0];
  const [latest, ...rest] = items;
  const picks = rest
    .map((item) => {
      const kind = confidence(target, kindOf(item));
      // Something already pasted here is likely to be wanted here again.
      return { item, score: item.pasted_in.includes(target.id) ? 1 + kind : kind };
    })
    .filter(({ score }) => score >= THRESHOLD)
    .sort((a, b) => b.score - a.score)
    .slice(0, MAX_SUGGESTIONS)
    .map(({ item }) => item);
  // No news if they were next in line anyway.
  if (picks.every((item, i) => item === rest[i])) return [items, 0];
  return [[latest, ...picks, ...rest.filter((item) => !picks.includes(item))], picks.length];
}
