<script lang="ts">
  // The description of a car or a track over the scene (REFONTE§7.2): its
  // first lines, and "Read more" when there are others. Unfolded, it lies over
  // the scene in a panel that scrolls on its own, and nothing under it moves;
  // it is also where the description is corrected (§5bis.3).
  import { tick } from "svelte";
  import InlineEdit from "$lib/components/ui/InlineEdit.svelte";
  import Pencil from "$lib/components/ui/Pencil.svelte";
  import { descriptionText, languageName } from "$lib/detail/description";
  import { i18n, localeNames, t } from "$lib/i18n/index.svelte";

  interface Props {
    /** Description shown: the user's own when there is one, else a translation
     * of the mod's or its original, else the mod's (`shownDescription`). */
    text: string | null;
    /** Whether `text` is a translation, or the original of one; `null` when
     * there is no translation. */
    translated: boolean | null;
    /** The translation is Pit Box's own text, in front of the game's line. */
    ours: boolean;
    /** From the translation to the original, and back. */
    onswap: () => void;
    /** Languages it exists in that the interface does not speak, and the one
     * picked for every mod; `null` is the interface's. */
    languages: string[];
    language: string | null;
    onlanguage: (lang: string | null) => void;
    /** The description is the user's, not the mod's. */
    overridden: boolean;
    /** In a column at the left, rather than centred under the picture. */
    beside: boolean;
    /** Lines there is room for; past `whole`, only `lines` of them, with "Read
     * more". */
    whole: number;
    lines: number;
    onsave: (value: string | null) => void;
  }
  let { text, translated, ours, onswap, languages, language, onlanguage, overridden, beside, whole, lines, onsave }: Props = $props();

  const plain = $derived(text ? descriptionText(text) : "");
  let open = $state(false);
  let cut = $state(false);
  let teaser = $state<HTMLElement | null>(null);
  let closer = $state<HTMLElement | null>(null);
  let edit = $state<InlineEdit | null>(null);
  /** What opened the panel, given the focus back when it closes. */
  let opener: Element | null = null;

  $effect(() => {
    void plain;
    const most = whole;
    const el = teaser;
    if (!el) return;
    const measure = () => (cut = el.scrollHeight > most * parseFloat(getComputedStyle(el).lineHeight) + 1);
    measure();
    const watch = new ResizeObserver(measure);
    watch.observe(el);
    return () => watch.disconnect();
  });

  async function show() {
    opener = document.activeElement;
    open = true;
    await tick();
    closer?.focus({ preventScroll: true });
  }
  export async function write() {
    await show();
    edit?.open();
  }
  function close() {
    open = false;
    if (opener instanceof HTMLElement) opener.focus({ preventScroll: true });
  }
</script>

<!-- On the document: that is where the gamepad's Cancel sends its Escape. -->
<svelte:document onkeydown={(e) => open && e.key === "Escape" && close()} />

{#snippet origin()}
  {#if translated !== null}
    <span class="origin">
      {#if translated}{t(ours ? "detail.pitboxText" : "detail.translated")} ·{/if}
      <button type="button" onclick={onswap}>
        {t(translated ? "detail.showOriginal" : ours ? "detail.showPitboxText" : "detail.showTranslation")}
      </button>
    </span>
  {/if}
  {#if languages.length}
    <select
      class="input lang"
      aria-label={t("detail.descriptionLanguage")}
      value={language && languages.includes(language) ? language : ""}
      onchange={(e) => onlanguage(e.currentTarget.value || null)}
    >
      <option value="">{localeNames[i18n.locale]}</option>
      {#each languages as lang (lang)}<option value={lang}>{languageName(lang)}</option>{/each}
    </select>
  {/if}
{/snippet}

{#if plain}
  <div class="teaser" class:beside>
    <p bind:this={teaser} style:--lines={cut ? lines : whole}>{plain}</p>
    <div class="acts">
      {#if cut}<button class="read" type="button" onclick={show}>{t("detail.readMore")}</button>{/if}
      {@render origin()}
      <span class="pen"><Pencil label={t("detail.editDescriptionLabel")} onclick={write} /></span>
    </div>
  </div>
{/if}

{#if open}
  <div class="panel" class:beside role="dialog" aria-label={t("common.description")} data-gp-overlay>
    <header>
      <span class="blk-t">{t("common.description")}</span>
      <div class="edit">
        <InlineEdit
          bind:this={edit}
          value={text}
          original={null}
          {overridden}
          multiline
          label={t("detail.editDescriptionLabel")}
          placeholder={t("detail.editDescriptionPlaceholder")}
          {onsave}
        />
      </div>
      <button
        class="close"
        type="button"
        bind:this={closer}
        onclick={close}
        title={t("common.close")}
        aria-label={t("common.close")}>×</button
      >
    </header>
    {#if plain}<p>{plain}</p>{/if}
    {@render origin()}
  </div>
{/if}

<style>
  .teaser {
    padding-top: 14px;
    text-align: center;
    text-shadow: 0 1px 3px rgb(0 0 0 / 70%);
  }
  p {
    font-size: 13px;
    line-height: 1.55;
    /* A URL of a hundred characters has no break of its own. */
    overflow-wrap: anywhere;
  }
  .teaser p {
    display: -webkit-box;
    line-clamp: var(--lines);
    -webkit-line-clamp: var(--lines);
    -webkit-box-orient: vertical;
    overflow: hidden;
    max-width: 80ch;
  }
  .teaser.beside {
    padding: 0 24px 0 0;
    text-align: left;
  }
  .teaser.beside p {
    white-space: pre-line;
  }
  .teaser.beside .acts {
    justify-content: flex-start;
    margin-top: 2px;
  }
  .acts {
    display: flex;
    justify-content: center;
    align-items: center;
    gap: 8px;
    min-height: 22px;
  }
  .read {
    padding: 0;
    background: none;
    color: var(--txt);
    font-size: 13px;
    text-decoration: underline;
  }
  .origin {
    white-space: nowrap;
    font-size: 11.5px;
    color: var(--muted);
  }
  .origin button {
    padding: 0;
    background: none;
    font: inherit;
    color: var(--txt2);
    text-decoration: underline;
  }
  .origin button:hover {
    color: var(--txt);
  }
  .lang {
    width: auto;
    padding-top: 2px;
    padding-bottom: 2px;
    font-size: 11.5px;
  }
  .pen {
    opacity: 0;
  }
  .teaser:hover .pen,
  .teaser:focus-within .pen {
    opacity: 1;
  }
  /* Unfolded from where the first lines are, over the picture or the car:
     upwards from under it, downwards from the column. */
  .panel {
    position: absolute;
    z-index: 6;
    bottom: 0;
    left: 50%;
    width: min(680px, 100%);
    max-height: var(--above);
    transform: translateX(-50%);
    overflow-y: auto;
    padding: 0 16px 16px;
    background: var(--panel);
    border: 1px solid var(--line);
  }
  .panel.beside {
    inset: 0 auto auto 0;
    width: 560px;
    max-height: var(--below);
    transform: none;
  }
  header {
    position: sticky;
    top: 0;
    display: flex;
    align-items: flex-start;
    gap: 10px;
    padding: 12px 0 8px;
    background: var(--panel);
  }
  header .blk-t {
    line-height: 22px;
  }
  .edit {
    flex: 1;
    min-width: 0;
  }
  .close {
    padding: 0 6px;
    background: none;
    color: var(--muted);
    font-size: 18px;
    line-height: 22px;
  }
  .close:hover {
    color: var(--txt);
  }
  .panel p {
    max-width: 70ch;
    color: var(--txt2);
    white-space: pre-line;
  }
</style>
