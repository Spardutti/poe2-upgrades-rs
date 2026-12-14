import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";
import { item } from "../../gear/test/gaps";
import type { SlotPair } from "../../gear/types/gear";
import type { SlotSearch } from "../hooks/useSlotSearch";
import { SlotSearchForm } from "./SlotSearchForm";

const search: SlotSearch = {
  fields: { league: "Standard", max: "", currency: "exalted", sellers: "instant_buyout", keepMoveSpeed: true, base: "similar" },
  set: { league: () => undefined, max: () => undefined, currency: () => undefined, sellers: () => undefined, keepMoveSpeed: () => undefined, base: () => undefined },
  form: {} as SlotSearch["form"],
};

function form(slot: string, unique = false): string {
  const target = item("Yoke of Suffering", { rarity: unique ? "UNIQUE" : "RARE" });
  const pair: SlotPair = { slot, target_slot: slot, yours: null, target, placement: "scored" };
  return renderToStaticMarkup(
    <SlotSearchForm leagues={[]} pair={pair} search={search} isPending={false} onSearch={() => undefined} />,
  );
}

describe("SlotSearchForm", () => {
  it("a unique target shows 'Searches copies of Yoke of Suffering only' in place of Bases", () => {
    const html = form("Amulet", true);

    expect([html.includes("Searches copies of Yoke of Suffering only"), html.includes("Bases")]).toEqual([true, false]);
  });

  it("the movement speed choice shows for Boots", () => {
    expect(form("Boots")).toContain("Movement speed");
  });

  it("the movement speed choice does not show for Gloves", () => {
    expect(form("Gloves")).not.toContain("Movement speed");
  });
});
