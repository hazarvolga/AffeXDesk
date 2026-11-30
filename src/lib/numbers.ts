/** Parses a form value into a whole number inside [min, max]; `fallback` when it is not a number. */
export function clampInt(
  value: string | number,
  min: number,
  max: number,
  fallback: number,
): number {
  const parsed = typeof value === "number" ? value : Number.parseFloat(value);
  if (!Number.isFinite(parsed)) {
    return fallback;
  }
  return Math.max(min, Math.min(max, Math.round(parsed)));
}
