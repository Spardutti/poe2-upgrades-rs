import { expect, test } from "vitest";
import { mustHaveMatches } from "./mustHaveMatch";

const OPTIONS = ["# to maximum Life", "# to Spirit", "Gain #% of Damage as Extra Fire Damage"];

function mods(count: number): string[] {
  return Array.from({ length: count }, (_, i) => `# to mod ${i}`);
}

test("'spir' matches '# to Spirit'", () => {
  expect(mustHaveMatches(OPTIONS, [], "spir")).toEqual(["# to Spirit"]);
});

test("'  ' matches nothing", () => {
  expect(mustHaveMatches(OPTIONS, [], "  ")).toEqual([]);
});

test("'to' leaves out the already chosen '# to Spirit'", () => {
  expect(mustHaveMatches(OPTIONS, ["# to Spirit"], "to")).toEqual(["# to maximum Life"]);
});

test("'#' over exactly 8 options shows all 8", () => {
  expect(mustHaveMatches(mods(8), [], "#")).toEqual(mods(8));
});

test("'#' over 9 options shows the first 8", () => {
  expect(mustHaveMatches(mods(9), [], "#")).toEqual(mods(8));
});
