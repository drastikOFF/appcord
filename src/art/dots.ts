import { GRID } from "./dither";
import { getNoise } from "./noise";

export const DOT = 2;

const LINE_COUNT = 7;
const LINE_TOP = 16;
const LINE_HEIGHT = 30;
const LINE_START = 0.6;
const LINE_OVERLAP = 40;
const LINE_STEP = 8;
const LINE_HOLES = 0.35;
const LOOSE_WIDTH = 0.46;
const LOOSE_SHARE = 0.92;
const SPEED = 0.05;
const SPEED_RANGE = 0.12;
const FADE = 1.15;
const REACH = 60;
const REACH_RANGE = 0.75;
const SIZE_RANGE = 5;
const SIZE_RARITY = 5;
const RUN_RANGE = 4;
const BAND = 4;
const ROW_STEP = 3;

/** Each use of the noise has its own seed. */
enum Seed {
    Loose = 1,
    Position,
    LineStart,
    Speed,
    LineHole,
    Fade,
    Reach = 8,
    Size,
    Run,
}

/** Where to draw, and how long the dots have been drifting. */
export type Frame = {
    context: CanvasRenderingContext2D;
    left: number;
    top: number;
    clock: number;
};

function drawScanLine({ context, left, top }: Frame, line: number): void
{
    const y = top + LINE_TOP + line * LINE_HEIGHT;
    let x = getNoise(line, 1, Seed.LineStart) * left * LINE_START;

    while (x < left + LINE_OVERLAP) {
        if (getNoise(x, line, Seed.LineHole) > LINE_HOLES) {
            context.fillRect(Math.round(x), y, DOT, DOT);
        }
        x += LINE_STEP;
    }
}

export function drawScanLines(frame: Frame): void
{
    for (let line = 0; line < LINE_COUNT; line++) {
        drawScanLine(frame, line);
    }
}

/** How far a dot has traveled, from 0 to 1. Its whole band moves together. */
function getWay(x: number, y: number, clock: number): number
{
    const band = Math.floor(y / BAND);
    const speed = SPEED + getNoise(band, 0, Seed.Speed) * SPEED_RANGE;

    return (getNoise(x, y, Seed.Position) + clock * speed) % 1;
}

function getSize(x: number, y: number): number
{
    const luck = getNoise(x, y, Seed.Size) ** SIZE_RARITY;

    return DOT * (1 + Math.floor(luck * SIZE_RANGE));
}

/** A loose dot drifts to the left, and fades by becoming rare. */
function drawLooseDot(frame: Frame, x: number, y: number, loose: number): void
{
    const { context, left, top, clock } = frame;
    const way = getWay(x, y, clock);
    const range = getNoise(Math.floor(y / BAND), 7, Seed.Reach) * left;
    const reach = REACH + range * REACH_RANGE;
    const size = getSize(x, y);
    const luck = getNoise(x, y, Seed.Run) * RUN_RANGE * loose;
    const column = Math.round((left + x * DOT - way * reach) / DOT);
    const row = y - (y % ROW_STEP);

    if (getNoise(x, y, Seed.Fade) >= way * FADE) {
        const width = size * (1 + Math.floor(luck));
        context.fillRect(column * DOT, top + row * DOT, width, size);
    }
}

function drawDot(frame: Frame, x: number, y: number): void
{
    const { context, left, top } = frame;
    const loose = Math.max(0, 1 - x / (GRID * LOOSE_WIDTH));

    if (getNoise(x, y, Seed.Loose) < loose * LOOSE_SHARE) {
        drawLooseDot(frame, x, y, loose);
    } else {
        context.fillRect(left + x * DOT, top + y * DOT, DOT, DOT);
    }
}

export function drawDots(frame: Frame, dots: Uint8Array): void
{
    for (let i = 0; i < dots.length; i++) {
        if (dots[i]) {
            drawDot(frame, i % GRID, Math.floor(i / GRID));
        }
    }
}
