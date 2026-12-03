<script lang="ts">
  import { t } from "$lib/i18n/index.svelte";
  // The one slider of the app. Label, current value, track — same shape
  // everywhere, from session settings to the 3D preview panel.
  //
  // There were four of them, all hand-rolled: the session ones (damage, fuel,
  // tyre wear, time of day) drew a square red thumb on a 3px track, while
  // Settings > Music and Settings > 3D preview left the browser's default
  // round thumb with `accent-color`. Same control, two looks — the exact
  // mechanism the "shared components" chantier is about: scoped CSS lets every
  // copy drift on its own and nothing flags it.
  //
  // Gamepad-wise there is nothing to declare: `needsEntry` in `gamepadNav.ts`
  // keys on the input type, so every range in the app — this one included —
  // is a field the cursor enters before left/right changes anything.

  interface Props {
    label: string;
    value: number;
    min: number;
    max: number;
    step?: number;
    /** Value as shown, already formatted with its unit ("100 %", "3,5 s").
     * Defaults to the raw number — a slider without a readable value is a
     * guess, not a setting. */
    display?: string;
    oninput: (value: number) => void;
    /** The value once the hand lets go (or a key or a double-click set it):
     * for a setting whose every write is a save, which a drag would otherwise
     * fire once per step. */
    oncommit?: (value: number) => void;
    /** Explanation under the track (Settings). Absent in a panel where the
     * result is right there under the eye. */
    hint?: string;
    /** Tighter spacing, for a panel laid over the thing being adjusted. */
    compact?: boolean;
    /** Shown but not movable — a value one is meant to read, not set. Used by
     * the read-only presets of the thumbnail screen, where the point is that
     * the built-in one stays exactly what it was. The whole row dims, not just
     * the track: a lively label over a dead slider reads as a bug. */
    disabled?: boolean;
    /** The pointer took hold of the thumb, and let go of it. Optional, and only
     * the engine sound uses them so far: holding the button down there IS the
     * throttle pedal, something no value change can report - a slider held
     * still still has a hand on it. Keyboard and gamepad never fire these,
     * which is deliberate: they have no button to hold. */
    onpress?: () => void;
    onrelease?: () => void;
    /** The value a double-click puts back. A drag lands to the nearest
     * percent at best, and the value one wants back is usually the exact one
     * the game calls normal (100 % of fuel or wear) - which a hand on a
     * 200-wide track only reaches by luck. */
    resetTo?: number;
    /** How `resetTo` reads in the tooltip, formatted like `display`. */
    resetLabel?: string;
  }
  const {
    label,
    value,
    min,
    max,
    step = 1,
    display,
    oninput,
    oncommit,
    hint,
    compact = false,
    disabled = false,
    onpress,
    onrelease,
    resetTo,
    resetLabel,
  }: Props = $props();

  // The release is listened for on the WINDOW, not on the input: a drag
  // routinely ends with the pointer well outside the track, and a `pointerup`
  // that never comes would leave the pedal stuck down.
  function press() {
    onpress?.();
    if (!onrelease) return;
    const release = () => {
      window.removeEventListener("pointerup", release);
      window.removeEventListener("pointercancel", release);
      onrelease();
    };
    window.addEventListener("pointerup", release);
    window.addEventListener("pointercancel", release);
  }

  // Filled part of the track, as a percentage of the range — computed here
  // rather than passed in. Every call site used to work it out by hand
  // (`fuel_rate / 2` for a 0-200 range), which is one open-coded division per
  // slider and a wrong fill the day a bound moves.
  const fill = $derived(max > min ? ((value - min) / (max - min)) * 100 : 0);
</script>

<div class="slider" class:compact class:off={disabled}>
  <label
    title={resetTo !== undefined && !disabled
      ? t("common.sliderReset", { value: resetLabel ?? String(resetTo) })
      : undefined}
  >
    <span class="head">
      <span class="name lbl-key">{label}</span>
      <span class="value mono">{display ?? value}</span>
    </span>
    <input
      type="range"
      {min}
      {max}
      {step}
      {value}
      {disabled}
      style:--f="{fill}%"
      oninput={(e) => oninput(Number(e.currentTarget.value))}
      onchange={(e) => oncommit?.(Number(e.currentTarget.value))}
      onpointerdown={press}
      ondblclick={() => {
        if (resetTo === undefined || disabled) return;
        oninput(resetTo);
        oncommit?.(resetTo);
      }}
    />
  </label>
  {#if hint && !compact}<p class="hint">{hint}</p>{/if}
</div>

<style>
  .slider.off {
    opacity: 0.5;
  }
  .slider.off input {
    cursor: default;
  }

  .slider {
    min-width: 0;
  }
  label {
    display: block;
  }
  .head {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-bottom: 4px;
  }
  /* Colour/size/tracking come from `.lbl-key` (global): only what it does not
     cover stays here. */
  .name {
    text-transform: uppercase;
  }
  .value {
    margin-left: auto;
    font-size: 11px;
    color: var(--txt);
  }
  /* The browser's native thumb is round, at odds with the app's rectangular
     theme — redrawn as a square, which is what the session sliders already
     did and what everything else now inherits. */
  input[type="range"] {
    width: 100%;
    height: 20px;
    margin: 0;
    appearance: none;
    background: transparent;
  }
  .compact input[type="range"] {
    height: 16px;
  }
  input[type="range"]::-webkit-slider-runnable-track {
    height: 3px;
    background: linear-gradient(
      to right,
      var(--rosso) 0%,
      var(--rosso) var(--f, 0%),
      var(--line) var(--f, 0%),
      var(--line) 100%
    );
  }
  input[type="range"]::-webkit-slider-thumb {
    appearance: none;
    width: 10px;
    height: 20px;
    border-radius: 2px;
    background: var(--rosso);
    border: 2px solid var(--panel);
    cursor: pointer;
    margin-top: -8.5px;
  }
  .compact input[type="range"]::-webkit-slider-thumb {
    height: 16px;
    margin-top: -6.5px;
  }
  .hint {
    margin-top: 6px;
    font-size: 11px;
    color: var(--faint);
  }
</style>
