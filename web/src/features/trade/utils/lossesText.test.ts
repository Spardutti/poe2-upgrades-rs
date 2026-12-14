import { expect, test } from "vitest";
import { formatLosses } from "./lossesText";

test("fire res -30 reads \"You'd lose Fire res -30%. Cover these elsewhere first.\"", () => {
  const losses = [{ stat: "FireRes" as const, before: 75, after: 45, change: -30 }];

  expect(formatLosses(losses)).toBe("You'd lose Fire res -30%. Cover these elsewhere first.");
});

test("life -45 then cold res -10 reads \"You'd lose Life -45, Cold res -10%. Cover these elsewhere first.\"", () => {
  const losses = [
    { stat: "Life" as const, before: 600, after: 555, change: -45 },
    { stat: "ColdRes" as const, before: 50, after: 40, change: -10 },
  ];

  expect(formatLosses(losses)).toBe("You'd lose Life -45, Cold res -10%. Cover these elsewhere first.");
});
