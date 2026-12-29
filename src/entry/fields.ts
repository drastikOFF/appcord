import { type Child, createNode, createText } from "../dom";
import type { Entry, Kind } from "../types";
import { KINDS } from "./kinds";

type Fields<K extends string, V> = Record<NoInfer<K>, V>;

export function createRow(label: string, ...controls: Child[]): HTMLElement
{
    return createNode(
        "div",
        { className: "row" },
        createText("span", label, "label"),
        createNode("div", { className: "value" }, ...controls),
    );
}

export function createInput<K extends string>(
    target: Fields<K, string>,
    key: K,
    ariaLabel: string,
    extra: Partial<HTMLInputElement> = {},
): HTMLInputElement
{
    const props = { type: "text", value: target[key], ariaLabel, ...extra };
    const input = createNode("input", props);

    input.oninput = () => {
        target[key] = input.value;
    };
    return input;
}

export function createToggle<K extends string>(
    target: Fields<K, boolean>,
    key: K,
    label: string,
): HTMLElement
{
    const checked = target[key];
    const box = createNode("input", { type: "checkbox", checked });

    box.onchange = () => {
        target[key] = box.checked;
    };
    return createNode("label", { className: "check" }, box, label);
}

function createKind(entry: Entry, kind: Kind): HTMLElement
{
    const checked = entry.kind === kind;
    const props = { type: "radio", name: "kind", value: kind, checked };
    const radio = createNode("input", props);
    const label = createText("span", KINDS[kind].label);

    radio.onchange = () => {
        entry.kind = kind;
    };
    return createNode("label", {}, radio, label);
}

export function createKinds(entry: Entry): HTMLElement
{
    const kinds = Object.keys(KINDS) as Kind[];
    const props = { className: "kinds", role: "radiogroup" };
    const radios = kinds.map((kind) => createKind(entry, kind));

    return createNode("div", { ...props, ariaLabel: "Type" }, ...radios);
}
