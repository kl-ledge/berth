import "@fontsource/geist/400.css";
import "@fontsource/geist/500.css";
import "@fontsource/geist/600.css";
import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { App } from "./App";
import { suppressContextMenu } from "./lib/contextMenu";
import { applyBenchTheme } from "./lib/surface";
import { bootTheme } from "./lib/theme";
import "./styles/tokens.css";
import "./styles/berth.css";
import "./styles/fade.css";
import "./styles/bare.css";
import "./styles/motion.css";

if (!applyBenchTheme(window.location.search, document.documentElement)) bootTheme();

// Berth draws its own menus; the webview's (Reload, Inspect…) stays available in development only.
if (import.meta.env.PROD) suppressContextMenu(document);

const root = document.getElementById("root");
if (root) {
  createRoot(root).render(
    <StrictMode>
      <App />
    </StrictMode>,
  );
}
