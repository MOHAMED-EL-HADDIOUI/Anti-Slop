import { expect, test } from "vitest";
import { synthLabel } from "../lib/api";

test("synthLabel thresholds", () => {
  expect(synthLabel(0.1)).toBe("Low");
  expect(synthLabel(0.5)).toBe("Uncertain");
  expect(synthLabel(0.8)).toBe("Elevated");
});
