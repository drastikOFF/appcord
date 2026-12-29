import { invoke } from "@tauri-apps/api/core";
import type { Config, Entry, Snapshot, Statuses, View } from "./types";

type State = {
    config: Config;
    statuses: Statuses;
    slots: number;
    view: View;
    draft: Entry | null;
};

/** `draft` is the entry being edited. It may hold unsaved changes. */
export const state: State = {
    config: { entries: [], paused: false, single: false },
    statuses: {},
    slots: 0,
    view: "home",
    draft: null,
};

export async function loadSnapshot(): Promise<void>
{
    Object.assign(state, await invoke<Snapshot>("get_snapshot"));
}

export function findEntry(id: string): Entry | undefined
{
    return state.config.entries.find((entry) => entry.id === id);
}

export function isShown(id: string): boolean
{
    return state.statuses[id]?.state === "shown";
}
