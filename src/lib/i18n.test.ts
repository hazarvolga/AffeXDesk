import { describe, expect, it } from "vitest";
import { DICTIONARY } from "./i18n";

describe("i18n dictionary", () => {
  it("has the same keys in English and Turkish", () => {
    const en = Object.keys(DICTIONARY.en).sort();
    const tr = Object.keys(DICTIONARY.tr).sort();
    expect(tr.filter((key) => !en.includes(key))).toEqual([]);
    expect(en.filter((key) => !tr.includes(key))).toEqual([]);
  });

  it("has no empty translations", () => {
    for (const lang of ["en", "tr"] as const) {
      const empty = Object.entries(DICTIONARY[lang])
        .filter(([, value]) => value.trim() === "")
        .map(([key]) => key);
      expect(empty, `${lang} has empty values`).toEqual([]);
    }
  });
});
