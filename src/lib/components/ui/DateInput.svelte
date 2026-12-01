<script lang="ts">
  // A date field: the browser's own calendar, made dark. Three copies before
  // this component (the session's date, a round's, a story's start), and only
  // the session's had the dark rendering: on the other two, the calendar icon
  // was black on the dark field and could hardly be seen.
  //
  // `color-scheme: dark` is the only hold there is on the native picker — its
  // icon and its popup have no pseudo-element to style otherwise.
  //
  // `size` is named by role: `field` takes the height of the app's other
  // fields (`.input`), `compact` fits a line of the session column.
  let {
    value,
    min,
    max,
    disabled = false,
    size = "field",
    onchange,
  }: {
    /** `YYYY-MM-DD`, or `null` when empty. */
    value: string | null;
    min?: string;
    max?: string;
    disabled?: boolean;
    size?: "field" | "compact";
    /** The new date, `null` when the field was emptied. */
    onchange: (date: string | null) => void;
  } = $props();
</script>

<input
  type="date"
  class="input mono date"
  class:compact={size === "compact"}
  value={value ?? ""}
  {min}
  {max}
  {disabled}
  onchange={(e) => onchange(e.currentTarget.value || null)}
/>

<style>
  .date {
    color-scheme: dark;
  }
  .date.compact {
    width: 132px;
    padding: 4px 3px;
    background: var(--bg);
    color: var(--txt2);
    font-size: 9px;
  }
</style>
