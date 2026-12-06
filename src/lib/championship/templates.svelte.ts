// The shipped weekend formats as sessions (CHAMP§6.1), read once for the whole
// app: the pickers and the calendar cards name a weekend by them.
import { templateSessions, type Session, type Template } from "./championship";
import { TEMPLATES } from "./labels";

const read = $state<{ all: Partial<Record<Template, Session[]>> }>({ all: {} });
let asked = false;

/** Every template's sessions, chained; empty until read. A failed read is
 * tried again at the next call. */
export function weekendTemplates(): Partial<Record<Template, Session[]>> {
  if (!asked) {
    asked = true;
    Promise.all(TEMPLATES.map(async (t) => [t, await templateSessions(t, false)] as const))
      .then((list) => (read.all = Object.fromEntries(list)))
      .catch((e) => {
        asked = false;
        console.warn("weekend templates not read", e);
      });
  }
  return read.all;
}
