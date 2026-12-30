import { invoke } from "@tauri-apps/api/core";
import { getById } from "./dom";
import { notify } from "./notice";
import type { Offer } from "./types";

const INSTALL = "Install and restart";
const INSTALLING = "Downloading";

let isInstalling = false;

function getDialog(): HTMLDialogElement
{
    return getById<HTMLDialogElement>("update");
}

function setInstalling(isBusy: boolean): void
{
    const install = getById<HTMLButtonElement>("install");

    isInstalling = isBusy;
    install.disabled = isBusy;
    install.textContent = isBusy ? INSTALLING : INSTALL;
    getById<HTMLButtonElement>("later").disabled = isBusy;
}

export function showOffer({ version, current }: Offer): void
{
    const dialog = getDialog();

    getById("update-text").textContent =
        `AppCord ${version} is available. You have version ${current}.`;
    getById("update-problem").hidden = true;
    if (!dialog.open) {
        dialog.showModal();
    }
}

/** The app restarts by itself when this works. */
async function installUpdate(): Promise<void>
{
    const problem = getById("update-problem");

    problem.hidden = true;
    setInstalling(true);
    try {
        await invoke("install_update");
    } catch (error) {
        problem.textContent = `The update failed: ${error}`;
        problem.hidden = false;
    }
    setInstalling(false);
}

/** The Escape key also closes a dialog, but not during the installation. */
export function bindUpdateDialog(): void
{
    const dialog = getDialog();

    getById("install").onclick = () => void installUpdate();
    getById("later").onclick = () => dialog.close();
    dialog.onclose = () => void invoke("postpone_update");
    dialog.oncancel = (event) => {
        if (isInstalling) {
            event.preventDefault();
        }
    };
}

/** Shows an update that was found while the window was closed. */
export async function showPendingUpdate(): Promise<void>
{
    const offer = await invoke<Offer | null>("get_update");

    if (offer) {
        showOffer(offer);
    }
}

export async function checkForUpdate(): Promise<void>
{
    try {
        const offer = await invoke<Offer | null>("check_update");
        if (offer) {
            showOffer(offer);
        } else {
            notify("AppCord is up to date.");
        }
    } catch (error) {
        notify(`Could not check for updates: ${error}`);
    }
}
