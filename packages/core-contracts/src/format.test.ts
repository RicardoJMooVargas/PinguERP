import { describe, expect, it } from "vitest";
import {
  bpsToInputString,
  formatMoney,
  formatPercent,
  formatQty,
  parseBps,
  parseScaled,
  scaledToInputString,
} from "./format";

describe("format and string parsing", () => {
  it("parses scaled values using pure string manipulation", () => {
    expect(parseScaled("299")).toBe(2990000);
    expect(parseScaled("0.299")).toBe(2990);
    expect(parseScaled("1,234.5")).toBe(12345000);
    expect(parseScaled("$1,234.5678")).toBe(12345678);
    expect(parseScaled("0.12345")).toBe(1235);
    expect(parseScaled("-12.5")).toBe(-125000);
    expect(parseScaled("")).toBe(0);
  });

  it("parses bps values accurately", () => {
    expect(parseBps("16")).toBe(1600);
    expect(parseBps("100")).toBe(10000);
    expect(parseBps("5.5%")).toBe(550);
    expect(parseBps("12.345")).toBe(1235);
    expect(parseBps("")).toBe(0);
  });

  it("formats money, quantities and percentages", () => {
    expect(formatMoney(1850000)).toContain("185.00");
    expect(formatQty(10000)).toBe("1");
    expect(formatQty(855000)).toBe("85.5");
    expect(formatQty(2990)).toBe("0.299");
    expect(formatPercent(1600)).toBe("16%");
    expect(formatPercent(550)).toBe("5.5%");
    expect(scaledToInputString(2990000)).toBe("299.00");
    expect(bpsToInputString(10000)).toBe("100");
  });
});
