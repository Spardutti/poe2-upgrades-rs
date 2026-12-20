import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";
import type { ScoredListing } from "../../trade/types/trade";
import { characterStats } from "../test/gaps";
import { StatsPanel } from "./StatsPanel";

const text = (html: string): string => html.replace(/<[^>]+>/g, " ").replace(/\s+/g, " ");

function panel(preview: ScoredListing | null): string {
  const stats = characterStats({ spirit: 100, spirit_unreserved: -10, evasion: 1850 });
  return text(renderToStaticMarkup(<StatsPanel state={{ kind: "done", slots: [], stats }} preview={preview} onClearPreview={() => undefined} />));
}

const amulet = { listing: { name: "Rune Heart" }, totals: [{ stat: "Spirit", before: 100, after: 130, change: 30 }] } as unknown as ScoredListing;

describe("StatsPanel", () => {
  it("a listing adding 30 spirit to a build 10 short shows 20 free", () => {
    expect(panel(amulet)).toContain("Spirit 130 (20 free)");
  });

  it("movement speed keeps its decimal: 6.7%", () => {
    const stats = characterStats({ movement_speed: 6.7 });
    const html = text(renderToStaticMarkup(<StatsPanel state={{ kind: "done", slots: [], stats }} preview={null} onClearPreview={() => undefined} />));

    expect(html).toContain("Movement speed 6.7%");
  });

  it("with a listing, evasion is not shown, because listings are not scored for it", () => {
    expect([panel(null).includes("Evasion 1,850"), panel(amulet).includes("Evasion")]).toEqual([true, false]);
  });
});
