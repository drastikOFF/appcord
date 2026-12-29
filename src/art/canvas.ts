type Context = CanvasRenderingContext2D;

const CHANNELS = 4;
const ALPHA = 3;
const OPAQUE = 127;
const WHITE = 255;
const RED = 0.299;
const GREEN = 0.587;
const BLUE = 0.114;

/** Reading pixels is faster when it is announced. */
export function createCanvas(
    width: number,
    height: number,
    willReadFrequently = false,
): Context
{
    const canvas = document.createElement("canvas");
    const context = canvas.getContext("2d", { willReadFrequently });

    canvas.width = width;
    canvas.height = height;
    return context as Context;
}

export function readPixels(context: Context): ImageData
{
    const { width, height } = context.canvas;

    return context.getImageData(0, 0, width, height);
}

export function isOpaque({ data }: ImageData, index: number): boolean
{
    return data[index * CHANNELS + ALPHA] > OPAQUE;
}

/** How bright a pixel looks, between 0 and 1. */
export function getLight({ data }: ImageData, index: number): number
{
    const start = index * CHANNELS;
    const [red, green, blue] = data.subarray(start, start + ALPHA);

    return (RED * red + GREEN * green + BLUE * blue) / WHITE;
}
