import { getVersion } from "@tauri-apps/api/app";
import { disable, enable, isEnabled } from "@tauri-apps/plugin-autostart";
import { createColumn } from "../art/column";
import { changeConfig } from "../commands";
import { createButton, createNode, createText, getById } from "../dom";
import { notify } from "../notice";
import { state } from "../state";
import { checkForUpdate } from "../updates";

/** `apply` tells whether the change worked. */
type Option = {
    label: string;
    hint: string;
    checked: boolean;
    apply: (checked: boolean) => Promise<boolean>;
};

function createOption({ label, hint, checked, apply }: Option): HTMLElement
{
    const box = createNode("input", { type: "checkbox", checked });
    const text = createNode("span", {}, label, createText("small", hint));

    box.onchange = async () => {
        const isApplied = await apply(box.checked);
        box.checked = isApplied ? box.checked : !box.checked;
    };
    return createNode("label", { className: "check" }, box, text);
}

async function setAutostart(isWanted: boolean): Promise<boolean>
{
    try {
        await (isWanted ? enable() : disable());
        return true;
    } catch (error) {
        notify(`Could not change this setting: ${error}`);
        return false;
    }
}

function createAutostartOption(checked: boolean): HTMLElement
{
    return createOption({
        label: "Start with the computer",
        hint: "AppCord opens in the background when you log in.",
        checked,
        apply: setAutostart,
    });
}

function createSingleOption(): HTMLElement
{
    const { config, slots } = state;

    return createOption({
        label: "Show one app at a time",
        hint:
            `Otherwise, up to ${slots} appear, `
            + "the most recently opened first.",
        checked: config.single,
        apply: (single) => changeConfig("set_single", { single }),
    });
}

async function runUpdateCheck(button: HTMLButtonElement): Promise<void>
{
    button.disabled = true;
    await checkForUpdate();
    button.disabled = false;
}

function createUpdateButton(): HTMLButtonElement
{
    const button = createButton(
        "Check for updates",
        () => void runUpdateCheck(button),
        "tag strong",
    );

    return button;
}

/** Another page may have been opened while the settings were loading. */
export async function renderSettings(): Promise<void>
{
    const isAutomatic = await isEnabled().catch(() => false);
    const version = await getVersion();
    const page = createNode(
        "div",
        { className: "settings" },
        createText("h2", "Settings"),
        createAutostartOption(isAutomatic),
        createSingleOption(),
        createText("p", `Version ${version}`),
        createUpdateButton(),
    );
    const parts = [createColumn(), page, createColumn()];

    if (state.view === "settings") {
        const temple = createNode("div", { className: "temple" }, ...parts);
        getById("main").replaceChildren(temple);
    }
}
