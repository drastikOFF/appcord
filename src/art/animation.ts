const MILLISECONDS = 1000;

const reducedMotion = matchMedia("(prefers-reduced-motion: reduce)");

type Draw = (seconds: number) => void;

export function isStill(): boolean
{
    return reducedMotion.matches;
}

/**
 * Draws at a constant rate while `node` is in the page. The animation ends
 * when `node` leaves the page, unless it is `reusable`.
 */
export function animate(
    node: Element,
    rate: number,
    draw: Draw,
    reusable = false,
): void
{
    let last = 0;
    const step = (now: number) => {
        if (node.isConnected && now - last >= MILLISECONDS / rate) {
            last = now;
            draw(now / MILLISECONDS);
        }
        if (node.isConnected || reusable) {
            requestAnimationFrame(step);
        }
    };

    requestAnimationFrame(step);
}
