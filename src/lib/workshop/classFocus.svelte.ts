// The class the Classes tab should open on arrival - set by the car sheet's
// "Why this class?" line, whose link leads to the rule (the class's proofs).
// Read and cleared by the Classes tab; a state, like `rulesFocus`.
import { requestSection } from "$lib/shell/nav.svelte";

export const classFocus = $state<{ id: string | null }>({ id: null });

export async function showClass(id: string): Promise<void> {
  classFocus.id = id;
  if (!(await requestSection("classes"))) classFocus.id = null;
}
