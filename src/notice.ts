import { createText, getById } from "./dom";

const DURATION = 6000;

let timer = 0;

function clearNotice(): void
{
    getById("notice").replaceChildren();
}

export function notify(message: string): void
{
    const text = createText("span", message, "tag");

    clearTimeout(timer);
    text.title = message;
    getById("notice").replaceChildren(text);
    timer = window.setTimeout(clearNotice, DURATION);
}
