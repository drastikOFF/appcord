import { getCurrentWindow } from "@tauri-apps/api/window";
import { stage } from "./art/stage";
import { getById } from "./dom";

const STORAGE_KEY = "theme";

/** The window has its own theme, for its title bar on Windows and Linux. */
function setTheme(theme: "light" | "dark"): void
{
    const isLight = theme === "light";
    const button = getById("theme");

    document.documentElement.classList.toggle("light", isLight);
    button.textContent = isLight ? "Dark" : "Light";
    button.title = `Switch to the ${isLight ? "dark" : "light"} theme`;
    stage.setLight(isLight);
    localStorage.setItem(STORAGE_KEY, theme);
    getCurrentWindow().setTheme(theme).catch(() => {});
}

export function restoreTheme(): void
{
    const isLight = localStorage.getItem(STORAGE_KEY) === "light";

    setTheme(isLight ? "light" : "dark");
}

export function toggleTheme(): void
{
    const isLight = document.documentElement.classList.contains("light");

    setTheme(isLight ? "dark" : "light");
}
