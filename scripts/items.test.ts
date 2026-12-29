import { expect, test } from "bun:test";
import { filterItems, kindOf, type Item } from "../src/items";

const item = (id: string, text: string | null, pinned = false): Item => ({
  id,
  text,
  image: text === null ? { width: 1, height: 1, path: "" } : null,
  pinned,
  at: 0,
  pasted_in: []
});

test("content is sorted into kinds", () => {
  const kinds: [string | null, string][] = [
    ["#7C5CFF", "color"],
    ["rgb(12, 34, 56)", "color"],
    ["hsl(210deg 50% 40%)", "color"],
    ["#hola", "text"],
    ["https://github.com/tauri-apps", "link"],
    ["mira https://github.com", "text"],
    ["const a = () => 1;", "code"],
    ["Quedamos a las 8; trae pan", "text"],
    [null, "image"]
  ];
  for (const [text, kind] of kinds) expect([text, kindOf(item("x", text))]).toEqual([text, kind]);
});

test("search ignores accents and word order, and pinned items have their filter", () => {
  const items = [item("a", "Reunión del lunes"), item("b", "Compra"), item("c", "lunes: reunion", true)];
  expect(filterItems(items, "lunes reunion", null).map((i) => i.id)).toEqual(["a", "c"]);
  expect(filterItems(items, "", "pinned").map((i) => i.id)).toEqual(["c"]);
  expect(filterItems(items, "", "image")).toEqual([]);
});
