export type Platform = "macos" | "windows" | "linux" | "other";

/** Desktop platform from a user-agent string; the webview reports the host OS. */
export function detectPlatform(userAgent: string): Platform {
  const ua = userAgent.toLowerCase();
  if (ua.includes("windows")) return "windows";
  if (ua.includes("mac os x") || ua.includes("macintosh")) return "macos";
  if (ua.includes("linux") || ua.includes("x11")) return "linux";
  return "other";
}

export const currentPlatform: Platform = detectPlatform(
  typeof navigator === "undefined" ? "" : navigator.userAgent,
);

export const isMacOS = currentPlatform === "macos";
