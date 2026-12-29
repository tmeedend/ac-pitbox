// Reads the open season's real weathers (CHAMP§5.5) in the background, one
// round after the other, each kept with its round as soon as it is read. What
// a closed app or another season interrupts starts again on opening: what is
// left to read is always deduced from the season itself.
import { errorText } from "$lib/errors";
import { t } from "$lib/i18n/index.svelte";
import { isNoPosition } from "$lib/detail/trackPosition";
import { nav } from "$lib/shell/nav.svelte";
import { keepRealWeather, readRealWeather } from "./championship";
import { edit, opened } from "./open.svelte";
import { nextReading, realReadings, runDaysOf } from "./realWeather";

export interface ReadingFailure {
  error: string;
  /** The track has no known position: it is placed, not retried. */
  nowhere: boolean;
}

/** `failed` by reading (`readingNeeded`): a round left to read, and why. */
export const realReader = $state<{ running: boolean; failed: Record<string, ReadingFailure> }>({
  running: false,
  failed: {},
});

const left = () => (opened.view ? realReadings(opened.view.championship, opened.view.rounds) : []);

/** Reads what the open season still needs; nothing when it already runs. */
export async function readRealWeathers(): Promise<void> {
  if (realReader.running) return;
  realReader.running = true;
  try {
    for (let next = pick(); next; next = pick()) await readOne(next.round_id, next.key);
  } finally {
    realReader.running = false;
  }
}

const pick = () => nextReading(left(), realReader.failed, nav.openPack);

async function readOne(roundId: string, key: string): Promise<void> {
  const needed = () => left().some((r) => r.round_id === roundId && r.key === key);
  const round = opened.view!.championship.rounds.find((r) => r.id === roundId)!;
  const first = Math.min(0, ...runDaysOf(opened.view!.rounds.find((r) => r.round_id === roundId)));
  try {
    const archive = await readRealWeather(round.track_id, round.track_layout, round.date ?? "", -first);
    // Another season opened, or the round moved meanwhile: not its weather.
    if (!needed()) return;
    // The reading alone is written, not the season on screen: the AI
    // connector may have rewritten it meanwhile.
    await edit(
      (c) => {
        const r = c.rounds.find((x) => x.id === roundId);
        if (r) r.real_weather = archive;
      },
      (c) => keepRealWeather(c.id, roundId, archive),
    );
    // Read, and still not this round's: a date the archive writes otherwise.
    // Said, or it would be read for ever.
    if (needed()) realReader.failed[key] = { error: t("errors.realWeatherNoDate"), nowhere: false };
  } catch (e) {
    realReader.failed[key] = { error: errorText(e), nowhere: isNoPosition(e) };
  }
}

/** Reads again what failed: one reading, or all of them. */
export function retryRealWeathers(key?: string): void {
  if (key) delete realReader.failed[key];
  else realReader.failed = {};
  void readRealWeathers();
}
