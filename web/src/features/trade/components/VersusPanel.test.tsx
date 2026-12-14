import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";
import { item } from "../../gear/test/gaps";
import { VersusPanel } from "./VersusPanel";

test("both items' mods show, and only the shared life mod is highlighted on each side", () => {
  const yours = item("Beast Choker", { explicits: ["+40 to maximum Life", "35% increased Spell Damage"] });
  const target = item("Plague Idol", { explicits: ["+92 to maximum Life", "+20% to Fire Resistance"] });

  const html = renderToStaticMarkup(<VersusPanel pair={{ slot: "Amulet", target_slot: "Amulet", yours, target, placement: "scored" }} />);

  expect(html.match(/<li class="match"[^>]*>[^<]*<\/li>/g)).toEqual([
    '<li class="match" title="Both items roll this">+40 to maximum Life</li>',
    '<li class="match" title="Both items roll this">+92 to maximum Life</li>',
  ]);
  expect(html).toContain("<li>35% increased Spell Damage</li>");
});
