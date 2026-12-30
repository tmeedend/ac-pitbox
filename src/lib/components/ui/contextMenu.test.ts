import { describe, expect, it } from "vitest";

// `ContextMenu` closes before it runs the item picked: the caller's own
// `menu` is null by then. A `{@const}` of it is read again at that moment, so
// an item that uses one throws, and the click does nothing.
const sources = import.meta.glob("../**/*.svelte", { query: "?raw", import: "default", eager: true }) as Record<string, string>;

describe("a context menu's items", () => {
  it("never read the menu they are in, closed when they act", () => {
    const menus = Object.entries(sources).filter(([, s]) => s.includes("<ContextMenu"));
    expect(menus.length, "the menus are read").toBeGreaterThan(5);
    const late = menus.filter(([, s]) =>
      [...s.matchAll(/\{#if (\w+)[^}]*\}((?:(?!\{\/if\})[\s\S])*?)<ContextMenu([\s\S]*?)\/>/g)].some(([, state, before, tag]) => {
        const actions = [...tag.matchAll(/onclick: \(\) =>[^}]*/g)].map((m) => m[0]).join("\n");
        const consts = [...before.matchAll(new RegExp(`\\{@const (\\w+) = ${state}\\b`, "g"))].map((m) => m[1]);
        return [state, ...consts].some((name) => new RegExp(`\\b${name}\\b`).test(actions));
      }),
    );
    expect(late.map(([file]) => file)).toEqual([]);
  });
});
