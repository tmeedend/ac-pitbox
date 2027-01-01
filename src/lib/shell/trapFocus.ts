// The focus of a window over the screen, for the keyboard: it goes in when the
// window opens (on `[data-autofocus]`, or the first control), Tab turns inside, and it comes back to what opened it. Without
// this the cursor stays on the page behind the scrim.
const FOCUSABLE = "a[href], button, input, select, textarea, [tabindex]";

const inside = (root: HTMLElement) =>
  [...root.querySelectorAll<HTMLElement>(FOCUSABLE)].filter(
    (el) => el.tabIndex >= 0 && !el.matches(":disabled") && el.getClientRects().length > 0,
  );

/** To attach to the window's element; what it returns runs when it closes. */
export function trapFocus(root: HTMLElement): () => void {
  const opener = document.activeElement as HTMLElement | null;
  if (!root.contains(opener)) (root.querySelector<HTMLElement>("[data-autofocus]") ?? inside(root)[0])?.focus({ preventScroll: true });

  function onkeydown(e: KeyboardEvent) {
    if (e.key !== "Tab") return;
    const all = inside(root);
    const [from, to] = e.shiftKey ? [all[0], all.at(-1)] : [all.at(-1), all[0]];
    if (document.activeElement === from) {
      e.preventDefault();
      to?.focus();
    }
  }
  root.addEventListener("keydown", onkeydown);
  return () => {
    root.removeEventListener("keydown", onkeydown);
    if (opener?.isConnected) opener.focus({ preventScroll: true });
  };
}
