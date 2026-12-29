type Tags = HTMLElementTagNameMap;

export type Child = Node | string;

export function getById<T extends HTMLElement>(id: string): T
{
    return document.getElementById(id) as T;
}

/** Text goes through `textContent`, never through HTML. */
export function createNode<K extends keyof Tags>(
    tag: K,
    props: Partial<Tags[K]> = {},
    ...children: Child[]
): Tags[K]
{
    const node = document.createElement(tag);

    Object.assign(node, props);
    node.append(...children);
    return node;
}

export function createText<K extends keyof Tags>(
    tag: K,
    text: string,
    className = "",
): Tags[K]
{
    const node = createNode(tag, {}, text);

    node.className = className;
    return node;
}

export function createButton(
    textContent: string,
    onclick: () => void,
    className = "tag",
): HTMLButtonElement
{
    const type = "button";

    return createNode("button", { type, className, textContent, onclick });
}
