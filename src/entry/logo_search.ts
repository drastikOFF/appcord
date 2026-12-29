import { invoke } from "@tauri-apps/api/core";
import { createButton, createNode, createText } from "../dom";
import type { Logo } from "../types";
import type { EntryPage } from "./entry_page";
import { createInput } from "./fields";

const FIND = "Find a logo";
const SEARCHING = "Searching";
const NOT_FOUND = "No logo found. Paste a link instead.";
const PLACEHOLDER = "https:// link to an image";

export class LogoSearch {
    readonly input: HTMLInputElement;
    readonly button = createButton(FIND, () => void this.run(false));
    readonly list = createNode("div", { className: "logos" });

    constructor(private readonly page: EntryPage)
    {
        this.input = createInput(page.entry, "imageUrl", "Logo link", {
            type: "url",
            placeholder: PLACEHOLDER,
        });
        this.list.ariaLive = "polite";
    }

    private useLogo({ url }: Logo): void
    {
        this.page.entry.imageUrl = url;
        this.input.value = url;
        this.page.refresh();
    }

    private createChoice(logo: Logo): HTMLButtonElement
    {
        const label = `${logo.name} (${logo.source})`;
        const image = createNode("img", { src: logo.url, alt: label });
        const button = createButton("", () => this.useLogo(logo), "");

        image.onerror = () => button.remove();
        button.title = label;
        button.append(image);
        return button;
    }

    private showMessage(message: string): void
    {
        this.list.replaceChildren(createText("span", message));
    }

    private showLogos(logos: Logo[]): void
    {
        const choices = logos.map((logo) => this.createChoice(logo));

        this.list.replaceChildren(...choices);
        if (logos.length === 0) {
            this.showMessage(NOT_FOUND);
        }
    }

    private setBusy(isBusy: boolean): void
    {
        this.button.disabled = isBusy;
        this.button.textContent = isBusy ? SEARCHING : FIND;
    }

    /** With `canFill`, uses the best logo if its name matches. */
    async run(canFill: boolean): Promise<void>
    {
        const { name } = this.page.entry;

        if (!name.trim()) {
            return;
        }
        this.setBusy(true);
        try {
            const logos = await invoke<Logo[]>("find_logos", { name });
            if (canFill && !this.page.entry.imageUrl && logos[0]?.sure) {
                this.useLogo(logos[0]);
            }
            this.showLogos(logos);
        } catch (error) {
            this.showMessage(String(error));
        }
        this.setBusy(false);
    }
}
