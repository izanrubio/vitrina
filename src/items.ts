export interface Item {
  id: string;
  text: string | null;
  image: { width: number; height: number } | null;
  pinned: boolean;
  /** When it was last copied, in ms since the epoch. */
  at: number;
  /** Ids of the apps it was pasted into. */
  pasted_in: string[];
}

export const KINDS = ["text", "link", "code", "color", "image"] as const;
export type Kind = (typeof KINDS)[number];
export type Filter = Kind | "pinned";

const COLOR =
  /^(#([\da-f]{3,4}|[\da-f]{6}|[\da-f]{8})|((rgb|hsl)a?|hwb|(ok)?(lab|lch))\((\d|\s|[.,%/+-]|deg|none)+\))$/i;

// Without http, only well-known endings count: `notes.md` is a file, not a site.
const LINK =
  /^((https?|ftp):\/\/\S+|mailto:\S+@\S+|www\.\S+|([a-z\d-]+\.)+(com|org|net|es|io|dev|app|ai|co|me|tv|gg|eu|uk|us|mx|ar|cl|pe|br|fr|de|it|pt|gov|edu|info|cat|gal|eus)(:\d+)?([/?#]\S*)?)$/i;

/** Any one of these is code. Each asks for something prose wouldn't have. */
const SURE = [
  // Markup: closing tags, attributes, self-closing tags
  /<\/[a-z][\w-]*>|<[a-z][\w-]*\s[^<>]*=[^<>]*>|<[a-z][\w-]*\s*\/>|<!doctype|<\?(php|xml)/i,
  // Styles: selector { property: value }
  /^[^{}\n]*[\w\])*]\s*\{\s*[\w-]+\s*:[^{}]+\}/m,
  /^\s*(#!\/|#include\s*[<"])/m,
  // Terminal
  /^\s*[$>]?\s*(git (add|commit|push|pull|clone|checkout|switch|branch|merge|rebase|status|log|diff|fetch|init|stash|tag|reset|remote)|(npm|pnpm|yarn|bun) (install|i|ci|run|add|remove|test|start|build|create|init|dev)|docker (compose|run|build|ps|exec|pull|push|images|logs|stop)|cargo (build|run|test|add|install|new|check|fmt|clippy)|composer (install|require|update|create-project|dump-autoload)|(pip3?|winget|choco|scoop|brew|apt|apt-get) (install|update|upgrade|search|uninstall)|php artisan|npx|kubectl|sudo)\b(?! (es|is)\b)/m,
  /^\s*(curl|wget|ssh|cd|ls|rm|mkdir|chmod|python3?|node)\s+(-\w|--\w|https?:|[~.]?\/)/m,
  /(^|[|(=]\s*)(Get|Set|New|Remove|Add|Start|Stop|Select|Where|ForEach|Write|Invoke|Import|Export|Test|Out|ConvertTo|ConvertFrom)-[A-Z][A-Za-z]{3,}/m,
  // Variables: $x = 1, $user->name, API_KEY=abc
  /^\s*\$[\w:]+\s*=|\$\w+->\w|^\s*(export\s+)?[A-Z][A-Z\d_]+=\S/m,
  // SQL
  /^\s*(SELECT\s[\s\S]+\sFROM\s|select\s+(\*|[\w.]+(\s*,\s*[\w.]+)+)\s+from\s)/m,
  /^\s*(insert\s+into\s+\S+\s*\(|update\s+\S+\s+set\s+\S+\s*=|delete\s+from\s+\S+\s+where\s|create\s+table\s[^(]+\(|alter\s+table\s+\S+\s+(add|drop|modify)\s)/im,
  // A call on its own line: console.log("x"), array.map(x => x * 2)
  /^\s*[\w$]+(\.[\w$]+)+\(.*\)[;,]?\s*$/m,
  /^\s*[\w$]+\((.*["'`=].*)?\);?\s*$/m,
  // Python and imports
  /^\s*(async\s+)?def\s+\w+\(.*\).*:\s*$|^\s*class\s+\w+(\(.*\))?:\s*$|^\s*for\s+\w+(,\s*\w+)*\s+in\s+.+:\s*$/m,
  /^\s*(import\s.+\sfrom\s+['"]|from\s+[\w.]+\s+import\s|import\s+[a-z][\w.]*;?\s*$)/m,
  // YAML: a key with keys inside
  /^[a-z][\w-]*:\n\s+[a-z][\w-]*:/m
];

/** Common in code but possible in prose, so it takes two. */
const HINTS = [
  /[;{}]\s*$/m,
  /=>|->|::|&&|\|\||===?|!=/,
  /^\s*(const|let|var|function|class|return|public|private|fn|use|if|for|while)\b.*[({;:=]/m,
  /^\s*(\/\/|\/\*)/m
];

const ASSIGNMENT = /^\s*[\w.$[\]]+\s*[-+*/]?=\s*\S/;
/** The start of a long text says enough, and keeps this instant. */
const SAMPLE = 3000;

function isCode(text: string): boolean {
  if (/^[[{]/.test(text) && text.length < 100_000) {
    try {
      // `[1]` or `{}` alone could be anything; quoted keys and values are JSON.
      if (typeof JSON.parse(text) === "object") return text.includes('"');
    } catch {
      // Not JSON; it may still be code.
    }
  }
  const sample = text.slice(0, SAMPLE);
  if (SURE.some((sign) => sign.test(sample))) return true;
  if (HINTS.filter((sign) => sign.test(sample)).length >= 2) return true;
  const lines = sample.split("\n").filter((line) => line.trim());
  return lines.length > 1 && lines.every((line) => ASSIGNMENT.test(line));
}

function classify(item: Item): Kind {
  if (item.image) return "image";
  const text = (item.text ?? "").trim();
  if (COLOR.test(text)) return "color";
  if (text.length < 10_000 && text && text.split(/\s*\n\s*/).every((line) => LINK.test(line)))
    return "link";
  return isCode(text) ? "code" : "text";
}

const known = new WeakMap<Item, Kind>();

export function kindOf(item: Item): Kind {
  const kind = known.get(item) ?? classify(item);
  known.set(item, kind);
  return kind;
}

const fold = (s: string) =>
  s
    .normalize("NFD")
    .replace(/\p{Diacritic}/gu, "")
    .toLowerCase();

/** Items matching every word of the query, ignoring accents, latest first. */
export function filterItems(items: Item[], query: string, filter: Filter | null): Item[] {
  const words = fold(query).split(/\s+/).filter(Boolean);
  return items
    .filter((item) => !filter || (filter === "pinned" ? item.pinned : kindOf(item) === filter))
    .filter((item) => {
      if (!words.length) return true;
      const text = fold(item.text ?? "");
      return words.every((word) => text.includes(word));
    });
}
