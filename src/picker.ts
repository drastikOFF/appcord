import { invoke } from "@tauri-apps/api/core";
import { open, type OpenDialogOptions } from "@tauri-apps/plugin-dialog";
import { createNode, createText, getById } from "./dom";
import { createEntry } from "./entry/entry";
import { openEntry } from "./navigation";
import { notify } from "./notice";
import { state } from "./state";
import type { App } from "./types";

const FILTER_NAME = "Applications";

let running: App[] = [];

export function closePicker(): void
{
    getById<HTMLDialogElement>("picker").close();
}

function chooseApp(app: App): void
{
    const { entries } = state.config;
    const existing = entries.find(({ target }) => target === app.target);

    closePicker();
    openEntry(existing ?? createEntry(app));
    if (existing) {
        notify("This app is already in your list.");
    }
}

function createChoice(app: App): HTMLLIElement
{
    const path = createText("small", app.target);
    const button = createNode("button", { type: "button" }, app.name, path);

    path.title = app.target;
    button.onclick = () => chooseApp(app);
    return createNode("li", {}, button);
}

function showMessage(message: string, className = ""): void
{
    const item = createText("li", message, className);

    getById("running").replaceChildren(item);
}

export function renderRunning(): void
{
    const search = getById<HTMLInputElement>("search");
    const query = search.value.trim().toLowerCase();
    const found = running.filter(({ name }) =>
        name.toLowerCase().includes(query),
    );

    if (found.length === 0) {
        showMessage("No running app matches.");
        return;
    }
    getById("running").replaceChildren(...found.map(createChoice));
}

export async function openPicker(): Promise<void>
{
    getById<HTMLInputElement>("search").value = "";
    showMessage("Looking for running apps…");
    getById<HTMLDialogElement>("picker").showModal();
    try {
        running = await invoke<App[]>("list_running_apps");
        renderRunning();
    } catch (error) {
        showMessage(String(error), "problem");
    }
}

function getOpenOptions(): OpenDialogOptions
{
    const name = FILTER_NAME;

    if (navigator.userAgent.includes("Mac")) {
        const filters = [{ name, extensions: ["app"] }];
        return { filters, defaultPath: "/Applications" };
    }
    if (navigator.userAgent.includes("Windows")) {
        return { filters: [{ name, extensions: ["exe"] }] };
    }
    return {};
}

export async function browseFiles(): Promise<void>
{
    const path = await open({ ...getOpenOptions(), multiple: false });

    if (path) {
        chooseApp(await invoke<App>("describe_file", { path }));
    }
}
