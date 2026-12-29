<script lang="ts">
  // The field the wizard is about to create (CHAMP§14.1bis): a card per team,
  // the cars on their own by car, then the cars left out and why. It shows
  // `drawField`'s own result, which the creation writes.
  import { t } from "$lib/i18n/index.svelte";
  import { previewSrc, type ModCard } from "$lib/library/library";
  import type { SkinItem } from "$lib/launch/launch";
  import type { CarClass } from "$lib/championship/championship";
  import type { FieldDraw, FieldUnit } from "$lib/championship/fieldDraw";
  import { carClassName } from "$lib/championship/labels";

  interface Props {
    draw: FieldDraw;
    /** Each team's name and colour, in order; null for a team without one. */
    labels: ({ name: string; color: string } | null)[];
    cardOf: Map<string, ModCard>;
    skinsOf: Record<string, SkinItem[]>;
    /** The classes of a per-class field; empty for a single one. */
    classRows: CarClass[];
    classColor: (id: string) => string;
    /** The key of the unit the sheet beside shows. */
    shown: string;
    unused: string[];
    others: string[];
    onlook: (key: string) => void;
    /** Absent: no place to give. */
    onbring?: (carId: string) => void;
    onaddteam?: () => void;
  }
  const { draw, labels, cardOf, skinsOf, classRows, classColor, shown, unused, others, onlook, onbring, onaddteam }: Props = $props();

  interface Card {
    key: string;
    label: { name: string; color: string } | null;
    units: FieldUnit[];
  }
  const isPlayer = (u: FieldUnit) => u.entries.some((e) => e.is_player);
  /** A class's cards: its teams, then its cars on their own, one card a car. */
  function cardsOf(classId: string | null): Card[] {
    const teams = draw.units.filter((u) => u.team);
    const out: Card[] = [];
    const alone = new Map<string, Card>();
    for (const u of draw.units) {
      if (classId !== null && u.classId !== classId) continue;
      if (u.team) {
        out.push({ key: u.key, label: labels[teams.indexOf(u)] ?? null, units: [u] });
        continue;
      }
      const by = isPlayer(u) ? "" : u.car;
      const card = alone.get(by);
      if (card) card.units.push(u);
      else alone.set(by, { key: u.key, label: null, units: [u] });
    }
    return [...out, ...alone.values()];
  }
  const sections = $derived(
    classRows.length ? classRows.map((c) => ({ c, cards: cardsOf(c.id) })).filter((x) => x.cards.length) : [{ c: null, cards: cardsOf(null) }],
  );
  const name = (id: string) => cardOf.get(id)?.display_name ?? id;
  function imageOf(card: Card): string | null {
    const { car, entries } = card.units[0];
    return skinsOf[car]?.find((s) => s.id === entries[0].skin)?.preview ?? cardOf.get(car)?.preview ?? null;
  }
  function who(card: Card): string {
    const entries = card.units.flatMap((u) => u.entries);
    const n = entries.length - 1;
    if (entries[0].is_player) return n === 0 ? t("championship.wizard.grid.youAlone") : n === 1 ? t("championship.wizard.grid.youAndOne") : t("championship.wizard.grid.youAnd", { count: n });
    const own = new Set(entries.filter((e) => e.car_id === card.units[0].car).map((e) => e.skin)).size;
    return own === 1 ? t("championship.wizard.grid.oneLivery") : t("championship.wizard.liveryCount", { count: own });
  }
  /** The cars that complete a team short of liveries. */
  const guests = (card: Card) => [...new Set(card.units.flatMap((u) => u.entries.map((e) => e.car_id)))].filter((id) => id !== card.units[0].car);
  const noTeams = $derived(!draw.units.some((u) => u.team));
  const leftOut = $derived(
    [
      { why: t("championship.wizard.grid.other"), ids: others },
      { why: t(noTeams ? "championship.wizard.grid.noPlaceLeft" : "championship.wizard.grid.noTeamLeft"), ids: unused },
    ].filter((x) => x.ids.length),
  );
</script>

{#each sections as { c, cards } (c?.id ?? "")}
  {#if c}<div class="cls"><i class="sw" style:background={classColor(c.id)}></i><b>{carClassName(c)}</b></div>{/if}
  <div class="grid">
    {#each cards as card (card.key)}
      {@const car = card.units[0].car}
      {@const image = imageOf(card)}
      {@const year = cardOf.get(car)?.year}
      <button class="card" class:on={card.units.some((u) => u.key === shown)} type="button" aria-pressed={card.units.some((u) => u.key === shown)} onclick={() => onlook(card.key)}>
        <span class="top">
          {#if card.label}<i class="sw" style:background={card.label.color}></i>{/if}
          <span class="team">{card.label?.name ?? t("championship.wizard.grid.noTeam")}</span>
          <span class="mono">{year ?? t("championship.wizard.unknownYear")}</span>
        </span>
        <span class="shot">{#if image}<img src={previewSrc(image)} alt="" loading="lazy" />{/if}</span>
        <b>{name(car)}</b>
        <span class="small">{who(card)}{#each guests(card) as id (id)}, {t("championship.wizard.grid.with", { car: name(id) })}{/each}</span>
      </button>
    {/each}
    {#if onaddteam}<button class="card add" type="button" onclick={onaddteam}>{t("championship.wizard.grid.addTeam")}</button>{/if}
  </div>
{/each}

{#if onbring && leftOut.length}
  <div class="out">
    <b>{t("championship.wizard.grid.leftOut", { count: others.length + unused.length })}</b>
    {#each leftOut as g (g.why)}
      <div class="why">
        <span class="small">{g.why}</span>
        <div class="chips">
          {#each g.ids as id (id)}
            <button class="chip" type="button" aria-label={t("championship.wizard.grid.bring", { car: name(id) })} onclick={() => onbring(id)}>+ {name(id)}</button>
          {/each}
        </div>
      </div>
    {/each}
  </div>
{/if}

<style>
  .cls,
  .top {
    display: flex;
    align-items: center;
    gap: 6px;
  }
  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(170px, 1fr));
    gap: 8px;
  }
  .card {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 8px;
    border: 1px solid var(--line);
    border-radius: 8px;
    background: var(--card);
    color: var(--txt);
    text-align: left;
    cursor: pointer;
  }
  .card.on {
    border-color: var(--rosso-border);
    background: var(--rosso-dim);
  }
  .card.add {
    align-items: center;
    justify-content: center;
    min-height: 120px;
    border-style: dashed;
    background: none;
    color: var(--muted);
  }
  .top,
  .small {
    color: var(--muted);
    font-size: 12px;
  }
  .team {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .shot {
    aspect-ratio: 16 / 9;
    border-radius: 6px;
    overflow: hidden;
    background: var(--raised);
  }
  .shot img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .sw {
    flex: none;
    width: 10px;
    height: 10px;
    border-radius: 2px;
  }
  .out {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 12px;
    border: 1px solid var(--line);
    border-radius: 8px;
    background: var(--panel);
  }
  .why {
    display: grid;
    grid-template-columns: 130px minmax(0, 1fr);
    gap: 8px;
  }
  .chips {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    max-height: 160px;
    overflow: auto;
  }
  .chip {
    padding: 3px 10px;
    border: 1px solid var(--line);
    border-radius: 12px;
    background: var(--card);
    color: var(--txt);
    cursor: pointer;
  }
</style>
