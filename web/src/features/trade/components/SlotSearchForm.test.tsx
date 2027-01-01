import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it, vi } from "vitest";
import { item } from "../../gear/test/gaps";
import type { SlotPair } from "../../gear/types/gear";
import type { SlotSearch } from "../hooks/useSlotSearch";
import type { UniqueMode } from "../types/trade";
import { SlotSearchForm } from "./SlotSearchForm";

vi.mock("@tauri-apps/api/core", () => ({ invoke: () => new Promise(() => undefined), Channel: class {} }));

const search: SlotSearch = {
  fields: { league: "Standard", max: "", currency: "exalted", sellers: "instant_buyout", keepMoveSpeed: true, keepSkills: true, keepResists: true, base: "similar", uniqueMode: "copies", spiritNeeded: "", ignoreEquipped: false },
  set: { league: () => undefined, max: () => undefined, currency: () => undefined, sellers: () => undefined, keepMoveSpeed: () => undefined, keepSkills: () => undefined, keepResists: () => undefined, base: () => undefined, uniqueMode: () => undefined, spiritNeeded: () => undefined, ignoreEquipped: () => undefined },
  form: { target_code: "t" } as SlotSearch["form"],
  mustHave: ["# to Spirit"],
  setMustHave: () => undefined,
  avoid: ["#% to Chaos Resistance"],
  setAvoid: () => undefined,
  spirit: { pick: null, save: () => undefined },
};

function form(slot: string, unique = false, uniqueMode: UniqueMode = "copies"): string {
  const target = item("Yoke of Suffering", { rarity: unique ? "UNIQUE" : "RARE" });
  const pair: SlotPair = { slot, target_slot: slot, yours: null, target, placement: "scored" };
  return renderToStaticMarkup(
    <SlotSearchForm leagues={[]} pair={pair} search={{ ...search, fields: { ...search.fields, uniqueMode } }} isPending={false} onSearch={() => undefined} />,
  );
}

describe("SlotSearchForm", () => {
  it("a unique target offers 'Copies of Yoke of Suffering'", () => {
    expect(form("Amulet", true)).toContain("Copies of Yoke of Suffering");
  });

  it("a unique target offers 'Rares instead'", () => {
    expect(form("Amulet", true)).toContain("Rares instead");
  });

  it("a unique target in Copies hides Bases", () => {
    expect(form("Amulet", true)).not.toContain("Bases");
  });

  it("a unique target in Rares instead shows the Bases choice", () => {
    expect(form("Amulet", true, "rares")).toContain("Bases");
  });

  it("a rare target shows Must have loading the mods its slot can roll", () => {
    expect(form("Amulet")).toContain("Loading the mods this slot can roll…");
  });

  it("a unique target in Copies shows no Must have box", () => {
    expect(form("Amulet", true)).not.toContain("Must have");
  });

  it("a rare target shows its avoided '#% to Chaos Resistance' with a remove button", () => {
    expect(form("Amulet")).toContain('aria-label="Remove #% to Chaos Resistance"');
  });

  it("a unique target in Copies shows no Avoid box", () => {
    expect(form("Amulet", true)).not.toContain(">Avoid<");
  });

  it("a rare target shows Spirit to add", () => {
    expect(form("Amulet")).toContain("Spirit to add");
  });

  it("a rare target shows Bases", () => {
    expect(form("Amulet")).toContain("Bases");
  });

  it("a rare target has no 'Rares instead' choice", () => {
    expect(form("Amulet")).not.toContain("Rares instead");
  });

  it("the movement speed choice shows for Boots", () => {
    expect(form("Boots")).toContain("Movement speed");
  });

  it("the movement speed choice does not show for Gloves", () => {
    expect(form("Gloves")).not.toContain("Movement speed");
  });

  it.each([
    ["copies", false],
    ["rares", true],
  ] as const)("R3 a unique target in %s shows the resistances box: %s", (mode, shown) => {
    expect(form("Amulet", true, mode).includes("Keep my resistances capped")).toBe(shown);
  });

  it("your robe's Heart of Ice gets a Keep checkbox", () => {
    const yours = item("Soul Salvation", { item_type: "Body Armour", explicits: ["Grants Skill: Heart of Ice"] });
    const pair: SlotPair = { slot: "Body Armour", target_slot: "Body Armour", yours, target: null, placement: "scored" };
    const html = renderToStaticMarkup(<SlotSearchForm leagues={[]} pair={pair} search={search} isPending={false} onSearch={() => undefined} />);

    expect(html.replace(/<[^>]+>/g, "")).toContain("Keep Heart of Ice: every result must have it");
  });

  it("with a Spirit must-have, the need shows only when there is a target", () => {
    const pair: SlotPair = { slot: "Amulet", target_slot: "Amulet", yours: item("Idol"), target: null, placement: "scored" };
    const shows = ["t", ""].map((target_code) => {
      const withTarget = { ...search, form: { ...search.form, target_code } };
      return renderToStaticMarkup(<SlotSearchForm leagues={[]} pair={pair} search={withTarget} isPending={false} onSearch={() => undefined} />).includes("Working out your spirit…");
    });

    expect(shows).toEqual([true, false]);
  });
});
