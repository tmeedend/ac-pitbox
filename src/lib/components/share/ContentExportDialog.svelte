<script lang="ts">
  // Exporting a car, a track or what attaches to one as a plain `.zip`
  // (PITBOX§7.1): what goes in, and for each who made it and where it lives.
  // One dialog in the shell, opened by `openContentExport` from every sheet.
  import { save } from "@tauri-apps/plugin-dialog";
  import { t } from "$lib/i18n/index.svelte";
  import { errorText } from "$lib/errors";
  import { fmtSize } from "$lib/format";
  import { pendingExport } from "$lib/share/pending.svelte";
  import {
    ABOUT_FIELDS,
    CARRY_KEYS,
    KIND_KEYS,
    contentExport,
    contentParts,
    exportFileName,
    isWebAddress,
    type About,
    type ContentReport,
    type PartView,
  } from "$lib/share/share";
  import Modal from "$lib/components/ui/Modal.svelte";
  import LoadingState from "$lib/components/ui/LoadingState.svelte";

  type Line = { part: PartView; included: boolean; optional: boolean; about: Record<keyof About, string> };

  let lines = $state<Line[] | null>(null);
  let rights = $state(false);
  let busy = $state(false);
  let error = $state<string | null>(null);
  let done = $state<ContentReport | null>(null);

  $effect(() => {
    const target = pendingExport.target;
    lines = null;
    rights = false;
    error = null;
    done = null;
    if (!target) return;
    contentParts(target.entity, target.id)
      .then((parts) => {
        if (pendingExport.target !== target) return;
        lines = parts.map((part, i) => ({
          part,
          included: i === 0,
          optional: i > 0 && !part.active,
          about: {
            author: part.about.author ?? "",
            version: part.about.version ?? "",
            page_url: part.about.page_url ?? "",
            update_url: part.about.update_url ?? "",
          },
        }));
      })
      .catch((e) => (error = errorText(e)));
  });

  const main = $derived(lines?.[0]);
  const chosen = $derived((lines ?? []).filter((l) => l.included));
  const badUrl = (value: string) => value.trim() !== "" && !isWebAddress(value);
  const ready = $derived(
    !busy &&
      rights &&
      main?.part.carry === "yes" &&
      !chosen.some((l) => badUrl(l.about.page_url) || badUrl(l.about.update_url)),
  );

  function close() {
    pendingExport.target = null;
  }

  async function run() {
    if (!main) return;
    const path = await save({
      title: t("share.contentTitle"),
      defaultPath: exportFileName(main.part.name, "zip"),
      filters: [{ name: "Zip", extensions: ["zip"] }],
    });
    if (!path) return;
    busy = true;
    error = null;
    try {
      done = await contentExport(
        chosen.map((l) => ({ entity: l.part.entity, id: l.part.id, about: $state.snapshot(l.about), optional: l.optional })),
        path,
      );
      pendingExport.exports++;
    } catch (e) {
      error = errorText(e);
    } finally {
      busy = false;
    }
  }
</script>

{#snippet fields(line: Line)}
  <div class="fields">
    {#each ABOUT_FIELDS as f (f.key)}
      <label class:wide={f.url}>
        <span class="lbl-key">{t(f.label)}</span>
        <input
          class="input"
          class:bad={f.url && badUrl(line.about[f.key])}
          type="text"
          placeholder={f.url ? "https://" : undefined}
          aria-invalid={f.url && badUrl(line.about[f.key])}
          disabled={busy}
          bind:value={line.about[f.key]}
        />
      </label>
    {/each}
    {#if line.part.original}
      <div class="wide">
        <span class="lbl-key">{t("share.madeFor")}</span>
        <span>{line.part.original.name}{line.part.original.author ? ` · ${line.part.original.author}` : ""}</span>
      </div>
    {/if}
  </div>
{/snippet}

{#if pendingExport.target}
  <Modal title={t("share.contentTitle")} onclose={busy ? undefined : close} width="560px">
    {#if error}<p class="errbox">{error}</p>{/if}
    {#if done}
      <p>{t("share.contentDone", { count: done.included.length })}</p>
      <p class="mono path">{done.archive}</p>
      {#if done.warnings.length}
        <ul class="warnbox">
          {#each done.warnings as w, i (i)}<li>{t(`share.warn.${w.key}`, { name: w.name })}</li>{/each}
        </ul>
      {/if}
    {:else if main}
      <p class="lbl-sub">{t(KIND_KEYS[main.part.kind])} · {main.part.name}</p>
      {#if main.part.carry !== "yes"}
        <p class="errbox">{t(CARRY_KEYS[main.part.carry])}</p>
      {:else}
        {@render fields(main)}
        {#if lines && lines.length > 1}
          <p class="lbl-sub extras">{t("share.contentExtras")}</p>
          <ul>
            {#each lines.slice(1) as line (`${line.part.entity}:${line.part.id}`)}
              {@const off = line.part.carry !== "yes"}
              <li>
                <div class="row" class:off>
                  <label>
                    <input type="checkbox" disabled={off || busy} bind:checked={line.included} />
                    <span class="name">{line.part.name}</span>
                  </label>
                  <span class="meta">{t(KIND_KEYS[line.part.kind])}</span>
                  <span class="meta mono">
                    {line.part.carry === "yes" ? fmtSize(line.part.bytes) : t(CARRY_KEYS[line.part.carry])}
                  </span>
                </div>
                {#if line.included}
                  {@render fields(line)}
                  {#if line.part.kind === "layer" || line.part.kind === "other"}
                    <label class="opt">
                      <input type="checkbox" disabled={busy} bind:checked={line.optional} />
                      <span>{t("share.optional")}</span>
                    </label>
                  {/if}
                {/if}
              </li>
            {/each}
          </ul>
        {/if}
        <label class="opt rights">
          <input type="checkbox" disabled={busy} bind:checked={rights} />
          <span>{t("share.rights")}</span>
        </label>
      {/if}
    {:else if !error}
      <LoadingState />
    {/if}
    {#snippet footer()}
      {#if done}
        <button class="btn btn-primary" type="button" onclick={close}>{t("common.close")}</button>
      {:else}
        <button class="btn" type="button" disabled={busy} onclick={close}>{t("common.cancel")}</button>
        <button class="btn btn-primary" type="button" disabled={!ready} onclick={() => void run()}>
          {busy ? t("share.exporting") : t("share.export")}
        </button>
      {/if}
    {/snippet}
  </Modal>
{/if}

<style>
  ul {
    list-style: none;
    margin: 6px 0 0;
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .path {
    color: var(--muted);
    font-size: 11.5px;
    overflow-wrap: anywhere;
  }
  .fields {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 8px 12px;
    margin: 8px 0 4px;
  }
  .fields > * {
    display: flex;
    flex-direction: column;
    gap: 3px;
    min-width: 0;
  }
  .wide {
    grid-column: 1 / -1;
  }
  .bad {
    border-color: var(--rosso-border);
  }
  li .fields {
    padding-left: 24px;
  }
  .extras,
  .rights {
    margin-top: 16px;
  }
  .row,
  .row label,
  .opt {
    display: flex;
    align-items: center;
    gap: 10px;
  }
  .row label {
    flex: 1;
    min-width: 0;
  }
  li .opt {
    padding-left: 24px;
  }
  .name {
    overflow-wrap: anywhere;
  }
  .off,
  .meta {
    color: var(--muted);
  }
  .meta {
    font-size: 12px;
  }
</style>
