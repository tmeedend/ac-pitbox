<script lang="ts">
  // The list of links of the import screen (§4.8): a `.txt` of addresses, each
  // with what can be done with it, and the archives the browser dropped in
  // Downloads meanwhile. The state lives in `linkList.svelte.ts`, so a list
  // dropped on another screen arrives here already read.
  import { t } from "$lib/i18n/index.svelte";
  import { canStartUpdate } from "$lib/library/modUpdates.svelte";
  import { importState } from "$lib/workshop/importState.svelte";
  import {
    closeLinkList,
    dismissArrived,
    downloadLink,
    downloadSelection,
    importArrived,
    linkList,
    linkName,
    openLink,
    pickLinkList,
    setWatchEnabled,
    stopSelection,
    stopWatch,
    watchEnabled,
    type Link,
  } from "$lib/workshop/linkList.svelte";

  const selected = $derived(
    linkList.links.filter(
      (l) => l.state === "download" && linkList.checked[l.url] && linkList.status[l.url]?.kind !== "imported",
    ).length,
  );
  const busy = $derived(linkList.running || !canStartUpdate());

  /** What the line says about its address, after what happened to it. */
  function note(l: Link): string | null {
    const s = linkList.status[l.url];
    if (s?.kind === "imported") return t("linkList.imported");
    if (s?.kind === "page") return t("linkList.wasPage");
    if (s?.kind === "opened") return t("linkList.opened");
    if (s?.kind === "error") return s.message;
    if (l.state === "refused") return t(l.refusal === "credentials" ? "linkList.refusedCredentials" : "linkList.refusedLocal");
    if (l.knownAs) return t("linkList.known", { name: l.knownAs });
    if (l.state === "page") return t("linkList.page");
    return null;
  }

  /** « Ouvrir » for what Pit Box cannot download, « Télécharger » otherwise. */
  function opensInBrowser(l: Link): boolean {
    const s = linkList.status[l.url]?.kind;
    return l.state === "page" || s === "page" || s === "opened";
  }

  function toggle(l: Link, on: boolean): void {
    linkList.checked = { ...linkList.checked, [l.url]: on };
  }
</script>

<section class="links">
  <h3>{t("linkList.title")}</h3>
  {#if !linkList.file}
    <p class="hint">{t("linkList.hint")}</p>
    <button class="btn" type="button" onclick={() => void pickLinkList()}>{t("linkList.choose")}</button>
  {:else}
    <div class="head">
      <span class="file mono">{linkList.file}</span>
      <span class="blk-n">{t("linkList.count", { count: linkList.links.length })}</span>
      <span class="grow"></span>
      <button class="btn" type="button" disabled={linkList.running} onclick={() => void pickLinkList()}>
        {t("linkList.another")}
      </button>
      <button class="btn" type="button" disabled={linkList.running} onclick={() => void closeLinkList()}>
        {t("linkList.close")}
      </button>
    </div>

    <ul class="rows">
      {#each linkList.links as l (l.url)}
        {@const s = linkList.status[l.url]}
        <li class:off={l.state === "refused"} class:done={s?.kind === "imported"}>
          <input
            type="checkbox"
            checked={!!linkList.checked[l.url]}
            disabled={l.state !== "download" || linkList.running}
            onchange={(e) => toggle(l, e.currentTarget.checked)}
            aria-label={linkName(l)}
          />
          <div class="what">
            <span class="name">{linkName(l)}</span>
            <span class="url mono" title={l.url}>{l.url}</span>
            {#if note(l)}<span class="note" class:err={s?.kind === "error"}>{note(l)}</span>{/if}
          </div>
          {#if l.state !== "refused" && s?.kind !== "imported"}
            {#if opensInBrowser(l)}
              <button class="btn" type="button" onclick={() => void openLink(l)}>{t("linkList.open")}</button>
            {:else}
              <button class="btn" type="button" disabled={busy} onclick={() => void downloadLink(l)}>
                {t("linkList.download")}
              </button>
            {/if}
          {/if}
        </li>
      {/each}
    </ul>

    <div class="actions">
      {#if linkList.running}
        <button class="btn" type="button" disabled={linkList.stopping} onclick={stopSelection}>{t("linkList.stop")}</button>
      {:else}
        <button
          class="btn btn-primary"
          type="button"
          disabled={busy || selected === 0}
          onclick={() => void downloadSelection()}
        >
          {t("linkList.downloadSelection", { count: selected })}
        </button>
      {/if}
      <label class="check">
        <input type="checkbox" checked={watchEnabled()} onchange={(e) => setWatchEnabled(e.currentTarget.checked)} />
        <span>{t("linkList.watchToggle")}</span>
      </label>
    </div>

    {#if linkList.watching}
      <div class="watch">
        <span class="dot" aria-hidden="true"></span>
        <span>{t("linkList.watching")}</span>
        <span class="dir mono" title={linkList.watching.dir}>{linkList.watching.dir}</span>
        <button class="btn" type="button" onclick={() => void stopWatch()}>{t("linkList.stop")}</button>
      </div>
    {/if}

    {#each linkList.arrived as a (a.path)}
      <div class="arrived">
        <span>{t("linkList.arrived", { name: a.name })}</span>
        {#if a.url}
          {@const link = linkList.links.find((l) => l.url === a.url)}
          {#if link}<span class="for">{t("linkList.arrivedFor", { name: linkName(link) })}</span>{/if}
        {/if}
        <span class="grow"></span>
        <button
          class="btn btn-primary"
          type="button"
          disabled={importState.importing || linkList.running}
          onclick={() => void importArrived(a)}
        >
          {t("linkList.import")}
        </button>
        <button class="btn" type="button" onclick={() => dismissArrived(a.path)}>{t("linkList.dismiss")}</button>
      </div>
    {/each}
  {/if}
  {#if linkList.error}<div class="errbox">{linkList.error}</div>{/if}
</section>

<style>
  .links {
    border: 1px solid var(--line);
    background: var(--panel2);
    padding: 14px 16px;
    margin-bottom: 16px;
  }
  h3 {
    font-size: 11px;
    text-transform: uppercase;
    letter-spacing: 1px;
    color: var(--muted);
    margin-bottom: 8px;
  }
  .hint {
    font-size: 11.5px;
    color: var(--faint);
    line-height: 1.55;
    max-width: 620px;
    margin-bottom: 12px;
  }
  .head,
  .actions,
  .watch,
  .arrived {
    display: flex;
    align-items: center;
    gap: 10px;
    flex-wrap: wrap;
  }
  .file {
    font-size: 12px;
    color: var(--txt2);
  }
  .grow {
    flex: 1;
  }
  /* Bounded, like the last report: a list of eighty addresses must not push
     the rest of the screen out of view. */
  .rows {
    list-style: none;
    margin: 12px 0;
    padding: 0;
    max-height: 360px;
    overflow-y: auto;
    border-top: 1px solid var(--line);
  }
  .rows li {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 7px 0;
    border-bottom: 1px solid var(--line);
  }
  .rows li.off {
    opacity: 0.5;
  }
  .what {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .name {
    font-size: 12px;
    color: var(--txt2);
  }
  .done .name {
    color: var(--muted);
  }
  .url {
    font-size: 10px;
    color: var(--faint);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    user-select: text;
  }
  .note {
    font-size: 11px;
    color: var(--muted);
  }
  .note.err {
    color: var(--rosso-bright);
  }
  .check {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 11.5px;
    color: var(--muted);
    cursor: pointer;
  }
  .watch {
    margin-top: 12px;
    font-size: 11.5px;
    color: var(--txt2);
  }
  .watch .dir {
    font-size: 10px;
    color: var(--faint);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    max-width: 280px;
  }
  .dot {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: var(--green);
  }
  .arrived {
    margin-top: 10px;
    padding: 9px 12px;
    border: 1px solid var(--line);
    background: var(--panel);
    font-size: 12px;
    color: var(--txt2);
  }
  .arrived .for {
    font-size: 11px;
    color: var(--muted);
  }
  .btn {
    background: var(--raised);
    color: var(--txt2);
    border: 1px solid var(--line);
    font-size: 11px;
    padding: 6px 12px;
  }
  .btn.btn-primary {
    background: var(--rosso);
    color: #fff;
    border-color: var(--rosso);
  }
  .btn:disabled {
    opacity: 0.5;
  }
  .errbox {
    margin-top: 12px;
  }
</style>
