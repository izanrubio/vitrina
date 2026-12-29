import { createRoot } from "react-dom/client";
import { isTauri } from "@tauri-apps/api/core";
import { App } from "./App";
import "./styles.css";

if (import.meta.env.DEV && !isTauri()) (await import("./demo")).installDemo();

createRoot(document.getElementById("root")!).render(<App />);
