import { createRoot } from "react-dom/client";
import { App } from "./app/App";
import { connect } from "./bridge";
import "./design/styles.css";

void connect().then((desk) => createRoot(document.getElementById("root")!).render(<App desk={desk} />));
