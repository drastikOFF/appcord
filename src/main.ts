import "@fontsource/cousine/latin-400.css";
import "@fontsource/cousine/latin-ext-400.css";
import "@fontsource/cousine/latin-700.css";
import "@fontsource/cousine/latin-ext-700.css";
import "@fontsource/jacquard-24/latin-400.css";
import "@fontsource/jacquard-24/latin-ext-400.css";
import "./style.css";
import { getVersion } from "@tauri-apps/api/app";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { disable, enable, isEnabled } from "@tauri-apps/plugin-autostart";
import { open } from "@tauri-apps/plugin-dialog";
import { relaunch } from "@tauri-apps/plugin-process";
import { check } from "@tauri-apps/plugin-updater";
import { createColumn, createMonument, createStage } from "./art";

type Kind = "playing" | "listening" | "watching" | "competing";
type Button = { label: string; url: string };
type Entry = {
  id: string;
  enabled: boolean;
  target: string;
  name: string;
  kind: Kind;
  details: string;
  state: string;
  imageUrl: string;
  showElapsed: boolean;
  buttons: Button[];
};
type Config = { entries: Entry[]; paused: boolean; single: boolean };
type Status = { state: "stopped" | "running" | "connecting" | "shown" | "error"; message?: string };
type Statuses = Record<string, Status>;
type App = { name: string; target: string };
type Logo = { name: string; url: string; source: string; sure: boolean };
type Snapshot = { config: Config; statuses: Statuses; slots: number };

/** Each type, as Discord titles its card. */
const KINDS: Record<Kind, { label: string; title: string }> = {
  playing: { label: "Playing", title: "Playing" },
  listening: { label: "Listening", title: "Listening to" },
  watching: { label: "Watching", title: "Watching" },
  competing: { label: "Competing", title: "Competing in" },
};

const $ = <T extends HTMLElement>(id: string) => document.getElementById(id) as T;
const main = $("main");
const picker = $<HTMLDialogElement>("picker");
const search = $<HTMLInputElement>("search");

let { config, statuses, slots } = await invoke<Snapshot>("snapshot");
let view: "home" | "entry" | "settings" = "home";
/** The entry being edited. It may hold unsaved changes. */
let draft: Entry | null = null;
let running: App[] = [];
const stage = createStage();
/** The status line under the title of the open entry. */
let statusLine: HTMLElement | null = null;

/** Creates an element. Text goes through textContent, never through HTML. */
function el<K extends keyof HTMLElementTagNameMap>(
  tag: K,
  props: Partial<HTMLElementTagNameMap[K]> = {},
  ...children: (Node | string)[]
): HTMLElementTagNameMap[K] {
  const node = document.createElement(tag);
  Object.assign(node, props);
  node.append(...children);
  return node;
}

function setTheme(light: boolean) {
  document.documentElement.classList.toggle("light", light);
  $("theme").textContent = light ? "Dark" : "Light";
  $("theme").title = `Switch to the ${light ? "dark" : "light"} theme`;
  stage.setLight(light);
  localStorage.setItem("theme", light ? "light" : "dark");
  // Colors the title bar on Windows and Linux.
  getCurrentWindow().setTheme(light ? "light" : "dark").catch(() => {});
}

let noticeTimer = 0;
function notify(message: string, action?: { label: string; run: () => void }) {
  const notice = $("notice");
  clearTimeout(noticeTimer);
  notice.replaceChildren(el("span", { className: "tag", textContent: message, title: message }));
  if (action) {
    const run = () => {
      notice.replaceChildren();
      action.run();
    };
    notice.append(el("button", { type: "button", className: "tag", textContent: action.label, onclick: run }));
  } else {
    noticeTimer = window.setTimeout(() => notice.replaceChildren(), 6000);
  }
}

/** Runs a backend command that returns the new config, and reports failures. */
async function change(command: string, args: Record<string, unknown>) {
  try {
    config = await invoke<Config>(command, args);
    return true;
  } catch (e) {
    notify(String(e));
    return false;
  } finally {
    renderSide();
  }
}

/** The state of an entry: one word for the list, and a sentence for its page. */
function describe(entry: Entry): { word: string; text: string } {
  const status = statuses[entry.id];
  switch (status?.state) {
    case "shown":
      return { word: "shown", text: "Shown on Discord" };
    case "connecting":
      return { word: "wait", text: "Connecting to Discord" };
    case "error":
      return { word: "error", text: status.message ?? "Discord refused this activity." };
    case "running":
      if (!entry.enabled) return { word: "off", text: "Turned off" };
      if (config.paused) return { word: "paused", text: "Running, paused" };
      return { word: "queued", text: config.single ? "Running, another app is shown" : `Running, ${slots} apps already shown` };
    default:
      return entry.enabled ? { word: "closed", text: "Not running" } : { word: "off", text: "Turned off" };
  }
}

function renderSide() {
  const shown = config.entries.filter((e) => statuses[e.id]?.state === "shown").length;
  $("tally").textContent = config.paused ? "Paused, nothing is shown" : `${shown} of ${slots} shown on Discord`;
  $("pause").setAttribute("aria-pressed", String(config.paused));
  $("pause").textContent = config.paused ? "Resume" : "Pause";
  const focused = (document.activeElement as HTMLElement | null)?.dataset.id;
  $("list").replaceChildren(
    ...config.entries.map((entry) => {
      const { word, text } = describe(entry);
      const button = el(
        "button",
        { type: "button", title: text, className: word, onclick: () => edit(entry) },
        el("span", { className: "name", textContent: entry.name }),
        el("span", { className: "word", textContent: word }),
      );
      button.dataset.id = entry.id;
      button.setAttribute("aria-current", String(view === "entry" && draft?.id === entry.id));
      return el("li", {}, button);
    }),
  );
  if (focused) document.querySelector<HTMLElement>(`[data-id="${CSS.escape(focused)}"]`)?.focus();
  if (draft && statusLine) {
    const saved = config.entries.find((e) => e.id === draft?.id);
    statusLine.textContent = saved ? describe(saved).text : "Not added yet";
    stage.live = !!saved && statuses[saved.id]?.state === "shown";
  }
}

/** What other people see. The logo is the only thing in color in the whole interface. */
function preview(entry: Entry) {
  const name = entry.name || "Name";
  // As on Discord: a Playing card has the name inside, the other types have it in the title.
  const playing = entry.kind === "playing";
  const text = el("div", {}, el("strong", { textContent: playing ? name : entry.details }));
  if (playing && entry.details) text.append(el("p", { textContent: entry.details }));
  if (entry.state) text.append(el("p", { textContent: entry.state }));
  if (entry.showElapsed) text.append(el("p", { textContent: "12:34" }));
  const logo = el("div", { className: "logo", textContent: "?" });
  if (entry.imageUrl.startsWith("https://")) {
    const img = el("img", { src: entry.imageUrl, alt: "" });
    img.onerror = () => img.remove();
    logo.append(img);
  }
  const card = el(
    "section",
    { className: "preview" },
    el("h3", { textContent: "On your profile" }),
    el("p", { className: "kind", textContent: playing ? KINDS.playing.title : `${KINDS[entry.kind].title} ${name}` }),
    logo,
    text,
  );
  const labels = entry.buttons.filter((b) => b.label);
  if (labels.length) card.append(el("div", { className: "links" }, ...labels.map((b) => el("span", { textContent: b.label }))));
  return card;
}

function edit(entry: Entry) {
  view = "entry";
  draft = structuredClone(entry);
  while (draft.buttons.length < 2) draft.buttons.push({ label: "", url: "" });
  render();
}

function renderEntry(entry: Entry) {
  const saved = config.entries.some((e) => e.id === entry.id);
  const title = el("h2", {});
  let card = preview(entry);
  let drawn = "";

  /** Redraws the stage if the logo or the initial changed. */
  const redraw = async () => {
    const letter = [...entry.name][0] ?? "?";
    const url = entry.imageUrl.startsWith("https://") ? entry.imageUrl : "";
    const key = url || letter;
    if (key === drawn) return;
    drawn = key;
    if (!url) return stage.show(null, letter);
    let picture: ImageBitmap | null = null;
    try {
      picture = await createImageBitmap(new Blob([await invoke<ArrayBuffer>("load_image", { url })]));
    } catch {
      // The initial stands in for a logo that cannot be read.
    }
    if (drawn === key && draft === entry) stage.show(picture, letter);
  };
  const refresh = () => {
    title.textContent = entry.name || "Name";
    title.classList.toggle("long", entry.name.length > 18);
    const next = preview(entry);
    card.replaceWith(next);
    card = next;
    void redraw();
  };

  /** A line of the form: a label on the left, its controls on the right. */
  const row = (label: string, ...controls: (Node | string)[]) =>
    el("div", { className: "row" }, el("span", { className: "label", textContent: label }), el("div", { className: "value" }, ...controls));
  const input = (label: string, value: string, set: (v: string) => void, extra: Partial<HTMLInputElement> = {}) => {
    const field = el("input", { type: "text", value, ...extra });
    field.setAttribute("aria-label", label);
    field.oninput = () => {
      set(field.value);
      // Images load once the link is complete, not at every keystroke.
      if (field.type !== "url") refresh();
    };
    field.onchange = refresh;
    return field;
  };
  const toggle = (label: string, checked: boolean, set: (v: boolean) => void) => {
    const box = el("input", { type: "checkbox", checked });
    box.onchange = () => {
      set(box.checked);
      refresh();
    };
    return el("label", { className: "check" }, box, label);
  };

  const image = input("Logo link", entry.imageUrl, (v) => (entry.imageUrl = v), { type: "url", placeholder: "https:// link to an image" });
  const logos = el("div", { className: "logos" });
  logos.setAttribute("aria-live", "polite");
  const findLogo = el("button", { type: "button", className: "tag", textContent: "Find a logo" });
  const useLogo = (logo: Logo) => {
    entry.imageUrl = logo.url;
    image.value = logo.url;
    refresh();
  };
  /** Suggests logos. With `fill`, also uses the best one if its name matches. */
  const suggest = async (fill: boolean) => {
    if (!entry.name.trim()) return;
    findLogo.disabled = true;
    findLogo.textContent = "Searching";
    try {
      const found = await invoke<Logo[]>("find_logos", { name: entry.name });
      if (fill && !entry.imageUrl && found[0]?.sure) useLogo(found[0]);
      logos.replaceChildren(
        ...found.map((logo) => {
          const label = `${logo.name} (${logo.source})`;
          const img = el("img", { src: logo.url, alt: label });
          const button = el("button", { type: "button", title: label, onclick: () => useLogo(logo) }, img);
          img.onerror = () => button.remove();
          return button;
        }),
      );
      if (!found.length) logos.replaceChildren(el("span", { textContent: "No logo found. Paste a link instead." }));
    } catch (e) {
      logos.replaceChildren(el("span", { textContent: String(e) }));
    }
    findLogo.disabled = false;
    findLogo.textContent = "Find a logo";
  };
  findLogo.onclick = () => void suggest(false);

  const kinds = el("div", { className: "kinds" });
  kinds.setAttribute("role", "radiogroup");
  kinds.setAttribute("aria-label", "Type");
  for (const [value, { label }] of Object.entries(KINDS)) {
    const radio = el("input", { type: "radio", name: "kind", value, checked: entry.kind === value });
    radio.onchange = () => {
      entry.kind = value as Kind;
      refresh();
    };
    kinds.append(el("label", {}, radio, el("span", { textContent: label })));
  }

  const problem = el("p", { className: "problem", hidden: true });
  problem.setAttribute("role", "alert");
  const actions = el("div", { className: "actions" }, el("button", { type: "submit", className: "tag strong", textContent: saved ? "Save" : "Add" }), problem);
  if (saved) {
    const remove = el("button", { type: "button", id: "remove", className: "tag", textContent: "Remove" });
    let armed = false;
    remove.onclick = async () => {
      if (!armed) {
        armed = true;
        remove.textContent = "Click again to remove";
        return;
      }
      if (await change("delete_entry", { id: entry.id })) goHome();
    };
    remove.onblur = () => {
      armed = false;
      remove.textContent = "Remove";
    };
    actions.append(remove);
  } else {
    actions.append(el("button", { type: "button", className: "tag", textContent: "Cancel", onclick: goHome }));
  }

  const form = el(
    "form",
    { noValidate: true },
    row("Name", input("Name", entry.name, (v) => (entry.name = v), { maxLength: 128 })),
    row("Type", kinds, el("small", { textContent: "Extra Playing apps appear as Watching." })),
    row("Line 1", input("Line 1", entry.details, (v) => (entry.details = v), { maxLength: 128, placeholder: "Editing a video" })),
    row("Line 2", input("Line 2", entry.state, (v) => (entry.state = v), { maxLength: 128 })),
    row("Logo", image, findLogo, logos),
    ...entry.buttons.map((b, i) => {
      const pair = row(
        `Button ${i + 1}`,
        input(`Button ${i + 1} text`, b.label, (v) => (b.label = v), { maxLength: 32, placeholder: "Text" }),
        input(`Button ${i + 1} link`, b.url, (v) => (b.url = v), { type: "url", placeholder: "https:// link" }),
      );
      pair.classList.add("pair");
      return pair;
    }),
    row("Options", toggle("Show elapsed time", entry.showElapsed, (v) => (entry.showElapsed = v)), toggle("Show this app on Discord", entry.enabled, (v) => (entry.enabled = v))),
    row("File", el("p", { className: "path", textContent: entry.target })),
    actions,
  );
  form.onsubmit = async (event) => {
    event.preventDefault();
    try {
      config = await invoke<Config>("save_entry", { entry });
      const stored = config.entries.find((e) => e.id === entry.id);
      if (stored && draft === entry) edit(stored);
      else renderSide();
      notify("Saved.");
    } catch (e) {
      problem.textContent = String(e);
      problem.hidden = false;
    }
  };
  statusLine = el("p", {});
  main.replaceChildren(
    el("section", { className: "stage" }, stage.canvas, el("div", {}, title, statusLine)),
    el("div", { className: "sheet" }, form, card),
  );
  main.scrollTop = 0;
  refresh();
  renderSide();
  if (!saved) void suggest(true);
}

async function renderSettings() {
  const [auto, version] = await Promise.all([isEnabled().catch(() => false), getVersion()]);
  if (view !== "settings") return;
  const option = (label: string, hint: string, checked: boolean, apply: (v: boolean) => Promise<boolean>) => {
    const input = el("input", { type: "checkbox", checked });
    input.onchange = async () => {
      if (!(await apply(input.checked))) input.checked = !input.checked;
    };
    return el("label", { className: "check" }, input, el("span", {}, label, el("small", { textContent: hint })));
  };
  const update = el("button", { type: "button", className: "tag strong", textContent: "Check for updates" });
  update.onclick = async () => {
    update.disabled = true;
    await lookForUpdate(true);
    update.disabled = false;
  };
  main.replaceChildren(
    el("div", { className: "temple" },
      createColumn(),
      el("div", { className: "settings" },
        el("h2", { textContent: "Settings" }),
        option("Start with the computer", "AppCord opens in the background when you log in.", auto, async (v) => {
          try {
            await (v ? enable() : disable());
            return true;
          } catch (e) {
            notify(`Could not change this setting: ${e}`);
            return false;
          }
        }),
        option("Show one app at a time", `Otherwise, up to ${slots} appear, the most recently opened first.`, config.single, (single) => change("set_single", { single })),
        el("p", { textContent: `Version ${version}` }),
        update,
      ),
      createColumn(),
    ),
  );
}

function renderHome() {
  const empty = config.entries.length === 0;
  main.replaceChildren(
    el("div", { className: "home" },
      createMonument(["APP", "CORD"]),
      el("p", {
        textContent: empty
          ? "Add an app. When it runs, it appears on your Discord profile."
          : "Pick an app on the left to change how it appears. AppCord keeps running when you close this window.",
      }),
    ),
  );
}

function render() {
  renderSide();
  if (view === "entry" && draft) renderEntry(draft);
  else if (view === "settings") void renderSettings();
  else renderHome();
}

function goHome() {
  view = "home";
  draft = null;
  statusLine = null;
  render();
}

function choose(app: App) {
  picker.close();
  const existing = config.entries.find((e) => e.target === app.target);
  if (existing) {
    edit(existing);
    notify("This app is already in your list.");
    return;
  }
  edit({
    id: crypto.randomUUID(),
    enabled: true,
    target: app.target,
    name: app.name,
    kind: "playing",
    details: "",
    state: "",
    imageUrl: "",
    showElapsed: true,
    buttons: [],
  });
}

function renderRunning() {
  const query = search.value.trim().toLowerCase();
  const found = running.filter((a) => a.name.toLowerCase().includes(query));
  $("running").replaceChildren(
    ...found.map((app) =>
      el("li", {}, el("button", { type: "button", onclick: () => choose(app) }, app.name, el("small", { textContent: app.target, title: app.target }))),
    ),
  );
  if (!found.length) $("running").append(el("li", { textContent: "No running app matches." }));
}

async function openPicker() {
  search.value = "";
  $("running").replaceChildren(el("li", { textContent: "Looking for running apps…" }));
  picker.showModal();
  try {
    running = await invoke<App[]>("running_apps");
    renderRunning();
  } catch (e) {
    $("running").replaceChildren(el("li", { className: "problem", textContent: String(e) }));
  }
}

async function browse() {
  const platform = navigator.userAgent;
  const filters = platform.includes("Mac")
    ? [{ name: "Applications", extensions: ["app"] }]
    : platform.includes("Windows")
      ? [{ name: "Applications", extensions: ["exe"] }]
      : [];
  const path = await open({ multiple: false, directory: false, filters, defaultPath: platform.includes("Mac") ? "/Applications" : undefined });
  if (path) choose(await invoke<App>("describe_file", { path }));
}

async function lookForUpdate(manual: boolean) {
  try {
    const update = await check();
    if (!update) {
      if (manual) notify("AppCord is up to date.");
      return;
    }
    const install = async () => {
      notify("Downloading the update…");
      try {
        await update.downloadAndInstall();
        await relaunch();
      } catch (e) {
        notify(`The update failed: ${e}`);
      }
    };
    notify(`AppCord ${update.version} is available.`, { label: "Install", run: () => void install() });
  } catch (e) {
    // Being offline at startup is normal, so only a manual check reports it.
    if (manual) notify(`Could not check for updates: ${e}`);
  }
}

$("add").onclick = openPicker;
$("theme").onclick = () => setTheme(!document.documentElement.classList.contains("light"));
$("home").onclick = () => goHome();
$("cancel").onclick = () => picker.close();
$("browse").onclick = () => void browse();
$("pause").onclick = () => void change("set_paused", { paused: !config.paused });
$("open-settings").onclick = () => {
  view = "settings";
  draft = null;
  render();
};
search.oninput = renderRunning;

await listen<Statuses>("statuses", ({ payload }) => {
  statuses = payload;
  renderSide();
});
await listen<boolean>("paused", ({ payload }) => {
  config.paused = payload;
  renderSide();
});
// Catches a status that changed before the listeners were ready.
({ config, statuses, slots } = await invoke<Snapshot>("snapshot"));

setTheme(localStorage.getItem("theme") === "light");
if (navigator.userAgent.includes("Mac")) document.documentElement.classList.add("mac");
// The drawings are made from the letters of these fonts.
await Promise.all(['24px "Jacquard 24"', '700 24px "Cousine"'].map((font) => document.fonts.load(font))).catch(() => {});
render();
void lookForUpdate(false);
