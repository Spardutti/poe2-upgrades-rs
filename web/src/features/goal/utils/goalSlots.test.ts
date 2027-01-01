import { describe, expect, it } from "vitest";
import type { SlotItem, SlotView } from "../../gear/types/gear";
import { goalProblem, goalSlots } from "./goalSlots";

const worn = { name: "Worn" } as SlotItem;

function view(slot: string, yours: SlotItem | null = worn): SlotView {
  return { pair: { slot, target_slot: slot, yours, target: null, placement: "scored" }, gap: null };
}

describe("goalSlots", () => {
  it("R4 Boots, Ring 1 and Weapon 1 can be ticked; swap, charm, flask and jewel cannot", () => {
    const views = ["Boots", "Ring 1", "Weapon 1", "Weapon 1 Swap", "Charm 1", "Flask 1", "Jewel 32763"].map((slot) => view(slot));

    expect(goalSlots(views)).toEqual(["Boots", "Ring 1", "Weapon 1"]);
  });

  it("R4 an empty helmet can be ticked and an empty off hand cannot", () => {
    expect(goalSlots([view("Helmet", null), view("Weapon 2", null)])).toEqual(["Helmet"]);
  });
});

describe("goalProblem", () => {
  const good = { template: "# to Spirit", total: "100", slots: ["Boots"], max: "" };
  const slots = (count: number): string[] => Array.from({ length: count }, (_, at) => `Slot ${at}`);

  it.each([
    ["R4 no slot ticked", { slots: [] }, "Tick at least 1 slot to change"],
    ["R4 4 slots", { slots: slots(4) }, null],
    ["R4 5 slots", { slots: slots(5) }, "Tick at most 4 slots"],
    ["R1 no mod", { template: null }, "Pick the mod you want"],
    ["R1 a total of 0", { total: "0" }, "The total needs a number above 0, like 100"],
    ["R1 an empty total", { total: "" }, "The total needs a number above 0, like 100"],
    ["R1 a total of abc", { total: "abc" }, "The total needs a number above 0, like 100"],
    ["R5 a max spend of 0", { max: "0" }, "Max spend needs a number above 0, like 10"],
    ["a complete form", {}, null],
  ])("%s", (_name, change, problem) => {
    expect(goalProblem({ ...good, ...change })).toBe(problem);
  });
});
