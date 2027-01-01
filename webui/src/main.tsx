import { render } from "preact";
import { App } from "./app";
import { initLanguage } from "./i18n";
import { initTheme } from "./store/theme";
import "./styles/style.css";

initTheme();
initLanguage();
render(<App />, document.getElementById("app")!);
