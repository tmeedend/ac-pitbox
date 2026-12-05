<script lang="ts" module>
  // The toasts "Clear all" may close (`ToastStack`): those that only inform.
  // Left out: no ✕ (running work); a ✕ that means something else ("Later" on
  // a decision still to make, "Stop" on the YouTube player); a button that
  // still waits for the user (join a server that just freed a slot, open a
  // draft); and a warning, such as settings that could not be saved.
  let closers = $state.raw<(() => void)[]>([]);

  export function clearableCount(): number {
    return closers.length;
  }

  export function clearAll(): void {
    // `closers` is replaced, never mutated: closing one while looping is safe.
    for (const close of closers) close();
  }
</script>

<script lang="ts">
  // One notification of the bottom-right stack (`ToastStack`), shared by
  // everything that lands there: import progress, import reports, new
  // controller detected.
  //
  // Before this component the import overlay carried its own `position: fixed`
  // card and the controller notice was a full-width banner at the top of the
  // screen — two shapes for the same thing, and two cards fixed at the very
  // same corner silently covering each other (a second import hid the first
  // one's report behind it). Positioning belongs to the stack, the frame
  // belongs here; nothing lays itself out on its own any more.
  import { untrack, type Snippet } from "svelte";
  import type { HTMLAttributes } from "svelte/elements";
  import { t } from "$lib/i18n/index.svelte";

  interface Props {
    title: string;
    /** Blue = information, yellow = warning (red is taken by
     * category/session/destructive — couleurs sémantiques, §chantier
     * libellés). */
    tone?: "default" | "info" | "warn";
    /** Small emoji ahead of the title. */
    icon?: string;
    /** Single-line title, ellipsised. For a title that is a moving value (an
     * archive name) rather than a sentence — a sentence must stay readable. */
    truncate?: boolean;
    /** Collapsed = header only. `undefined` means the toast has no body to
     * fold, so no toggle is offered. */
    collapsed?: boolean;
    ontoggle?: () => void;
    /** Renders the ✕. Absent = the toast cannot be dismissed by hand. */
    onclose?: () => void;
    /** Wording of the ✕ when "close" is not what it means ("Later"). */
    closeLabel?: string;
    /** Buttons of the header, left of the ✕. */
    actions?: Snippet;
    /** Attributes and handlers of the header, for a card that is moved by it
     * (the YouTube mini-player, §16.11). */
    head?: HTMLAttributes<HTMLDivElement>;
    children?: Snippet;
  }
  const {
    title,
    tone = "default",
    icon,
    truncate = false,
    collapsed,
    ontoggle,
    onclose,
    closeLabel,
    actions,
    head,
    children,
  }: Props = $props();

  /** Whether the body shows anything. A `children` snippet is no proof of it:
   * a report made of `{#if}` blocks that are all false (a lot of deletions
   * with no failure to list) still hands over a snippet, and the frame then
   * drew an empty bordered rectangle under the title. Svelte cannot tell us
   * what a snippet rendered, so the body is looked at once it is in the DOM. */
  let hasBody = $state(true);

  function watchBody(el: HTMLElement) {
    const update = () => {
      hasBody = el.children.length > 0 || (el.textContent ?? "").trim() !== "";
    };
    update();
    const observer = new MutationObserver(update);
    observer.observe(el, { childList: true, subtree: true, characterData: true });
    return { destroy: () => observer.disconnect() };
  }

  $effect(() => {
    // All read before any exit, so the effect follows all of them.
    const close = onclose;
    const keep = closeLabel != null || actions != null || tone === "warn";
    if (!close || keep) return;
    // Untracked: reading the list it writes would re-run the effect forever.
    untrack(() => (closers = [...closers, close]));
    return () => {
      closers = closers.filter((c) => c !== close);
    };
  });

  // An empty body has nothing to fold either: no chevron on a bare title.
  const foldable = $derived(ontoggle != null && children != null && hasBody);
</script>

<div class="toast" class:info={tone === "info"} class:warn={tone === "warn"}>
  <!-- The class last: a `class` in `head` adds to the header's, never replaces it. -->
  <div {...head} class="t-head {head?.class ?? ''}">
    {#if icon}<span class="t-ic">{icon}</span>{/if}
    <!-- The whole title is the toggle, not just a chevron: a collapsed toast is
         a one-line bar, and aiming at a 12px arrow to get the report back is a
         needless miss. -->
    {#if foldable}
      <button
        class="t-title t-toggle"
        class:trunc={truncate}
        type="button"
        onclick={ontoggle}
        aria-expanded={!collapsed}
        title={collapsed ? t("toast.expand") : t("toast.collapse")}
      >
        <span class="t-chev" class:folded={collapsed} aria-hidden="true">▾</span>
        {title}
      </button>
    {:else}
      <span class="t-title" class:trunc={truncate}>{title}</span>
    {/if}
    {#if actions}<span class="t-actions">{@render actions()}</span>{/if}
    {#if onclose}
      <button
        class="t-close"
        type="button"
        onclick={onclose}
        title={closeLabel ?? t("common.close")}
        aria-label={closeLabel ?? t("common.close")}
      >✕</button>
    {/if}
  </div>
  {#if children && !collapsed}
    <div class="t-body" class:empty={!hasBody} use:watchBody>{@render children()}</div>
  {/if}
</div>

<style>
  .toast {
    width: 380px;
    max-width: calc(100 * var(--vw) - 44px);
    background: var(--panel);
    border: 1px solid var(--line);
    box-shadow: 0 10px 28px rgba(0, 0, 0, 0.45);
    font-size: 12px;
    display: flex;
    flex-direction: column;
    /* The body scrolls, the header must not be pushed out of the card. */
    min-height: 0;
  }
  .toast.info {
    border-color: var(--blue-border);
  }
  /* Mêmes teintes que `.warnbox` de `global.css` — le jaune d'alerte n'a pas
     de jeton dédié, et en inventer un ici en ferait un deuxième. */
  .toast.warn {
    border-color: #4a4426;
  }
  .t-head {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 9px 10px 9px 12px;
    background: var(--panel2);
    flex: none;
  }
  /* Header and body share one background when there is nothing to separate. */
  .toast.info .t-head {
    background: var(--blue-dim);
  }
  .toast.warn .t-head {
    background: #1a1708;
    color: var(--yellow);
  }
  .t-ic {
    flex: none;
    font-size: 14px;
  }
  .t-title {
    flex: 1;
    min-width: 0;
    font-weight: 600;
    color: var(--txt);
    text-align: left;
  }
  .t-title.trunc {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .t-toggle {
    background: none;
    border: none;
    padding: 0;
    font: inherit;
    font-weight: 600;
    cursor: pointer;
  }
  .t-toggle:hover,
  .t-toggle:focus-visible {
    color: var(--rosso-bright);
  }
  .t-chev {
    display: inline-block;
    margin-right: 4px;
    color: var(--muted);
    transition: transform 0.15s;
  }
  .t-chev.folded {
    transform: rotate(-90deg);
  }
  .t-actions {
    flex: none;
    display: flex;
    gap: 6px;
  }
  .t-close {
    flex: none;
    background: transparent;
    border: none;
    color: var(--muted);
    font-size: 11px;
    padding: 4px 6px;
    cursor: pointer;
  }
  .t-close:hover,
  .t-close:focus-visible {
    color: var(--txt);
  }
  .t-body {
    padding: 8px 12px 10px;
    /* Capped here rather than on the card: a forty-mod report scrolls inside
       its own body while the header stays put. */
    max-height: calc(50 * var(--vh));
    overflow-y: auto;
    border-top: 1px solid var(--line);
  }
  /* Kept in the DOM (it is what `watchBody` observes), just not drawn. */
  .t-body.empty {
    display: none;
  }
</style>
