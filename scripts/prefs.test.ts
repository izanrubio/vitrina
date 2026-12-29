import { expect, test } from "bun:test";
import { wouldDelete } from "../src/prefs";

test("new limits announce what they would delete, never counting pinned items", () => {
  const day = 86_400_000;
  const now = 100 * day;
  const items = [0, 1, 10, 40].map((age) => ({ pinned: false, at: now - age * day }));
  items.push({ pinned: true, at: 0 });
  expect(wouldDelete(items, { max_items: 500, keep_days: 0 }, now)).toBe(0);
  expect(wouldDelete(items, { max_items: 3, keep_days: 0 }, now)).toBe(1);
  expect(wouldDelete(items, { max_items: 500, keep_days: 7 }, now)).toBe(2);
  expect(wouldDelete(items, { max_items: 1, keep_days: 7 }, now)).toBe(3);
});
