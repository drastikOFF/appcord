import { animate, isStill } from "./animation";
import { createCanvas } from "./canvas";
import { ditherPicture, GRID } from "./dither";
import { DOT, drawDots, drawScanLines } from "./dots";
import { drawInitial } from "./initial";

const RATE = 14;
const MAX_STEP = 0.2;
const MARGIN = 28;
const SIZE = GRID * DOT;

/** A logo in dots. They drift away while the app is on Discord. */
class Stage {
    isLive = false;
    private readonly context = createCanvas(0, 0);
    private source: CanvasImageSource | null = null;
    private dots: Uint8Array = new Uint8Array();
    private isLight = false;
    private isDirty = true;
    private clock = 0;
    private previous = 0;

    constructor()
    {
        const observer = new ResizeObserver(() => {
            this.isDirty = true;
        });

        this.canvas.ariaHidden = "true";
        observer.observe(this.canvas);
        animate(this.canvas, RATE, (now) => this.advance(now), true);
    }

    get canvas(): HTMLCanvasElement
    {
        return this.context.canvas;
    }

    show(picture: ImageBitmap | null, letter: string): void
    {
        this.source = picture ?? drawInitial(letter);
        this.updateDots();
    }

    setLight(isLight: boolean): void
    {
        this.isLight = isLight;
        this.updateDots();
    }

    private updateDots(): void
    {
        if (this.source) {
            this.dots = ditherPicture(this.source, this.isLight);
        }
        this.isDirty = true;
    }

    private advance(now: number): void
    {
        const isMoving = this.isLive && !isStill();

        if (isMoving) {
            this.clock += Math.min(MAX_STEP, now - this.previous);
        }
        this.previous = now;
        if (isMoving || this.isDirty) {
            this.draw();
        }
        this.isDirty = false;
    }

    private resize(width: number, height: number): void
    {
        const scale = Math.max(1, Math.round(devicePixelRatio));
        const { canvas, context } = this;

        if (canvas.width !== width * scale) {
            canvas.width = width * scale;
        }
        if (canvas.height !== height * scale) {
            canvas.height = height * scale;
        }
        context.setTransform(scale, 0, 0, scale, 0, 0);
        context.clearRect(0, 0, width, height);
        context.fillStyle = getComputedStyle(canvas).color;
    }

    private draw(): void
    {
        const { canvas, context, clock } = this;
        const { clientWidth: width, clientHeight: height } = canvas;
        const left = width - SIZE - MARGIN;
        const top = Math.round((height - SIZE) / 2);
        const frame = { context, left, top, clock };

        if (width > 0) {
            this.resize(width, height);
            drawScanLines(frame);
            drawDots(frame, this.dots);
        }
    }
}

export const stage = new Stage();
