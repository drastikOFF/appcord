import { type Child, createNode, createText } from "../dom";
import type { Button, Entry } from "../types";
import { createActions, saveEntry } from "./actions";
import type { EntryPage } from "./entry_page";
import { createInput, createKinds, createRow, createToggle } from "./fields";
import type { LogoSearch } from "./logo_search";

const MAX_TEXT = 128;
const MAX_LABEL = 32;
const TEXT = { maxLength: MAX_TEXT };
const DETAILS = { ...TEXT, placeholder: "Editing a video" };
const LABEL = { maxLength: MAX_LABEL, placeholder: "Text" };
const LINK = { type: "url", placeholder: "https:// link" };
const KIND_HINT = "Extra Playing apps appear as Watching.";

function createButtonRow(button: Button, index: number): HTMLElement
{
    const name = `Button ${index + 1}`;
    const row = createRow(
        name,
        createInput(button, "label", `${name} text`, LABEL),
        createInput(button, "url", `${name} link`, LINK),
    );

    row.classList.add("pair");
    return row;
}

function createOptionsRow(entry: Entry): HTMLElement
{
    return createRow(
        "Options",
        createToggle(entry, "showElapsed", "Show elapsed time"),
        createToggle(entry, "enabled", "Show this app on Discord"),
    );
}

function createRows(entry: Entry, search: LogoSearch): Child[]
{
    const { input, button, list } = search;
    const hint = createText("small", KIND_HINT);

    return [
        createRow("Name", createInput(entry, "name", "Name", TEXT)),
        createRow("Type", createKinds(entry), hint),
        createRow("Line 1", createInput(entry, "details", "Line 1", DETAILS)),
        createRow("Line 2", createInput(entry, "state", "Line 2", TEXT)),
        createRow("Logo", input, button, list),
        ...entry.buttons.map(createButtonRow),
        createOptionsRow(entry),
        createRow("File", createText("p", entry.target, "path")),
        createActions(entry),
    ];
}

/** Images load once their link is complete, not at every keystroke. */
export function createForm(
    page: EntryPage,
    search: LogoSearch,
): HTMLFormElement
{
    const rows = createRows(page.entry, search);
    const form = createNode("form", { noValidate: true }, ...rows);

    form.oninput = ({ target }) => {
        if (target instanceof HTMLInputElement && target.type !== "url") {
            page.refresh();
        }
    };
    form.onchange = () => page.refresh();
    form.onsubmit = (event) => {
        event.preventDefault();
        void saveEntry(form, page.entry);
    };
    return form;
}
