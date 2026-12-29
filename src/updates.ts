import { relaunch } from "@tauri-apps/plugin-process";
import { check, type Update } from "@tauri-apps/plugin-updater";
import { notify, offer } from "./notice";

async function installUpdate(update: Update): Promise<void>
{
    notify("Downloading the update…");
    try {
        await update.downloadAndInstall();
        await relaunch();
    } catch (error) {
        notify(`The update failed: ${error}`);
    }
}

function offerUpdate(update: Update): void
{
    const message = `AppCord ${update.version} is available.`;

    offer(message, "Install", () => void installUpdate(update));
}

export async function checkForUpdate(): Promise<void>
{
    try {
        const update = await check();
        if (update) {
            offerUpdate(update);
        } else {
            notify("AppCord is up to date.");
        }
    } catch (error) {
        notify(`Could not check for updates: ${error}`);
    }
}

/** Says nothing without an update. Being offline at startup is normal. */
export async function checkQuietly(): Promise<void>
{
    const update = await check().catch(() => null);

    if (update) {
        offerUpdate(update);
    }
}
