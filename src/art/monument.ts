import { createNode } from "../dom";
import { animate, isStill } from "./animation";
import { buildWords, type Point } from "./volume";

const COLUMNS = 136;
const ROWS = 48;
const COLUMN_SCALE = 1.38;
const ROW_SCALE = 0.75;
const RATE = 12;
const TILT = 0.3;
const STILL_TURN = 0.3;
const MAX_TURN = 0.38;
const TURN_SPEED = 0.4;
const TURN_START = 0.9;

const tilt = { sin: Math.sin(TILT), cos: Math.cos(TILT) };

type Grid = { chars: string[]; depths: Float32Array };

function getTurn(time: number): number
{
    if (isStill()) {
        return STILL_TURN;
    }
    return Math.sin(time * TURN_SPEED + TURN_START) * MAX_TURN;
}

/** Turns around the vertical axis, then tilts toward the viewer. */
function rotatePoint({ x, y, z, char }: Point, turn: number): Point
{
    const side = x * Math.cos(turn) + z * Math.sin(turn);
    const depth = z * Math.cos(turn) - x * Math.sin(turn);

    return {
        x: side,
        y: y * tilt.cos + depth * tilt.sin,
        z: depth * tilt.cos - y * tilt.sin,
        char,
    };
}

/** Only the point closest to the viewer is visible in a cell. */
function plotPoint({ chars, depths }: Grid, { x, y, z, char }: Point): void
{
    const column = Math.round(COLUMNS / 2 + x * COLUMN_SCALE);
    const row = Math.round(ROWS / 2 + y * ROW_SCALE);
    const cell = row * COLUMNS + column;
    const isInside = column >= 0 && column < COLUMNS && row >= 0 && row < ROWS;

    if (isInside && z < depths[cell]) {
        depths[cell] = z;
        chars[cell] = char;
    }
}

function renderPoints(points: Point[], time: number): string
{
    const turn = getTurn(time);
    const chars = new Array<string>(COLUMNS * ROWS).fill(" ");
    const depths = new Float32Array(chars.length).fill(Infinity);
    const lines: string[] = [];

    for (const point of points) {
        plotPoint({ chars, depths }, rotatePoint(point, turn));
    }
    for (let start = 0; start < chars.length; start += COLUMNS) {
        lines.push(chars.slice(start, start + COLUMNS).join(""));
    }
    return lines.join("\n");
}

/** Words carved in characters, slowly turning. */
export function createMonument(words: string[]): HTMLElement
{
    const points = buildWords(words);
    const props = { className: "monument", ariaHidden: "true" };
    const monument = createNode("pre", props, renderPoints(points, 0));

    if (!isStill()) {
        animate(monument, RATE, (time) => {
            monument.textContent = renderPoints(points, time);
        });
    }
    return monument;
}
