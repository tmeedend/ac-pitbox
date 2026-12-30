<script lang="ts">
  // Who made this and where it lives (PITBOX§2.2), on every sheet that can be
  // exported. Nothing is drawn while nothing is known.
  import { openUrl } from "@tauri-apps/plugin-opener";
  import { t } from "$lib/i18n/index.svelte";
  import { ABOUT_FIELDS, contentAbout, type ContentAbout, type EntityKind } from "$lib/share/share";
  import { pendingExport } from "$lib/share/pending.svelte";

  interface Props {
    entity: EntityKind;
    id: string;
  }
  let { entity, id }: Props = $props();

  let known = $state<ContentAbout | null>(null);

  $effect(() => {
    // An export keeps what was typed in its dialog: read again after one.
    void pendingExport.exports;
    const [e, i] = [entity, id];
    contentAbout(e, i)
      .then((a) => {
        if (e === entity && i === id) known = a;
      })
      .catch((err) => console.error("content_about", err));
  });

  // The sheet of a mod already has its author and its versions.
  const rows = $derived(
    ABOUT_FIELDS.filter((f) => known?.about[f.key] && (f.url || entity !== "MOD")).map((f) => ({
      ...f,
      value: known!.about[f.key]!,
    })),
  );
  const original = $derived(known?.original ?? null);

  function browse(url: string) {
    openUrl(url).catch((e) => console.error("openUrl", e));
  }
</script>

{#if rows.length || original}
  <section class="blk">
    <header class="blk-h"><span class="blk-t">{t("share.aboutTitle")}</span></header>
    <dl class="blk-b">
      {#each rows as r (r.key)}
        <div>
          <dt class="lbl-key">{t(r.label)}</dt>
          <dd>
            {#if r.url}<button class="link" type="button" onclick={() => browse(r.value)}>{r.value} ↗</button>{:else}{r.value}{/if}
          </dd>
        </div>
      {/each}
      {#if original}
        <div>
          <dt class="lbl-key">{t("share.madeFor")}</dt>
          <dd>
            {[original.name, original.author, original.version].filter(Boolean).join(" · ")}
            {#if original.url}
              {@const url = original.url}
              <button class="link" type="button" onclick={() => browse(url)}>{url} ↗</button>
            {/if}
          </dd>
        </div>
      {/if}
    </dl>
  </section>
{/if}

<style>
  dl {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  dd {
    margin-top: 2px;
    color: var(--txt2);
    font-size: 12px;
    overflow-wrap: anywhere;
  }
  .link {
    padding: 0;
    background: transparent;
    color: var(--txt2);
    text-align: left;
    text-decoration: underline;
    overflow-wrap: anywhere;
  }
  .link:hover {
    color: var(--rosso-bright);
  }
</style>
