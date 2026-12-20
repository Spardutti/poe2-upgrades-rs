import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";
import { RateLimitWait } from "./RateLimitWait";

test("24 s to wait shows the countdown and a disabled button", () => {
  const html = renderToStaticMarkup(<RateLimitWait seconds={24} onRetry={() => undefined} />);

  expect([html.includes("You can search again in 24 s."), html.includes('disabled=""')]).toEqual([true, true]);
});

test("0 s to wait enables the button", () => {
  const html = renderToStaticMarkup(<RateLimitWait seconds={0} onRetry={() => undefined} />);

  expect([html.includes("You can search again now."), html.includes('disabled=""')]).toEqual([true, false]);
});
