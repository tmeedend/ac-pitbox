<script lang="ts">
  // "Online: 4 servers · 37 players" on a track's sheet (SPEC-play-online.md,
  // v2: the library leading to the Online page, case 5 — the tracks one
  // drives). Counted by the backend on the raw lobby list it shares with the
  // Online page (`online/lobby_cache.rs`): no library, no disk, no server.
  // The sheet does not wait for it: the group appears when the count is
  // there, and its button opens the Online page on this track.
  //
  // Nothing at all when the lobby cannot be reached or nobody drives here:
  // an error, or a zero, would be noise on a sheet about something else.
  import { onMount } from "svelte";
  import { t } from "$lib/i18n/index.svelte";
  import { trackActivity, type TrackActivity } from "$lib/online/online";
  import { openOnline } from "$lib/online/intent.svelte";
  import BandGroup from "$lib/components/detail/BandGroup.svelte";

  interface Props {
    /** The track's folder. */
    trackId: string;
    /** Its layout folders, `""` for a single layout. */
    layouts: string[];
  }
  let { trackId, layouts: trackLayouts }: Props = $props();

  let activity = $state<TrackActivity | null>(null);
  onMount(() => {
    trackActivity(trackId, trackLayouts)
      .then((a) => (activity = a))
      .catch((e) => console.warn("online activity for the track sheet", e));
  });
</script>

<!-- A group of the track's band like its neighbours, and the last of them: it
     speaks of the track elsewhere, not of the track here. -->
{#if activity && activity.servers > 0}
  {@const layouts = activity.layouts}
  <BandGroup title={t("nav.online")}>
    <p>{t("online.trackActivityServers", { count: activity.servers })}</p>
    <p class="players">{t("online.trackActivityPlayers", { count: activity.players })}</p>
    <button class="btn" type="button" onclick={() => openOnline({ kind: "track", layouts })}>
      {t("online.trackActivityOpen")}
    </button>
  </BandGroup>
{/if}

<style>
  p {
    font-size: 13px;
    color: var(--txt2);
  }
  .players {
    margin: 2px 0 10px;
    color: var(--muted);
  }
</style>
