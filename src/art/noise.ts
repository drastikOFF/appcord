const X_FACTOR = 127.1;
const Y_FACTOR = 311.7;
const SEED_FACTOR = 74.7;
const SCALE = 43758.5453;

/** The same arguments always give the same number, between 0 and 1. */
export function getNoise(x: number, y: number, seed: number): number
{
    const angle = x * X_FACTOR + y * Y_FACTOR + seed * SEED_FACTOR;
    const value = Math.sin(angle) * SCALE;

    return value - Math.floor(value);
}
