import { invoke } from "@tauri-apps/api/core";
import { stage } from "../art/stage";
import { createNode, getById } from "../dom";
import { findEntry, isShown, state } from "../state";
import { describeEntry } from "../status";
import type { Entry } from "../types";
import { hasImage } from "./entry";
import { createForm } from "./form";
import { LogoSearch } from "./logo_search";
import { createPreview } from "./preview";

const LONG_NAME = 18;

let current: EntryPage | null = null;

/** The initial of the app replaces an image that cannot be read. */
async function loadPicture(url: string): Promise<ImageBitmap | null>
{
    try {
        const bytes = await invoke<ArrayBuffer>("load_image", { url });
        return await createImageBitmap(new Blob([bytes]));
    } catch {
        return null;
    }
}

export class EntryPage {
    private readonly title = createNode("h2");
    private readonly status = createNode("p");
    private readonly search: LogoSearch;
    private card: HTMLElement;
    private drawn = "";

    constructor(readonly entry: Entry)
    {
        this.search = new LogoSearch(this);
        this.card = createPreview(entry);
    }

    show(): void
    {
        const main = getById("main");
        const texts = createNode("div", {}, this.title, this.status);
        const form = createForm(this, this.search);

        main.replaceChildren(
            createNode("section", { className: "stage" }, stage.canvas, texts),
            createNode("div", { className: "sheet" }, form, this.card),
        );
        main.scrollTop = 0;
        this.refresh();
        this.refreshStatus();
        if (!findEntry(this.entry.id)) {
            void this.search.run(true);
        }
    }

    refresh(): void
    {
        const { name } = this.entry;
        const card = createPreview(this.entry);

        this.title.textContent = name || "Name";
        this.title.classList.toggle("long", name.length > LONG_NAME);
        this.card.replaceWith(card);
        this.card = card;
        void this.redraw();
    }

    refreshStatus(): void
    {
        const saved = findEntry(this.entry.id);

        this.status.textContent = saved
            ? describeEntry(saved).text
            : "Not added yet";
        stage.isLive = saved !== undefined && isShown(saved.id);
    }

    private async redraw(): Promise<void>
    {
        const letter = [...this.entry.name][0] ?? "?";
        const url = hasImage(this.entry) ? this.entry.imageUrl : "";
        const key = url || letter;

        if (key === this.drawn) {
            return;
        }
        this.drawn = key;
        const picture = url ? await loadPicture(url) : null;
        if (this.drawn === key && state.draft === this.entry) {
            stage.show(picture, letter);
        }
    }
}

export function renderEntry(entry: Entry): void
{
    current = new EntryPage(entry);
    current.show();
}

export function refreshEntryStatus(): void
{
    if (current && current.entry === state.draft) {
        current.refreshStatus();
    }
}
