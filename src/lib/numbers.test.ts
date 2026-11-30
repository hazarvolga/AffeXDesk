import { describe, expect, it } from "vitest";
import { clampInt } from "./numbers";

describe("clampInt", () => {
  it("rounds fractions and keeps the value inside the range", () => {
    expect(clampInt("12.6", 0, 100, 0)).toBe(13);
    expect(clampInt(150, 0, 100, 0)).toBe(100);
    expect(clampInt(-4, 0, 100, 0)).toBe(0);
  });

  it("falls back for empty or non-numeric input", () => {
    expect(clampInt("", 1, 20, 6)).toBe(6);
    expect(clampInt("abc", 1, 20, 6)).toBe(6);
    expect(clampInt(Number.NaN, 1, 20, 6)).toBe(6);
    expect(clampInt(Number.POSITIVE_INFINITY, 1, 20, 6)).toBe(6);
  });
});
