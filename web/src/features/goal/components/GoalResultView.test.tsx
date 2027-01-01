import { renderToStaticMarkup } from "react-dom/server";
import { expect, it } from "vitest";
import { goalSet } from "../test/goalSets";
import type { GoalReply, GoalResult } from "../types/goal";
import { GoalResultView } from "./GoalResultView";

function view(result: GoalResult): string {
  const html = renderToStaticMarkup(<GoalResultView result={result} template="#% increased Rarity of Items found" isPending={false} progress={null} onRetry={() => undefined} />);
  return html.replace(/<[^>]+>/g, "");
}

function done(reply: GoalReply): string {
  return view({ kind: "done", reply });
}

it("R10 a goal out of reach says the most these slots reach", () => {
  expect(done({ kind: "out_of_reach", most: 180 })).toBe(
    "Out of reachWith these slots you reach 180% increased Rarity of Items found at most. Tick more slots or lower the total.",
  );
});

it("R10 a reply with no sets says which limits broke them", () => {
  expect(done({ kind: "found", sets: [], currency: "divine", wait_secs: null })).toBe(
    "No set worksThe listings found reach your total, but none of their sets keeps your resistances at 75%, your spirit and your max spend. Tick more slots, lower the total or raise the max spend.",
  );
});

it("R11 a search the site cut short says better sets may exist", () => {
  expect(done({ kind: "found", sets: [goalSet()], currency: "divine", wait_secs: 60 })).toContain("The trade site cut this search short, so better sets may exist. You can search again in 60 s.");
});

it("R3 two sets come as Set 1 and Set 2", () => {
  const second = goalSet({ items: [] });

  expect(done({ kind: "found", sets: [goalSet(), second], currency: "divine", wait_secs: null })).toMatch(/^Set 1.*Set 2/);
});

it("a rate limit before any result says when to search again", () => {
  expect(view({ kind: "failed", message: "the trade site asks us to wait 60 s" })).toContain("You can search again in 60 s.");
});

it("another failure shows its message", () => {
  expect(view({ kind: "failed", message: "your build: broken" })).toBe("The search did not finishyour build: broken");
});
