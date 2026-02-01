import { describe, it, expect } from "vitest";
import { cn, formatDate, truncate, generateId } from "../lib/utils";

describe("cn (classnames utility)", () => {
  it("should merge class names", () => {
    expect(cn("class1", "class2")).toBe("class1 class2");
  });

  it("should handle conditional classes", () => {
    expect(cn("base", false && "hidden", true && "visible")).toBe("base visible");
  });

  it("should merge Tailwind classes correctly", () => {
    expect(cn("px-2 py-1", "px-4")).toBe("py-1 px-4");
  });

  it("should handle undefined and null", () => {
    expect(cn("base", undefined, null)).toBe("base");
  });

  it("should handle arrays", () => {
    expect(cn(["class1", "class2"])).toBe("class1 class2");
  });
});

describe("formatDate", () => {
  it("should format today's date as time", () => {
    const now = Math.floor(Date.now() / 1000);
    const result = formatDate(now);
    
    // Should be in time format (e.g., "10:30 AM")
    expect(result).toMatch(/\d{1,2}:\d{2}/);
  });

  it("should format yesterday as 'Yesterday'", () => {
    const yesterday = Math.floor(Date.now() / 1000) - 86400;
    const result = formatDate(yesterday);
    
    expect(result).toBe("Yesterday");
  });

  it("should format recent dates as weekday", () => {
    const threeDaysAgo = Math.floor(Date.now() / 1000) - 86400 * 3;
    const result = formatDate(threeDaysAgo);
    
    // Should be a weekday abbreviation
    expect(result).toMatch(/^(Mon|Tue|Wed|Thu|Fri|Sat|Sun)$/);
  });

  it("should format older dates with month and day", () => {
    const twoWeeksAgo = Math.floor(Date.now() / 1000) - 86400 * 14;
    const result = formatDate(twoWeeksAgo);
    
    // Should be in "Jan 15" format
    expect(result).toMatch(/^[A-Z][a-z]{2} \d{1,2}$/);
  });
});

describe("truncate", () => {
  it("should return string unchanged if shorter than max", () => {
    expect(truncate("Hello", 10)).toBe("Hello");
  });

  it("should truncate and add ellipsis if longer than max", () => {
    expect(truncate("Hello World!", 8)).toBe("Hello...");
  });

  it("should handle exact length", () => {
    expect(truncate("Hello", 5)).toBe("Hello");
  });

  it("should handle empty string", () => {
    expect(truncate("", 10)).toBe("");
  });

  it("should handle max length of 3 or less", () => {
    const result = truncate("Hello", 3);
    expect(result).toBe("...");
  });
});

describe("generateId", () => {
  it("should generate non-empty string", () => {
    const id = generateId();
    expect(id).toBeDefined();
    expect(id.length).toBeGreaterThan(0);
  });

  it("should generate unique ids", () => {
    const ids = new Set();
    for (let i = 0; i < 100; i++) {
      ids.add(generateId());
    }
    expect(ids.size).toBe(100);
  });

  it("should generate alphanumeric strings", () => {
    const id = generateId();
    expect(id).toMatch(/^[a-z0-9]+$/);
  });
});
