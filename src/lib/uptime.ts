import type { UptimeResult } from "./api";

interface UptimeSubject {
  path: string;
  live_url?: string | null;
}

/**
 * Results are stored by project path. A result only counts while the project's live URL is still
 * the URL it was measured for; after the URL is edited the old state would otherwise be shown.
 */
export function uptimeFor(
  map: Record<string, UptimeResult>,
  project: UptimeSubject,
): UptimeResult | undefined {
  const url = project.live_url?.trim();
  if (!url) {
    return undefined;
  }
  const found = map[project.path];
  return found && found.url.trim() === url ? found : undefined;
}
