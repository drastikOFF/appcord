import { getWidth, type Pixel, readWord } from "./letters";

const DEPTH = 7;
const FRONT = -DEPTH / 2;
const BACK = DEPTH / 2;
const SIDE_STEP = 0.4;
const LINE_HEIGHT = 25;
const TOP = 4;
const TEXTURES = "X%8#";
const CORNERS = [
    [0.25, 0.25],
    [0.25, 0.75],
    [0.75, 0.25],
    [0.75, 0.75],
];

/** The direction of each side of a pixel, and its character. */
const SIDES: [number, number, string][] = [
    [-1, 0, ":"],
    [1, 0, ":"],
    [0, -1, "."],
    [0, 1, "."],
];

/** A character somewhere on the surface of the letters. */
export type Point = { x: number; y: number; z: number; char: string };

function getKey(x: number, y: number): string
{
    return `${x},${y}`;
}

function buildFaces({ x, y }: Pixel, char: string): Point[]
{
    return CORNERS.flatMap(([dx, dy]) => [
        { x: x + dx, y: y + dy, z: FRONT, char },
        { x: x + dx, y: y + dy, z: BACK, char },
    ]);
}

function buildSides({ x, y }: Pixel, taken: Set<string>): Point[]
{
    const sides = SIDES.filter(
        ([dx, dy]) => !taken.has(getKey(x + dx, y + dy)),
    );
    const points: Point[] = [];

    for (let z = FRONT + SIDE_STEP; z < BACK; z += SIDE_STEP) {
        for (const [dx, dy, char] of sides) {
            const side = { x: x + (dx + 1) / 2, y: y + (dy + 1) / 2 };
            points.push({ ...side, z, char });
        }
    }
    return points;
}

function buildWord(word: string, line: number, lineCount: number): Point[]
{
    const pixels = readWord(word);
    const taken = new Set(pixels.map(({ x, y }) => getKey(x, y)));
    const left = getWidth(word) / 2;
    const top = TOP - (line - lineCount / 2) * LINE_HEIGHT;
    const points = pixels.flatMap((pixel) => {
        const texture = TEXTURES[(pixel.letter + line) % TEXTURES.length];
        return [...buildFaces(pixel, texture), ...buildSides(pixel, taken)];
    });

    return points.map(({ x, y, z, char }) => {
        return { x: x - left, y: y - top, z, char };
    });
}

export function buildWords(words: string[]): Point[]
{
    return words.flatMap((word, line) => buildWord(word, line, words.length));
}
