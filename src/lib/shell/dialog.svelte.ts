// The questions and messages the app puts over its screens, drawn by
// `DialogHost`. They replace the system boxes of `@tauri-apps/plugin-dialog`,
// which ignore the theme, the interface zoom and the gamepad: only its file
// pickers (`open`, `save`) are still used (`check-conventions`, `no-native-dialog`).
import { t } from "$lib/i18n/index.svelte";

interface Button {
  label: string;
  value: unknown;
}

export interface Dialog {
  title: string;
  text: string;
  /** Left to right: the way out first, what goes ahead last (SPEC §6). */
  buttons: Button[];
  /** Closes it; the next one waiting, if any, is then shown. */
  answer: (value: unknown) => void;
}

const queue = $state<Dialog[]>([]);

/** The one on screen: the others wait for its answer. */
export const currentDialog = (): Dialog | null => queue[0] ?? null;

const ask = (title: string, text: string, buttons: Button[]): Promise<unknown> =>
  new Promise((resolve) => {
    queue.push({
      title,
      text,
      buttons,
      answer: (value) => {
        queue.shift();
        resolve(value);
      },
    });
  });

/** Several ways on, the recommended one **last**. `null`: cancelled. */
export async function askChoice<T extends string>(
  text: string,
  o: { title: string; choices: { label: string; value: T }[]; cancelLabel?: string },
): Promise<T | null> {
  const cancel = { label: o.cancelLabel ?? t("common.cancel"), value: null };
  return (await ask(o.title, text, [cancel, ...o.choices])) as T | null;
}

export async function askConfirm(
  text: string,
  o: { title: string; okLabel?: string; cancelLabel?: string },
): Promise<boolean> {
  const ok = { label: o.okLabel ?? t("common.confirm"), value: "ok" as const };
  return (await askChoice(text, { ...o, choices: [ok] })) === "ok";
}

/** Something to read, with nothing to decide. */
export async function notify(text: string, o: { title: string }): Promise<void> {
  await ask(o.title, text, [{ label: t("common.close"), value: null }]);
}
