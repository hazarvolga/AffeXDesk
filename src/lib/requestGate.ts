/**
 * Keeps overlapping async refreshes from racing. A poll is skipped while a request is in flight;
 * an explicit refresh may supersede it, and only the newest request's result is applied.
 */
export interface RequestGate {
  start(options?: { force?: boolean }): number | null;
  isCurrent(ticket: number): boolean;
  finish(ticket: number): void;
}

export function createRequestGate(): RequestGate {
  let latest = 0;
  let inFlight = false;
  return {
    start(options) {
      if (inFlight && !options?.force) {
        return null;
      }
      latest += 1;
      inFlight = true;
      return latest;
    },
    isCurrent(ticket) {
      return ticket === latest;
    },
    finish(ticket) {
      if (ticket === latest) {
        inFlight = false;
      }
    },
  };
}
