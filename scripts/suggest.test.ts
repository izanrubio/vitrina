import { expect, test } from "bun:test";
import type { Item } from "../src/items";
import { suggest, type Target } from "../src/suggest";

const item = (text: string, pasted_in: string[] = []): Item => ({
  id: text,
  text,
  image: null,
  pinned: false,
  at: 0,
  pasted_in
});
const items = [item("hola"), item("adiós"), item("https://a.es"), item("const a = () => 1;"), item("#fff")];
const order = (target: Target | null, list = items) => {
  const [result, count] = suggest(list, target);
  return [count, ...result.map((i) => i.text)];
};
const app = (id: string, habits: Target["habits"] = {}): Target => ({ id, name: id, habits });

test("known apps start with a sensible guess, below the latest copy", () => {
  expect(order(app("code"))).toEqual([1, "hola", "const a = () => 1;", "adiós", "https://a.es", "#fff"]);
  expect(order(app("chrome")).slice(0, 3)).toEqual([1, "hola", "https://a.es"]);
});

test("unknown apps suggest nothing until there is a habit", () => {
  expect(order(null)[0]).toBe(0);
  expect(order(app("slack"))[0]).toBe(0);
  expect(order(app("slack", { color: 1 }))[0]).toBe(0);
  expect(order(app("slack", { color: 2 })).slice(0, 3)).toEqual([1, "hola", "#fff"]);
});

test("habits outweigh the starting guess", () => {
  expect(order(app("code", { color: 20 })).slice(0, 3)).toEqual([1, "hola", "#fff"]);
});

test("what was pasted in the app before comes first", () => {
  const list = [...items, item("Calle Mayor 12", ["chrome"])];
  expect(order(app("chrome"), list).slice(0, 4)).toEqual([2, "hola", "Calle Mayor 12", "https://a.es"]);
});

test("suggestions that were next anyway are not announced", () => {
  expect(order(app("slack", { text: 9 }))).toEqual([0, ...items.map((i) => i.text!)]);
});
