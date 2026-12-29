import { createNode, createText } from "../dom";

const HEAD = [
    "_____________",
    "\\(@)~~~~~(@)/",
    " )_/|/|\\|\\_( ",
    "  =========  ",
];
const FOOT = [
    "  =========  ",
    "  )_______(  ",
    " /_________\\ ",
    "|___________|",
];
const SHAFT = "   |||||||   ";
const SHAFT_HEIGHT = 80;

/** The shaft is longer than needed: the page crops it. */
export function createColumn(): HTMLElement
{
    const shaft = new Array<string>(SHAFT_HEIGHT).fill(SHAFT);
    const parts = [HEAD, shaft, FOOT].map((lines) =>
        createText("span", lines.join("\n")),
    );
    const props = { className: "column", ariaHidden: "true" };

    return createNode("pre", props, ...parts);
}
