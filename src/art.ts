/**
 * The drawings of the interface: a logo in 1-bit dither that dissolves into signal, words in volume
 * drawn with characters, and columns.
 */

const still = matchMedia("(prefers-reduced-motion: reduce)");

/** Repeatable noise between 0 and 1. */
function noise(a: number, b: number, seed: number) {
  const n = Math.sin(a * 127.1 + b * 311.7 + seed * 74.7) * 43758.5453;
  return n - Math.floor(n);
}

/** Calls `draw` at a low, constant rate while `node` is in the page. Leaving it ends the calls, unless `once` is false. */
function animate(node: Element, fps: number, draw: (time: number) => void, once = true) {
  let last = 0;
  const step = (now: number) => {
    if (once && !node.isConnected) return;
    if (node.isConnected && now - last >= 1000 / fps) {
      last = now;
      draw(now / 1000);
    }
    requestAnimationFrame(step);
  };
  requestAnimationFrame(step);
}

const GRID = 104;
const DOT = 2;

/**
 * Reduces a picture to GRID x GRID dots, on or off (Floyd-Steinberg). Dots stand for the light
 * parts, or for the dark parts when they are drawn in black on a light background.
 */
function dither(source: CanvasImageSource, dark: boolean): Uint8Array {
  const canvas = document.createElement("canvas");
  canvas.width = canvas.height = GRID;
  const ctx = canvas.getContext("2d", { willReadFrequently: true })!;
  ctx.imageSmoothingQuality = "high";
  ctx.drawImage(source, 0, 0, GRID, GRID);
  const { data } = ctx.getImageData(0, 0, GRID, GRID);
  const light = new Float32Array(GRID * GRID);
  const opaque: number[] = [];
  for (let i = 0; i < light.length; i++) {
    light[i] = (0.299 * data[i * 4] + 0.587 * data[i * 4 + 1] + 0.114 * data[i * 4 + 2]) / 255;
    if (data[i * 4 + 3] > 127) opaque.push(light[i]);
  }
  // Stretch the contrast, so that a logo close to the background stays visible.
  opaque.sort((a, b) => a - b);
  const low = opaque[Math.floor(opaque.length * 0.03)] ?? 0;
  const high = opaque[Math.floor(opaque.length * 0.97)] ?? 1;
  const flat = high - low < 0.08;
  for (let i = 0; i < light.length; i++) {
    const bright = Math.min(1, Math.max(0, (light[i] - low) / (high - low)));
    const level = flat ? 1 : dark ? 1 - bright : bright;
    light[i] = data[i * 4 + 3] > 127 ? 0.1 + level * 0.9 : 0;
  }
  const dots = new Uint8Array(GRID * GRID);
  for (let y = 0; y < GRID; y++) {
    for (let x = 0; x < GRID; x++) {
      const i = y * GRID + x;
      if (data[i * 4 + 3] <= 127) continue;
      dots[i] = light[i] > 0.5 ? 1 : 0;
      const error = light[i] - dots[i];
      if (x + 1 < GRID) light[i + 1] += (error * 7) / 16;
      if (y + 1 < GRID) {
        if (x) light[i + GRID - 1] += (error * 3) / 16;
        light[i + GRID] += (error * 5) / 16;
        if (x + 1 < GRID) light[i + GRID + 1] += error / 16;
      }
    }
  }
  return dots;
}

/** The initial of an app, for when it has no logo. */
function initial(letter: string) {
  const canvas = document.createElement("canvas");
  canvas.width = canvas.height = GRID * 4;
  const ctx = canvas.getContext("2d")!;
  ctx.fillStyle = "#fff";
  ctx.textAlign = "center";
  ctx.font = `${GRID * 4.4}px "Jacquard 24", serif`;
  const { actualBoundingBoxAscent: up, actualBoundingBoxDescent: down } = ctx.measureText(letter);
  ctx.fillText(letter, GRID * 2, GRID * 2 + (up - down) / 2);
  return canvas;
}

export type Stage = {
  canvas: HTMLCanvasElement;
  /** Shows a picture, or the letter if there is none. */
  show(picture: ImageBitmap | null, letter: string): void;
  /** Whether the dots stream away. They do only while the app is on Discord. */
  live: boolean;
  /** Follows a change of theme. */
  setLight(light: boolean): void;
};

export function createStage(): Stage {
  const canvas = document.createElement("canvas");
  canvas.setAttribute("aria-hidden", "true");
  let dots: Uint8Array = new Uint8Array(GRID * GRID);
  let clock = 0;
  let previous = 0;
  let dirty = true;
  let light = false;
  let source: CanvasImageSource | null = null;

  function draw() {
    const { clientWidth: width, clientHeight: height } = canvas;
    if (!width) return;
    const scale = Math.max(1, Math.round(devicePixelRatio));
    if (canvas.width !== width * scale || canvas.height !== height * scale) {
      canvas.width = width * scale;
      canvas.height = height * scale;
    }
    const ctx = canvas.getContext("2d")!;
    ctx.setTransform(scale, 0, 0, scale, 0, 0);
    ctx.clearRect(0, 0, width, height);
    ctx.fillStyle = getComputedStyle(canvas).color;
    const left = width - GRID * DOT - 28;
    const top = Math.round((height - GRID * DOT) / 2);

    // Dotted scan lines behind the title.
    for (let line = 0; line < 7; line++) {
      const y = top + 16 + line * 30;
      const from = noise(line, 1, 3) * left * 0.6;
      for (let x = from; x < left + 40; x += 8) if (noise(x, line, 5) > 0.35) ctx.fillRect(Math.round(x), y, 2, 2);
    }

    for (let y = 0; y < GRID; y++) {
      for (let x = 0; x < GRID; x++) {
        if (!dots[y * GRID + x]) continue;
        const loose = Math.max(0, 1 - x / (GRID * 0.46));
        if (noise(x, y, 1) >= loose * 0.92) {
          ctx.fillRect(left + x * DOT, top + y * DOT, DOT, DOT);
          continue;
        }
        // This dot has come off: it travels left in its band, and fades by becoming rare.
        const way = (noise(x, y, 2) + clock * (0.05 + noise(y >> 2, 0, 4) * 0.12)) % 1;
        if (noise(x, y, 6) < way * 1.15) continue;
        const reach = 60 + noise(y >> 2, 7, 8) * (left * 0.75);
        const size = DOT * (1 + Math.floor(noise(x, y, 9) ** 5 * 5));
        const run = size * (1 + Math.floor(noise(x, y, 10) * 4 * loose));
        ctx.fillRect(Math.round((left + x * DOT - way * reach) / 2) * 2, top + (y - (y % 3)) * DOT, run, size);
      }
    }
  }

  const stage: Stage = {
    canvas,
    live: false,
    show(picture, letter) {
      source = picture ?? initial(letter);
      dots = dither(source, light);
      dirty = true;
    },
    setLight(value) {
      light = value;
      if (source) dots = dither(source, light);
      dirty = true;
    },
  };
  new ResizeObserver(() => (dirty = true)).observe(canvas);
  animate(canvas, 14, (now) => {
    const moving = stage.live && !still.matches;
    if (moving) clock += Math.min(0.2, now - previous);
    previous = now;
    if (moving || dirty) draw();
    dirty = false;
  }, false);
  return stage;
}

/** The pixels of a word drawn in heavy letters, with the position of the letter in the word. */
function pixels(word: string) {
  const size = 26;
  const canvas = document.createElement("canvas");
  canvas.width = size * word.length;
  canvas.height = size + 6;
  const ctx = canvas.getContext("2d", { willReadFrequently: true })!;
  ctx.font = `700 ${size + 4}px "Cousine", monospace`;
  ctx.textAlign = "center";
  ctx.lineWidth = 1.3;
  ctx.fillStyle = ctx.strokeStyle = "#000";
  const lit: { x: number; y: number; letter: number }[] = [];
  [...word].forEach((char, letter) => {
    ctx.clearRect(0, 0, canvas.width, canvas.height);
    ctx.fillText(char, (letter + 0.5) * size, size);
    ctx.strokeText(char, (letter + 0.5) * size, size);
    const { data } = ctx.getImageData(0, 0, canvas.width, canvas.height);
    // Letters sit closer than the squares they were drawn in.
    for (let i = 3; i < data.length; i += 4) {
      const pixel = (i - 3) / 4;
      if (data[i] > 127) lit.push({ x: (pixel % canvas.width) - letter * 3, y: Math.floor(pixel / canvas.width), letter });
    }
  });
  return { lit, width: (size - 3) * word.length + 3 };
}

/** Words carved in characters, slowly turning. Each letter has its own texture. */
export function createMonument(words: string[]) {
  const pre = document.createElement("pre");
  pre.className = "monument";
  pre.setAttribute("aria-hidden", "true");
  const COLUMNS = 136;
  const ROWS = 48;
  const DEPTH = 7;
  const TEXTURES = "X%8#";
  const LINE = 25;

  // Points on the surface: x, y, z, and the character that suits the face.
  const points: [number, number, number, string][] = [];
  words.forEach((word, line) => {
    const { lit, width } = pixels(word);
    const has = new Set(lit.map((p) => p.y * 1000 + p.x));
    for (const p of lit) {
      const x = p.x - width / 2;
      const y = p.y - 4 + (line - words.length / 2) * LINE;
      const texture = TEXTURES[(p.letter + line) % TEXTURES.length];
      for (const a of [0.25, 0.75]) for (const b of [0.25, 0.75]) points.push([x + a, y + b, -DEPTH / 2, texture], [x + a, y + b, DEPTH / 2, texture]);
      for (let z = -DEPTH / 2 + 0.4; z < DEPTH / 2; z += 0.4) {
        if (!has.has(p.y * 1000 + p.x - 1)) points.push([x, y + 0.5, z, ":"]);
        if (!has.has(p.y * 1000 + p.x + 1)) points.push([x + 1, y + 0.5, z, ":"]);
        if (!has.has((p.y - 1) * 1000 + p.x)) points.push([x + 0.5, y, z, "."]);
        if (!has.has((p.y + 1) * 1000 + p.x)) points.push([x + 0.5, y + 1, z, "."]);
      }
    }
  });

  function draw(time: number) {
    const turn = still.matches ? 0.3 : Math.sin(time * 0.4 + 0.9) * 0.38;
    const [sin, cos] = [Math.sin(turn), Math.cos(turn)];
    const [tiltSin, tiltCos] = [Math.sin(0.3), Math.cos(0.3)];
    const cells: string[] = new Array(COLUMNS * ROWS).fill(" ");
    const near = new Float32Array(COLUMNS * ROWS).fill(Infinity);
    for (const [x, y, z, char] of points) {
      const rx = x * cos + z * sin;
      const rz = z * cos - x * sin;
      const ry = y * tiltCos + rz * tiltSin;
      const depth = rz * tiltCos - y * tiltSin;
      const column = Math.round(COLUMNS / 2 + rx * 1.38);
      const row = Math.round(ROWS / 2 + ry * 0.75);
      if (column < 0 || column >= COLUMNS || row < 0 || row >= ROWS) continue;
      const cell = row * COLUMNS + column;
      if (depth < near[cell]) {
        near[cell] = depth;
        cells[cell] = char;
      }
    }
    const lines = Array.from({ length: ROWS }, (_, r) => cells.slice(r * COLUMNS, (r + 1) * COLUMNS).join(""));
    pre.textContent = lines.join("\n");
  }

  draw(0);
  if (!still.matches) animate(pre, 12, draw);
  return pre;
}

/** A column in characters. Its shaft is longer than needed: the page crops it. */
export function createColumn() {
  const pre = document.createElement("pre");
  pre.className = "column";
  pre.setAttribute("aria-hidden", "true");
  const head = ["_____________", "\\(@)~~~~~(@)/", " )_/|/|\\|\\_( ", "  =========  "];
  const foot = ["  =========  ", "  )_______(  ", " /_________\\ ", "|___________|"];
  const part = (lines: string[]) => Object.assign(document.createElement("span"), { textContent: lines.join("\n") });
  pre.append(part(head), part(Array(80).fill("   |||||||   ")), part(foot));
  return pre;
}
