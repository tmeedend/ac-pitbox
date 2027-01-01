import { expect, test, vi } from "vitest";

vi.stubGlobal("$state", <T>(value: T) => value);
vi.mock("$lib/i18n/index.svelte", () => ({ t: (key: string) => key }));
const { askChoice, askConfirm, currentDialog, notify } = await import("./dialog.svelte");

const labels = () => currentDialog()?.buttons.map((b) => b.label);

// SPEC §6: the way out on the left, what goes ahead on the right.
test("cancel always comes first and the confirmation last", async () => {
  const sure = askConfirm("delete?", { title: "x" });
  expect(labels()).toEqual(["common.cancel", "common.confirm"]);
  currentDialog()?.answer(currentDialog()?.buttons.at(-1)?.value);
  expect(await sure, "the last button confirms").toBe(true);
});

test("escape gives up, never picks one of the choices", async () => {
  const choice = askChoice("keep?", {
    title: "x",
    choices: [
      { value: "discard", label: "discard" },
      { value: "save", label: "save" },
    ],
  });
  currentDialog()?.answer(null);
  expect(await choice).toBeNull();
});

test("two questions at once are asked one after the other", async () => {
  const first = askConfirm("one", { title: "1" });
  const second = notify("two", { title: "2" });
  expect(currentDialog()?.text).toBe("one");
  currentDialog()?.answer(null);
  expect(await first, "the first answer goes to the first question").toBe(false);
  expect(currentDialog()?.text).toBe("two");
  currentDialog()?.answer(null);
  await second;
  expect(currentDialog()).toBeNull();
});
