import type { Kind } from "../types";

/** `title` is how Discord starts the title of a card. */
export const KINDS: Record<Kind, { label: string; title: string }> = {
    playing: { label: "Playing", title: "Playing" },
    listening: { label: "Listening", title: "Listening to" },
    watching: { label: "Watching", title: "Watching" },
    competing: { label: "Competing", title: "Competing in" },
};
