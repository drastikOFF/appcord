import { createButton, createText, getById } from "./dom";

const DURATION = 6000;

let timer = 0;

function clearNotice(): void
{
    getById("notice").replaceChildren();
}

function showMessage(message: string): void
{
    const text = createText("span", message, "tag");

    clearTimeout(timer);
    text.title = message;
    getById("notice").replaceChildren(text);
}

export function notify(message: string): void
{
    showMessage(message);
    timer = window.setTimeout(clearNotice, DURATION);
}

/** Stays until the button is clicked, or until another notice. */
export function offer(message: string, label: string, run: () => void): void
{
    const button = createButton(label, () => {
        clearNotice();
        run();
    });

    showMessage(message);
    getById("notice").append(button);
}
