import { createCanvas, getLight, isOpaque, readPixels } from "./canvas";

export const GRID = 104;

const LOW_SHARE = 0.03;
const HIGH_SHARE = 0.97;
const FLAT_CONTRAST = 0.08;
const MIN_LEVEL = 0.1;
const LEVEL_RANGE = 0.9;
const THRESHOLD = 0.5;

/** Where the rounding error of a dot goes: x, y, and a share out of 16. */
const NEIGHBORS = [
    [1, 0, 7],
    [-1, 1, 3],
    [0, 1, 5],
    [1, 1, 1],
];
const SHARES = 16;

type Range = { low: number; high: number };

function samplePicture(source: CanvasImageSource): ImageData
{
    const context = createCanvas(GRID, GRID, true);

    context.imageSmoothingQuality = "high";
    context.drawImage(source, 0, 0, GRID, GRID);
    return readPixels(context);
}

function findRange(light: Float32Array, image: ImageData): Range
{
    const visible = light.filter((_, i) => isOpaque(image, i)).sort();
    const low = visible[Math.floor(visible.length * LOW_SHARE)] ?? 0;
    const high = visible[Math.floor(visible.length * HIGH_SHARE)] ?? 1;

    return { low, high };
}

/** Uses the whole range, so that a logo close to the background shows. */
function stretchLight(value: number, range: Range, isInverted: boolean): number
{
    const contrast = range.high - range.low;
    const level = Math.min(1, Math.max(0, (value - range.low) / contrast));

    if (contrast < FLAT_CONTRAST) {
        return MIN_LEVEL + LEVEL_RANGE;
    }
    return MIN_LEVEL + (isInverted ? 1 - level : level) * LEVEL_RANGE;
}

function spreadError(light: Float32Array, index: number, error: number): void
{
    const column = index % GRID;

    for (const [x, y, share] of NEIGHBORS) {
        const isInside = column + x >= 0 && column + x < GRID;
        const target = index + y * GRID + x;
        if (isInside && target < light.length) {
            light[target] += (error * share) / SHARES;
        }
    }
}

/**
 * Reduces a picture to dots, on or off (Floyd-Steinberg). They stand for its
 * light parts, or for its dark parts when `isInverted`.
 */
export function ditherPicture(
    source: CanvasImageSource,
    isInverted: boolean,
): Uint8Array
{
    const image = samplePicture(source);
    const dots = new Uint8Array(GRID * GRID);
    const raw = new Float32Array(dots.length).map((_, i) => getLight(image, i));
    const range = findRange(raw, image);
    const light = raw.map((value) => stretchLight(value, range, isInverted));

    for (let i = 0; i < dots.length; i++) {
        if (isOpaque(image, i)) {
            dots[i] = light[i] > THRESHOLD ? 1 : 0;
            spreadError(light, i, light[i] - dots[i]);
        }
    }
    return dots;
}
