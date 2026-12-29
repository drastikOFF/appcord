import { createNode, createText, getById } from "./dom";
import { openEntry } from "./navigation";
import { isShown, state } from "./state";
import { describeEntry } from "./status";
import type { Entry } from "./types";

function renderTally(): void
{
    const { config, slots } = state;
    const count = config.entries.filter(({ id }) => isShown(id)).length;
    const pause = getById("pause");

    getById("tally").textContent = config.paused
        ? "Paused, nothing is shown"
        : `${count} of ${slots} shown on Discord`;
    pause.ariaPressed = String(config.paused);
    pause.textContent = config.paused ? "Resume" : "Pause";
}

function createItem(entry: Entry): HTMLLIElement
{
    const { word, text } = describeEntry(entry);
    const isOpen = state.view === "entry" && state.draft?.id === entry.id;
    const button = createNode(
        "button",
        { type: "button", title: text, className: word },
        createText("span", entry.name, "name"),
        createText("span", word, "word"),
    );

    button.onclick = () => openEntry(entry);
    button.dataset.id = entry.id;
    button.ariaCurrent = String(isOpen);
    return createNode("li", {}, button);
}

function focusItem(id: string): void
{
    const selector = `[data-id="${CSS.escape(id)}"]`;

    document.querySelector<HTMLElement>(selector)?.focus();
}

export function renderSidebar(): void
{
    const active = document.activeElement as HTMLElement | null;
    const focused = active?.dataset.id;

    renderTally();
    getById("list").replaceChildren(...state.config.entries.map(createItem));
    if (focused) {
        focusItem(focused);
    }
}
