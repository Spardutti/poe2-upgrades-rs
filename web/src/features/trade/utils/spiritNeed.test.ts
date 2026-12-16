import { expect, it } from "vitest";
import { spiritNeedText } from "./spiritNeed";

const amulet = { slot: "Amulet", added: 49, myCode: "my-code" };

it("gap 0 reads 'You have enough spirit.'", () => {
  expect(spiritNeedText(0, null)).toBe("You have enough spirit.");
});

it("gap 60 with no pick reads 'You need 60 more spirit.'", () => {
  expect(spiritNeedText(60, null)).toBe("You need 60 more spirit.");
});

it("gap 60 with a +49 Amulet pick leaves 11", () => {
  expect(spiritNeedText(60, amulet)).toBe("You need 60 more spirit, 11 after the +49 from the Amulet you picked.");
});

it("gap 30 with a +49 Amulet pick leaves 0", () => {
  expect(spiritNeedText(30, amulet)).toBe("You need 30 more spirit, 0 after the +49 from the Amulet you picked.");
});
