import { createCanvas, isOpaque, readPixels } from "./canvas";

const SIZE = 26;
const HEIGHT = 32;
const OVERLAP = 3;
const LINE_WIDTH = 1.3;
const FONT = '700 30px "Cousine", monospace';

/** `letter` is the position of the letter in the word. */
export type Pixel = { x: number; y: number; letter: number };

function drawLetter(char: string): ImageData
{
    const context = createCanvas(SIZE * 3, HEIGHT, true);
    const center = context.canvas.width / 2;

    context.font = FONT;
    context.textAlign = "center";
    context.lineWidth = LINE_WIDTH;
    context.fillText(char, center, SIZE);
    context.strokeText(char, center, SIZE);
    return readPixels(context);
}

function readLetter(char: string, letter: number): Pixel[]
{
    const image = drawLetter(char);
    const start = letter * (SIZE - OVERLAP) - SIZE;
    const pixels: Pixel[] = [];

    for (let i = 0; i < image.width * image.height; i++) {
        if (isOpaque(image, i)) {
            const y = Math.floor(i / image.width);
            pixels.push({ x: start + (i % image.width), y, letter });
        }
    }
    return pixels;
}

export function readWord(word: string): Pixel[]
{
    return [...word].flatMap(readLetter);
}

export function getWidth(word: string): number
{
    return word.length * (SIZE - OVERLAP) + OVERLAP;
}
