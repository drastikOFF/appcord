import type { App, Entry } from "../types";

export function createEntry({ name, target }: App): Entry
{
    return {
        id: crypto.randomUUID(),
        enabled: true,
        target,
        name,
        kind: "playing",
        details: "",
        state: "",
        imageUrl: "",
        showElapsed: true,
        buttons: [],
    };
}

export function hasImage(entry: Entry): boolean
{
    return entry.imageUrl.startsWith("https://");
}
