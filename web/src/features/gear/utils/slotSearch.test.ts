import { describe, expect, it } from "vitest";
import { gain, slotGap } from "../test/gaps";
import { matchesSlot } from "./slotSearch";

const boots = slotGap("Boots", gain(0, 9));

describe("matchesSlot", () => {
  it.each([
    { query: "boo", matches: true, desc: "the slot name" },
    { query: "your BOOTS", matches: true, desc: "the item name, any case" },
    { query: "studded", matches: true, desc: "the base" },
    { query: "  sandals ", matches: true, desc: "the base with spaces around" },
    { query: "helmet", matches: false, desc: "another slot" },
    { query: "", matches: true, desc: "an empty search" },
  ])("'$query' against Boots ($desc) is $matches", ({ query, matches }) => {
    expect(matchesSlot(boots, query)).toBe(matches);
  });

  it("an empty slot matches only on its slot name", () => {
    const empty = { ...boots, pair: { ...boots.pair, yours: null } };

    expect([matchesSlot(empty, "boots"), matchesSlot(empty, "studded")]).toEqual([true, false]);
  });
});
