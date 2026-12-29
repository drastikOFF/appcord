import { invoke } from "@tauri-apps/api/core";
import { changeConfig } from "../commands";
import { createButton, createNode, createText } from "../dom";
import { goHome, openEntry, renderStatuses } from "../navigation";
import { notify } from "../notice";
import { findEntry, state } from "../state";
import type { Config, Entry } from "../types";

const REMOVE = "Remove";
const CONFIRM = "Click again to remove";

async function removeEntry(button: HTMLElement, id: string): Promise<void>
{
    if (button.textContent !== CONFIRM) {
        button.textContent = CONFIRM;
        return;
    }
    if (await changeConfig("delete_entry", { id })) {
        goHome();
    }
}

function createRemoveButton(id: string): HTMLButtonElement
{
    const button = createButton(REMOVE, () => void removeEntry(button, id));

    button.id = "remove";
    button.onblur = () => {
        button.textContent = REMOVE;
    };
    return button;
}

export function createActions(entry: Entry): HTMLElement
{
    const isSaved = findEntry(entry.id) !== undefined;
    const submit = createText("button", isSaved ? "Save" : "Add");
    const problem = createText("p", "", "problem");
    const other = isSaved
        ? createRemoveButton(entry.id)
        : createButton("Cancel", goHome);

    submit.type = "submit";
    submit.className = "tag strong";
    problem.hidden = true;
    problem.role = "alert";
    return createNode("div", { className: "actions" }, submit, problem, other);
}

function showProblem(form: HTMLFormElement, message: string): void
{
    const problem = form.querySelector<HTMLElement>(".problem");

    if (problem) {
        problem.textContent = message;
        problem.hidden = false;
    }
}

/** The page may have changed while the entry was being saved. */
export async function saveEntry(
    form: HTMLFormElement,
    entry: Entry,
): Promise<void>
{
    try {
        state.config = await invoke<Config>("save_entry", { entry });
    } catch (error) {
        showProblem(form, String(error));
        return;
    }
    const saved = findEntry(entry.id);
    if (saved && state.draft === entry) {
        openEntry(saved);
    } else {
        renderStatuses();
    }
    notify("Saved.");
}
