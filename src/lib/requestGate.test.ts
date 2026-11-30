import { describe, expect, it } from "vitest";
import { createRequestGate } from "./requestGate";

describe("createRequestGate", () => {
  it("skips a poll while a request is still in flight", () => {
    const gate = createRequestGate();
    const first = gate.start();
    expect(first).not.toBeNull();
    expect(gate.start()).toBeNull();
    gate.finish(first as number);
    expect(gate.start()).not.toBeNull();
  });

  it("lets an explicit refresh supersede an in-flight request and drops the old result", () => {
    const gate = createRequestGate();
    const slow = gate.start() as number;
    const fresh = gate.start({ force: true }) as number;
    expect(gate.isCurrent(slow)).toBe(false);
    expect(gate.isCurrent(fresh)).toBe(true);
    // The superseded request finishing late must not reopen the gate for polling.
    gate.finish(slow);
    expect(gate.start()).toBeNull();
    gate.finish(fresh);
    expect(gate.start()).not.toBeNull();
  });
});
