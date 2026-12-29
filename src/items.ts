export interface Item {
  id: string;
  text: string | null;
  image: { width: number; height: number; path: string } | null;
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
  /^(#([\da-f]{3,4}|[\da-f]{6}|[\da-f]{8})|(rgb|hsl)a?\([\d\s.,%/]+(deg)?[\d\s.,%/]*\))$/i;
const LINK = /^(https?:\/\/|www\.)\S+$/i;
// Signs a passage of prose rarely has: statement endings, arrows, tags, keywords.
const CODE = [
  /[;{}]\s*$/m,
  /=>|->|::|&&|\|\||===?|!=/,
  /<\/?[a-z][^>]*>/i,
  /^\s*(const|let|var|function|def|class|import|from|return|public|private|fn|use|SELECT|if|for|while)\b.*[({;:=]/m,
  /^\s*(\/\/|#include|#!|\$ )/m
];

export function kindOf(item: Item): Kind {
  if (item.image) return "image";
  const text = (item.text ?? "").trim();
  if (COLOR.test(text)) return "color";
  if (LINK.test(text)) return "link";
  return CODE.filter((sign) => sign.test(text)).length >= 2 ? "code" : "text";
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
