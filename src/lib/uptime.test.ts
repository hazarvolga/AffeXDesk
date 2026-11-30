import { describe, expect, it } from "vitest";
import { uptimeFor } from "./uptime";
import type { UptimeResult } from "./api";

const result = (url: string): UptimeResult => ({
  project_path: "/work/site",
  url,
  status_code: 200,
  latency_ms: 40,
  state: "online",
});

describe("uptimeFor", () => {
  it("finds the result by project path, which is how results are stored", () => {
    const map = { "/work/site": result("https://example.com") };
    const found = uptimeFor(map, {
      path: "/work/site",
      live_url: "https://example.com",
    });
    expect(found?.state).toBe("online");
  });

  it("hides a result that was measured for a different URL", () => {
    const map = { "/work/site": result("https://old.example.com") };
    expect(
      uptimeFor(map, { path: "/work/site", live_url: "https://new.example.com" }),
    ).toBeUndefined();
  });

  it("returns nothing when the project has no live URL", () => {
    const map = { "/work/site": result("https://example.com") };
    expect(uptimeFor(map, { path: "/work/site", live_url: null })).toBeUndefined();
  });
});
