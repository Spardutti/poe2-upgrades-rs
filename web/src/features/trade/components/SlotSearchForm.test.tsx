import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";
import { item } from "../../gear/test/gaps";
import type { SlotPair } from "../../gear/types/gear";
import type { SlotSearch } from "../hooks/useSlotSearch";
import type { UniqueMode } from "../types/trade";
import { SlotSearchForm } from "./SlotSearchForm";

const search: SlotSearch = {
  fields: { league: "Standard", max: "", currency: "exalted", sellers: "instant_buyout", keepMoveSpeed: true, base: "similar", uniqueMode: "copies" },
  set: { league: () => undefined, max: () => undefined, currency: () => undefined, sellers: () => undefined, keepMoveSpeed: () => undefined, base: () => undefined, uniqueMode: () => undefined },
  form: {} as SlotSearch["form"],
  mustHave: ["# to Spirit"],
  setMustHave: () => undefined,
};

function form(slot: string, unique = false, uniqueMode: UniqueMode = "copies"): string {
  const target = item("Yoke of Suffering", { rarity: unique ? "UNIQUE" : "RARE" });
  const pair: SlotPair = { slot, target_slot: slot, yours: null, target, placement: "scored" };
  return renderToStaticMarkup(
    <SlotSearchForm leagues={[]} pair={pair} search={{ ...search, fields: { ...search.fields, uniqueMode } }} isPending={false} onSearch={() => undefined} />,
  );
}

describe("SlotSearchForm", () => {
  it("a unique target in Copies shows 'Copies of Yoke of Suffering' and 'Rares instead' and no Bases", () => {
    const html = form("Amulet", true);

    expect([html.includes("Copies of Yoke of Suffering"), html.includes("Rares instead"), html.includes("Bases")]).toEqual([true, true, false]);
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

  it("a rare target shows Bases and no 'Rares instead' choice", () => {
    const html = form("Amulet");

    expect([html.includes("Bases"), html.includes("Rares instead")]).toEqual([true, false]);
  });

  it("the movement speed choice shows for Boots", () => {
    expect(form("Boots")).toContain("Movement speed");
  });

  it("the movement speed choice does not show for Gloves", () => {
    expect(form("Gloves")).not.toContain("Movement speed");
  });
});
