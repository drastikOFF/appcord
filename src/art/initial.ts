import { createCanvas } from "./canvas";

const SIZE = 416;
const FONT = '457.6px "Jacquard 24", serif';

/** The first letter of an app, for when it has no logo. */
export function drawInitial(letter: string): HTMLCanvasElement
{
    const context = createCanvas(SIZE, SIZE);
    const center = SIZE / 2;

    context.fillStyle = "#fff";
    context.textAlign = "center";
    context.font = FONT;
    const box = context.measureText(letter);
    const height = box.actualBoundingBoxAscent - box.actualBoundingBoxDescent;
    context.fillText(letter, center, center + height / 2);
    return context.canvas;
}
