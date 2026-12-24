import { expect, test } from "vitest";
import { formatGameTime } from "./format-game-time";

test.each([
  [0, "0:00"],
  [5, "0:05"],
  [59.99, "0:59"],
  [60, "1:00"],
  [754, "12:34"],
  [3662, "61:02"],
  [-3, "0:00"],
])("formats %s seconds as %s", (seconds, expected) => {
  expect(formatGameTime(seconds)).toBe(expected);
});
