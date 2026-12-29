import { state } from "./state";
import type { Entry } from "./types";

/** One word for the list, and a sentence for the page of the entry. */
type Description = { word: string; text: string };

const CLOSED = { word: "closed", text: "Not running" };
const OFF = { word: "off", text: "Turned off" };
const PAUSED = { word: "paused", text: "Running, paused" };
const SHOWN = { word: "shown", text: "Shown on Discord" };
const WAIT = { word: "wait", text: "Connecting to Discord" };
const REFUSED = "Discord refused this activity.";

function describeRunning(): Description
{
    const { config, slots } = state;

    if (config.paused) {
        return PAUSED;
    }
    if (config.single) {
        return { word: "queued", text: "Running, another app is shown" };
    }
    return { word: "queued", text: `Running, ${slots} apps already shown` };
}

export function describeEntry(entry: Entry): Description
{
    const status = state.statuses[entry.id];

    switch (status?.state) {
        case "shown":
            return SHOWN;
        case "connecting":
            return WAIT;
        case "error":
            return { word: "error", text: status.message ?? REFUSED };
        case "running":
            return entry.enabled ? describeRunning() : OFF;
        default:
            return entry.enabled ? CLOSED : OFF;
    }
}
