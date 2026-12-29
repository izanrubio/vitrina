import { expect, test } from "bun:test";
import { keyNames, shortcutFrom } from "../src/shortcut";

const press = (code: string, ...held: ("ctrlKey" | "altKey" | "shiftKey" | "metaKey")[]) =>
  shortcutFrom({
    code,
    ctrlKey: held.includes("ctrlKey"),
    altKey: held.includes("altKey"),
    shiftKey: held.includes("shiftKey"),
    metaKey: held.includes("metaKey")
  });

test("combinations are read, and incomplete or typing keys are not", () => {
  expect(press("KeyV", "altKey")).toBe("Alt+KeyV");
  expect(press("Space", "ctrlKey", "shiftKey")).toBe("Control+Shift+Space");
  expect(press("F8")).toBe("F8");
  expect(press("ControlLeft", "ctrlKey")).toBeNull();
  expect(press("KeyV")).toBeNull();
  expect(press("KeyV", "shiftKey")).toBeNull();
  expect(press("Tab", "altKey")).toBeNull();
});

test("shortcuts are shown with the names on the keys", () => {
  expect(keyNames("Control+Shift+KeyV")).toEqual(["Ctrl", "Shift", "V"]);
  expect(keyNames("Super+Digit1")).toEqual(["Win", "1"]);
});
