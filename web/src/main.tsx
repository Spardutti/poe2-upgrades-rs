import "./styles.css";
import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { UpgradeScreen } from "./features/upgrade/components/UpgradeScreen";

const root = document.getElementById("root");
if (root) {
  createRoot(root).render(
    <StrictMode>
      <UpgradeScreen />
    </StrictMode>,
  );
}
