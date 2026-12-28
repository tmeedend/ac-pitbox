// Keyboard and gamepad inside a library's full-page sheet (§7.4bis): the
// previous/next mod in the order shown, and the arrows moving the cursor.
// Called once from the library screen's setup: its effects live and die with
// that screen.
import { nav } from "$lib/shell/nav.svelte";
import { moveFocus } from "$lib/shell/gamepadNav";
import { registerModNav } from "$lib/shell/screenActions";

/** A text field keeps its arrows (the caret moves) - and so does a `range`
 * slider, an `<input>` too: the 3D preview's settings, laid over the sheet,
 * stay adjustable from the keyboard. */
export function isTypingTarget(e: KeyboardEvent): boolean {
  const t = e.target as HTMLElement | null;
  return !!t && (t.tagName === "INPUT" || t.tagName === "TEXTAREA" || t.tagName === "SELECT" || t.isContentEditable);
}

const ARROW_DIRS: Record<string, "up" | "down" | "left" | "right"> = {
  ArrowUp: "up",
  ArrowDown: "down",
  ArrowLeft: "left",
  ArrowRight: "right",
};

/**
 * `order`: the ids as the screen shows them (current sort and filters). Going
 * to the previous/next mod does not touch the session's selection (as the
 * double-click that opens the sheet does not) - it only moves in the view.
 */
export function useSheetNavigation(order: () => string[]): void {
  function navigateFull(delta: 1 | -1) {
    // A full-screen viewer opened over the sheet (§6.1), or the device panel
    // (§7.4), takes the inputs for itself - otherwise one press would scroll
    // the images AND change the mod.
    if (!nav.openFull || nav.openPack || nav.inputCapture) return;
    // Nor under an open window: a form half filled would be lost with its mod.
    if (document.querySelector('[aria-modal="true"]')) return;
    const ids = order();
    const idx = ids.indexOf(nav.openFull);
    if (idx === -1 || ids.length < 2) return;
    nav.openFull = ids[(idx + delta + ids.length) % ids.length];
  }

  // Reached from the gamepad's "previous/next mod" buttons (§7.4bis) without
  // the gamepad having to know the current sort: only the library does.
  // Registered only while a sheet is open - elsewhere those buttons have
  // nothing to do.
  $effect(() => {
    if (!nav.openFull) return;
    return registerModNav(navigateFull);
  });

  // - Page Up/Down = previous/next mod. The arrows held that role once, and it
  //   was the wrong choice: they are the keyboard's d-pad, so the cursor's
  //   movement INSIDE the sheet. While they changed the mod, nothing of the
  //   sheet (skins, tabs, buttons) could be reached but with the mouse.
  // - Arrows = the cursor's movement, exactly like the d-pad (`moveFocus`,
  //   shared with the gamepad: one behaviour, not two that drift apart).
  $effect(() => {
    function onKeydown(e: KeyboardEvent) {
      if (!nav.openFull || nav.openPack || isTypingTarget(e) || e.ctrlKey || e.altKey || e.metaKey) return;
      if (e.key === "PageUp") {
        e.preventDefault();
        navigateFull(-1);
      } else if (e.key === "PageDown") {
        e.preventDefault();
        navigateFull(1);
      } else if (ARROW_DIRS[e.key]) {
        e.preventDefault();
        moveFocus(ARROW_DIRS[e.key]);
      }
    }
    window.addEventListener("keydown", onKeydown);
    return () => window.removeEventListener("keydown", onKeydown);
  });
}
