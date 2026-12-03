// The library's filters as a step of the back/forward history (§7.2bis): what
// is kept of them, and which changes are one step.
//
// Kept: the chips, the search box and "See all" - everything that decides
// between the index, the full list and a filtered list. Not kept: the view,
// the sort, the pinned chips, which are preferences and not a place one went.
import type { FilterMap } from "./filters";

export interface FilterStep {
  query: string;
  filters: FilterMap;
  browseAll: boolean;
}

export function serializeStep(step: FilterStep): string {
  return JSON.stringify(step);
}

export function parseStep(raw: string): FilterStep {
  const obj = JSON.parse(raw) as Partial<FilterStep>;
  return {
    query: typeof obj.query === "string" ? obj.query : "",
    filters: obj.filters && typeof obj.filters === "object" ? obj.filters : {},
    browseAll: obj.browseAll === true,
  };
}

/**
 * Whether `next` continues the step `prev` started rather than opening one:
 * the letters of one search are one gesture, so back undoes the search, not
 * its last letter. Starting a search from an empty box and emptying it are
 * steps of their own, as is anything that touches a chip.
 */
export function continuesStep(prev: FilterStep | null, next: FilterStep): boolean {
  if (!prev || prev.query === "" || next.query === "") return false;
  return (
    prev.browseAll === next.browseAll && JSON.stringify(prev.filters) === JSON.stringify(next.filters)
  );
}
