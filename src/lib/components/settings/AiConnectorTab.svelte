<script lang="ts">
  // Réglages › Connecteur IA (MCP§3) : l'interrupteur, ce qui part chez
  // l'éditeur de l'IA (MCP§6), et de quoi brancher chaque client (MCP§2).
  //
  // L'interrupteur s'applique tout de suite, hors du bouton Enregistrer de
  // l'écran : une case cochée qui attendait l'enregistrement se lisait comme
  // un connecteur en panne. Dire avant l'allumage ce qui part : c'est le prix
  // du service, et la seule chose que l'utilisateur ne peut pas deviner.
  import Field from "$lib/components/ui/Field.svelte";
  import { t } from "$lib/i18n/index.svelte";
  import { errorText } from "$lib/errors";
  import { FEATURE_CHAMPIONSHIPS } from "$lib/features";
  import { confirm } from "@tauri-apps/plugin-dialog";
  import {
    clearDescriptionTranslations,
    countDescriptionTranslations,
    installInClaude,
    mcpStatus,
    setMcpEnabled,
    type McpStatus,
  } from "$lib/mcp/connector";
  import { bumpLibraryVersion } from "$lib/library/libraryVersion.svelte";

  let status = $state<McpStatus | null>(null);
  let message = $state<string | null>(null);
  /** Mods whose description has been translated (MCP§9, lot 7). */
  let translations = $state(0);
  let copied = $state<string | null>(null);

  async function refresh() {
    try {
      [status, translations] = await Promise.all([mcpStatus(), countDescriptionTranslations()]);
    } catch (e) {
      message = errorText(e);
    }
  }

  $effect(() => {
    void refresh();
    // The state follows a save made on this screen, and the clients' calls.
    const timer = setInterval(() => void refresh(), 5000);
    return () => clearInterval(timer);
  });

  async function onSwitch(enabled: boolean) {
    message = null;
    try {
      await setMcpEnabled(enabled);
    } catch (e) {
      message = errorText(e);
    }
    await refresh();
  }

  async function onClearTranslations() {
    const ok = await confirm(t("mcp.translationsConfirm"), { title: t("mcp.translations"), kind: "warning" });
    if (!ok) return;
    message = null;
    try {
      await clearDescriptionTranslations();
      bumpLibraryVersion();
    } catch (e) {
      message = errorText(e);
    }
    await refresh();
  }

  async function onInstall() {
    message = null;
    try {
      await installInClaude();
      message = t("mcp.claudeReady");
    } catch (e) {
      message = errorText(e);
    }
  }

  async function copy(what: string, text: string) {
    try {
      await navigator.clipboard.writeText(text);
      copied = what;
      setTimeout(() => (copied = copied === what ? null : copied), 2000);
    } catch (e) {
      console.error("copy the client configuration", e);
    }
  }

  function time(iso: string): string {
    return new Date(iso).toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" });
  }
</script>

<div class="tab">
  <Field hint={t("mcp.enabledHint")}>
    <label class="check">
      <input
        type="checkbox"
        checked={status?.enabled ?? false}
        disabled={!status}
        onchange={(e) => onSwitch((e.currentTarget as HTMLInputElement).checked)}
      />
      <span>{t("mcp.enabled")}</span>
    </label>
  </Field>

  {#if status}
    <Field label={t("mcp.state")}>
      <p class="state mono">
        <span class:on={status.running}>{status.running ? t("mcp.on") : t("mcp.off")}</span>
        {#each status.clients as c (c.name)}
          <span class="seen">· {c.name} {time(c.last_call)}</span>
        {/each}
      </p>
    </Field>
    {#if status.enabled && !status.running}
      <p class="warnbox">{t("errors.mcpNotStarted")}</p>
    {/if}
    {#if !status.bridge_found}
      <p class="warnbox">{t("errors.mcpBridgeMissing")}</p>
    {/if}
    <!-- An older bridge still works, without what came since — following
         Pit Box through an update, for one. Claude Desktop keeps its own copy:
         a new package replaces it. -->
    {#each status.stale_bridges as b (b)}
      <p class="warnbox" title={b}>{t("mcp.staleBridge")}</p>
    {/each}
  {/if}

  <h3 class="lbl section">{t("mcp.sentTitle")}</h3>
  <p class="text">{t("mcp.sent")}</p>
  {#if FEATURE_CHAMPIONSHIPS}<p class="text">{t("mcp.sentChampionships")}</p>{/if}
  <p class="text">{t("mcp.neverSent")}</p>

  {#if translations}
    <Field label={t("mcp.translations")}>
      <div class="row">
        <span class="state mono">{translations}</span>
        <button class="btn" type="button" onclick={onClearTranslations}>{t("mcp.translationsClear")}</button>
      </div>
    </Field>
  {/if}

  <h3 class="lbl section">{t("mcp.clientsTitle")}</h3>

  <Field label={t("mcp.claude")} hint={t("mcp.claudeHint")}>
    <div class="row">
      <button class="btn" type="button" onclick={onInstall} disabled={!status?.bridge_found}>
        {t("mcp.claudeInstall")}
      </button>
    </div>
  </Field>

  {#if status}
    <Field label={t("mcp.chatgpt")} hint={t("mcp.chatgptHint")}>
      <div class="snippet">
        <pre class="mono">{status.chatgpt_toml}</pre>
        <button class="btn" type="button" onclick={() => copy("chatgpt", status!.chatgpt_toml)}>
          {copied === "chatgpt" ? t("mcp.copied") : t("mcp.copy")}
        </button>
      </div>
    </Field>

    <Field label={t("mcp.gemini")} hint={t("mcp.geminiHint")}>
      <div class="snippet">
        <pre class="mono">{status.gemini_json}</pre>
        <button class="btn" type="button" onclick={() => copy("gemini", status!.gemini_json)}>
          {copied === "gemini" ? t("mcp.copied") : t("mcp.copy")}
        </button>
      </div>
    </Field>
  {/if}

  {#if message}
    <p class="done">{message}</p>
  {/if}
</div>

<style>
  .tab {
    display: flex;
    flex-direction: column;
    max-width: 620px;
  }
  .check {
    display: inline-flex;
    align-items: center;
    gap: 7px;
    cursor: pointer;
  }
  .state {
    margin: 0;
    font-size: 12px;
    color: var(--muted);
  }
  .on {
    color: var(--txt);
  }
  .seen {
    margin-left: 6px;
  }
  .section {
    margin: 26px 0 8px;
  }
  .warnbox {
    margin: 12px 0 0;
  }
  .text {
    margin: 0 0 8px;
    font-size: 12px;
    color: var(--muted);
    line-height: 1.5;
  }
  .row {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .snippet {
    display: flex;
    align-items: flex-start;
    gap: 8px;
  }
  .snippet pre {
    flex: 1;
    min-width: 0;
    margin: 0;
    padding: 8px 10px;
    font-size: 11px;
    background: var(--card);
    border: 1px solid var(--line);
    overflow-x: auto;
    white-space: pre;
  }
  .done {
    margin: 14px 0 0;
    font-size: 12px;
    color: var(--muted);
  }
</style>
