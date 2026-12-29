import { createNode, createText } from "../dom";
import type { Button, Entry } from "../types";
import { hasImage } from "./entry";
import { KINDS } from "./kinds";

const UNNAMED = "Name";
const SAMPLE_TIME = "12:34";

function createLogo(entry: Entry): HTMLElement
{
    const logo = createText("div", "?", "logo");

    if (hasImage(entry)) {
        const image = createNode("img", { src: entry.imageUrl, alt: "" });
        image.onerror = () => image.remove();
        logo.append(image);
    }
    return logo;
}

function createLinks(buttons: Button[]): HTMLElement
{
    const links = buttons.map(({ label }) => createText("span", label));

    return createNode("div", { className: "links" }, ...links);
}

/** Discord only puts the name inside the card for the Playing type. */
function createLines(entry: Entry): HTMLElement
{
    const time = entry.showElapsed ? SAMPLE_TIME : "";
    const [title, ...lines] = [entry.details, entry.state, time];
    const isPlaying = entry.kind === "playing";
    const strong = isPlaying ? entry.name || UNNAMED : title;
    const others = isPlaying ? [title, ...lines] : lines;
    const texts = others.filter(Boolean).map((line) => createText("p", line));

    return createNode("div", {}, createText("strong", strong), ...texts);
}

function getTitle(entry: Entry): string
{
    const { title } = KINDS[entry.kind];

    if (entry.kind === "playing") {
        return title;
    }
    return `${title} ${entry.name || UNNAMED}`;
}

/** What other people see on the profile. */
export function createPreview(entry: Entry): HTMLElement
{
    const buttons = entry.buttons.filter(({ label }) => label);
    const card = createNode(
        "section",
        { className: "preview" },
        createText("h3", "On your profile"),
        createText("p", getTitle(entry), "kind"),
        createLogo(entry),
        createLines(entry),
    );

    if (buttons.length > 0) {
        card.append(createLinks(buttons));
    }
    return card;
}
