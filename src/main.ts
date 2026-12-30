import "@fontsource/cousine/latin-400.css";
import "@fontsource/cousine/latin-ext-400.css";
import "@fontsource/cousine/latin-700.css";
import "@fontsource/cousine/latin-ext-700.css";
import "@fontsource/jacquard-24/latin-400.css";
import "@fontsource/jacquard-24/latin-ext-400.css";
import "./styles/base.css";
import "./styles/frame.css";
import "./styles/home.css";
import "./styles/entry.css";
import "./styles/preview.css";
import "./styles/settings.css";
import "./styles/picker.css";
import { listen } from "@tauri-apps/api/event";
import { changeConfig } from "./commands";
import { getById } from "./dom";
import { goHome, openSettings, render, renderStatuses } from "./navigation";
import { browseFiles, closePicker, openPicker, renderRunning } from "./picker";
import { loadSnapshot, state } from "./state";
import { restoreTheme, toggleTheme } from "./theme";
import type { Offer, Statuses } from "./types";
import { bindUpdateDialog, showOffer, showPendingUpdate } from "./updates";

const FONTS = ['24px "Jacquard 24"', '700 24px "Cousine"'];

function togglePause(): void
{
    void changeConfig("set_paused", { paused: !state.config.paused });
}

function bindControls(): void
{
    getById("add").onclick = () => void openPicker();
    getById("browse").onclick = () => void browseFiles();
    getById("cancel").onclick = closePicker;
    getById("home").onclick = goHome;
    getById("open-settings").onclick = openSettings;
    getById("pause").onclick = togglePause;
    getById("search").oninput = renderRunning;
    getById("theme").onclick = toggleTheme;
    bindUpdateDialog();
}

async function listenToApp(): Promise<void>
{
    await listen<Statuses>("statuses", ({ payload }) => {
        state.statuses = payload;
        renderStatuses();
    });
    await listen<boolean>("paused", ({ payload }) => {
        state.config.paused = payload;
        renderStatuses();
    });
    await listen<Offer>("update", ({ payload }) => showOffer(payload));
}

/** The drawings are made from the letters of these fonts. */
async function loadFonts(): Promise<void>
{
    const fonts = FONTS.map((font) => document.fonts.load(font));

    await Promise.allSettled(fonts);
}

async function start(): Promise<void>
{
    const isMac = navigator.userAgent.includes("Mac");

    document.documentElement.classList.toggle("mac", isMac);
    restoreTheme();
    bindControls();
    await listenToApp();
    await loadSnapshot();
    await loadFonts();
    render();
    await showPendingUpdate();
}

void start();
