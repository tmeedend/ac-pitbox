<script lang="ts">
  // Why a mod shows in the library and in the game (§2): several users read
  // the two folders as two copies. Folded, for Files › Game folder; where the
  // link type is chosen, `ConfigFields` says the same around its two choices.
  // The method chosen in the settings stays readable while folded.
  import { onMount } from "svelte";
  import DeployModeText from "./DeployModeText.svelte";
  import { getConfig, type AppConfig } from "$lib/config";
  import { t } from "$lib/i18n/index.svelte";

  let mode = $state<AppConfig["prefs"]["deploy_mode"] | null>(null);
  onMount(() => {
    getConfig()
      .then((c) => (mode = c.prefs.deploy_mode))
      .catch((e) => console.warn("TwoFoldersNote: link method not read", e));
  });
</script>

{#if mode}
  <p class="current">
    {t("settings.deployCurrent")} · <b>{t(mode === "symlink" ? "settings.deploySymlink" : "settings.deployHardlink")}</b>
  </p>
{/if}
<details>
  <summary>{t("settings.twoFoldersTitle")}</summary>
  <p>{t("settings.twoFoldersIntro")}</p>
  <div class="modes">
    <div>
      <div class="name">{t("settings.deployHardlink")}</div>
      <DeployModeText mode="hardlink" />
    </div>
    <div>
      <div class="name">{t("settings.deploySymlink")}</div>
      <DeployModeText mode="symlink" />
    </div>
  </div>
  <p>{t("settings.deployBoth")}</p>
  <p>{t("settings.twoFoldersDelete")}</p>
</details>

<style>
  .current {
    margin: 0;
    font-size: 12px;
    color: var(--txt2);
  }
  .current b {
    color: var(--txt);
    font-weight: 600;
  }
  details {
    font-size: 12px;
    line-height: 1.5;
    color: var(--txt2);
  }
  summary {
    cursor: pointer;
    color: var(--blue);
  }
  p {
    max-width: 90ch;
    margin: 6px 0;
  }
  .modes {
    display: flex;
    flex-wrap: wrap;
    gap: 8px 32px;
  }
  .modes > div {
    flex: 1 1 320px;
  }
  .name {
    color: var(--txt);
    font-weight: 600;
  }
</style>
