import { expect, test } from "vitest";
import type { ScoredListing } from "../types/trade";
import { listingMatches } from "./listingFilter";

const havoc = {
  listing: { name: "Havoc Trail", base: "Lattice Sandals", seller: "Mirage#4471", implicits: [], explicits: ["+36% to Lightning Resistance"] },
} as unknown as ScoredListing;

test.each([
  { query: "havoc", matches: true, desc: "the name" },
  { query: "LATTICE", matches: true, desc: "the base, any case" },
  { query: "mirage", matches: true, desc: "the seller" },
  { query: " lightning ", matches: true, desc: "a mod, with spaces around" },
  { query: "cold", matches: false, desc: "a mod it does not have" },
  { query: "", matches: true, desc: "an empty filter" },
])("'$query' against Havoc Trail ($desc) is $matches", ({ query, matches }) => {
  expect(listingMatches(havoc, query)).toBe(matches);
});
