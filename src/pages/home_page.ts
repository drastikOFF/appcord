import { createMonument } from "../art/monument";
import { createNode, createText, getById } from "../dom";
import { state } from "../state";

const TITLE = ["APP", "CORD"];
const WELCOME = "Add an app. When it runs, it appears on your Discord profile.";
const HELP =
    "Pick an app on the left to change how it appears. "
    + "AppCord keeps running when you close this window.";

export function renderHome(): void
{
    const isEmpty = state.config.entries.length === 0;
    const text = createText("p", isEmpty ? WELCOME : HELP);
    const monument = createMonument(TITLE);

    getById("main").replaceChildren(
        createNode("div", { className: "home" }, monument, text),
    );
}
