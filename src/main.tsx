import { createRoot } from "react-dom/client";
import { invoke, isTauri } from "@tauri-apps/api/core";
import { App } from "./App";
import type { Prefs } from "./prefs";
import "./styles.css";

if (import.meta.env.DEV && !isTauri()) (await import("./demo")).installDemo();

const prefs = await invoke<Prefs>("settings");
createRoot(document.getElementById("root")!).render(<App initialPrefs={prefs} />);
