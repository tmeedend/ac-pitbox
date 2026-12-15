// A screen asking the library to open on a filter: « the cars of this class ».
// The two libraries stay mounted, so a request is read by the one whose kind it
// names and then cleared - nothing is written to the saved filters.
import type { ModKind } from "./library";

export interface LibraryAsk {
  kind: ModKind;
  /** The filter key (`category` is the class of a car). */
  key: string;
  value: string;
}

export const libraryAsk = $state<{ pending: LibraryAsk | null }>({ pending: null });

export function askLibrary(ask: LibraryAsk): void {
  libraryAsk.pending = ask;
}

/** The request for this library, if any - and it is then spent. */
export function takeLibraryAsk(kind: ModKind): LibraryAsk | null {
  const ask = libraryAsk.pending;
  if (!ask || ask.kind !== kind) return null;
  libraryAsk.pending = null;
  return ask;
}
