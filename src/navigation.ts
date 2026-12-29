import { refreshEntryStatus, renderEntry } from "./entry/entry_page";
import { renderHome } from "./pages/home_page";
import { renderSettings } from "./pages/settings_page";
import { renderSidebar } from "./sidebar";
import { state } from "./state";
import type { Entry } from "./types";

const BUTTON_COUNT = 2;

export function renderStatuses(): void
{
    renderSidebar();
    refreshEntryStatus();
}

export function render(): void
{
    renderSidebar();
    if (state.view === "entry" && state.draft) {
        renderEntry(state.draft);
    } else if (state.view === "settings") {
        void renderSettings();
    } else {
        renderHome();
    }
}

export function goHome(): void
{
    state.view = "home";
    state.draft = null;
    render();
}

export function openSettings(): void
{
    state.view = "settings";
    state.draft = null;
    render();
}

export function openEntry(entry: Entry): void
{
    const draft = structuredClone(entry);

    while (draft.buttons.length < BUTTON_COUNT) {
        draft.buttons.push({ label: "", url: "" });
    }
    state.view = "entry";
    state.draft = draft;
    render();
}
