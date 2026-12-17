import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import "@stone-and-light/react/styles.css";
import { App } from "./App";
import "./showcase.css";

const root = document.getElementById("root");
if (!root) throw new Error("missing #root");

createRoot(root).render(
  <StrictMode>
    <App />
  </StrictMode>,
);
