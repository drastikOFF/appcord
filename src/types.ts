export type Kind = "playing" | "listening" | "watching" | "competing";

export type Button = { label: string; url: string };

export type Entry = {
    id: string;
    enabled: boolean;
    target: string;
    name: string;
    kind: Kind;
    details: string;
    state: string;
    imageUrl: string;
    showElapsed: boolean;
    buttons: Button[];
};

export type Config = { entries: Entry[]; paused: boolean; single: boolean };

export type Status = {
    state: "stopped" | "running" | "connecting" | "shown" | "error";
    message?: string;
};

export type Statuses = Record<string, Status>;

export type App = { name: string; target: string };

export type Logo = {
    name: string;
    url: string;
    source: string;
    sure: boolean;
};

export type Snapshot = { config: Config; statuses: Statuses; slots: number };

export type View = "home" | "entry" | "settings";
