import "@fontsource/ibm-plex-sans/latin-400.css";
import "@fontsource/ibm-plex-sans/latin-500.css";
import "@fontsource/ibm-plex-sans/latin-600.css";
import "@fontsource/jetbrains-mono/latin-400.css";
import "@fontsource/jetbrains-mono/latin-500.css";
import "@fontsource/jetbrains-mono/latin-600.css";
import "./styles.css";
import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { App } from "./App";

const mount = document.querySelector<HTMLDivElement>("#app");
if (!mount) {
  throw new Error("Application mount point is missing.");
}

createRoot(mount).render(
  <StrictMode>
    <App />
  </StrictMode>,
);
