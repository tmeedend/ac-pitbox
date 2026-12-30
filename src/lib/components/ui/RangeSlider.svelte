<script lang="ts">
  // A slider with two handles: a lowest and a highest value on one track.
  // Same look as `Slider`, made of two native ranges so that the keyboard and
  // the gamepad (`needsEntry` in `gamepadNav.ts`) work as on any other.
  //
  // **The two ranges are one thumb apart**, not stacked: at the same value the
  // handles stand side by side, both within reach, and the gamepad, which goes
  // from centre to centre, finds the second one.
  //
  // **A handle pushes the other** instead of stopping against it: a value
  // refused would leave the native thumb where the hand dragged it, away from
  // the value shown.
  interface Props {
    label: string;
    /** What each handle sets, for a screen reader. */
    lowLabel: string;
    highLabel: string;
    low: number;
    high: number;
    min: number;
    max: number;
    onchange: (low: number, high: number) => void;
  }
  const { label, lowLabel, highLabel, low, high, min, max, onchange }: Props = $props();

  const pct = (v: number) => (max > min ? (v - min) / (max - min) : 0);
</script>

<div class="range" role="group" aria-label={label}>
  <span class="head">
    <span class="name lbl-key">{label}</span>
    <span class="value mono">{low === high ? low : `${low}–${high}`}</span>
  </span>
  <div class="track" style:--lo={pct(low)} style:--hi={pct(high)}>
    <input
      type="range"
      {min}
      {max}
      value={low}
      aria-label={lowLabel}
      oninput={(e) => {
        const v = Number(e.currentTarget.value);
        onchange(v, Math.max(v, high));
      }}
    />
    <input
      class="high"
      type="range"
      {min}
      {max}
      value={high}
      aria-label={highLabel}
      oninput={(e) => {
        const v = Number(e.currentTarget.value);
        onchange(Math.min(low, v), v);
      }}
    />
  </div>
</div>

<style>
  .range {
    min-width: 0;
  }
  .head {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-bottom: 4px;
  }
  .name {
    text-transform: uppercase;
  }
  .value {
    margin-left: auto;
    font-size: 11px;
    color: var(--txt);
  }
  .track {
    --thumb: 10px;
    /* What a thumb's centre travels: the browser keeps it inside its input. */
    --run: calc(100% - 2 * var(--thumb));
    --lo-x: calc(var(--thumb) / 2 + var(--lo) * var(--run));
    --hi-x: calc(var(--thumb) * 1.5 + var(--hi) * var(--run));
    position: relative;
    height: 20px;
    background: linear-gradient(
        to right,
        var(--line) var(--lo-x),
        var(--rosso) var(--lo-x),
        var(--rosso) var(--hi-x),
        var(--line) var(--hi-x)
      )
      center / 100% 3px no-repeat;
  }
  .track input {
    position: absolute;
    top: 0;
    left: 0;
    width: calc(100% - var(--thumb));
    height: 100%;
    margin: 0;
    appearance: none;
    background: transparent;
    /* Each input covers the other one's handle: only the handles take the
       pointer. */
    pointer-events: none;
  }
  .track input.high {
    left: var(--thumb);
  }
  .track input::-webkit-slider-runnable-track {
    height: 100%;
    background: transparent;
  }
  .track input::-webkit-slider-thumb {
    appearance: none;
    width: var(--thumb);
    height: 20px;
    border-radius: 2px;
    background: var(--rosso);
    border: 2px solid var(--panel);
    cursor: pointer;
    pointer-events: auto;
  }
</style>
