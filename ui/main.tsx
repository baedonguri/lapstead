import { createRoot } from "react-dom/client";
import { App } from "./app/App";
import { Peek } from "./app/Peek";
import { connect } from "./bridge";
import "./design/styles.css";

/** `src-tauri/src/peek.rs` opens a second window with this. */
const Page = new URLSearchParams(location.search).has("peek") ? Peek : App;

void connect().then((desk) => createRoot(document.getElementById("root")!).render(<Page desk={desk} />));
