import { describe, expect, it } from "vitest";
import { isTenseNumber } from "./words";

describe("isTenseNumber", () => {
  it("knows the numbers that stand for tense, voice and mood", () => {
    for (const n of ["G5625", "G5627", "G05719", "G5942", "H8675", "H08804", "H8853"]) {
      expect(isTenseNumber(n), n).toBe(true);
    }
  });

  it("keeps words, and the numbers some texts add for more words, prefixes and punctuation", () => {
    for (const n of ["G1", "G5624", "G5943", "G6001", "H8674", "H8854", "H9001", "H9009", "odd"]) {
      expect(isTenseNumber(n), n).toBe(false);
    }
  });
});
