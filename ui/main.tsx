import { createRoot } from "react-dom/client";
import { App } from "./app/App";
import { connect } from "./bridge";
import "@radix-ui/themes/styles.css";
import "./design/design.css";

connect().then((desk) => createRoot(document.getElementById("root")!).render(<App desk={desk} />));
