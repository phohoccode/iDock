export function formatBytes(bytes: number): string {
  if (!Number.isFinite(bytes) || bytes <= 0) return "0 B";
  const units = ["B", "KB", "MB", "GB", "TB"];
  let val = bytes;
  let idx = 0;
  while (val >= 1024 && idx < units.length - 1) {
    val /= 1024;
    idx += 1;
  }
  return idx === 0 ? `${Math.round(val)} B` : `${val.toFixed(val >= 100 ? 0 : 1)} ${units[idx]}`;
}

export function basenameOf(path: string): string {
  const parts = path.replace(/\\/g, "/").split("/");
  return parts[parts.length - 1] || path;
}

export function isPhotoLike(name: string): boolean {
  const lower = name.toLowerCase();
  return (
    lower.endsWith(".jpg") ||
    lower.endsWith(".jpeg") ||
    lower.endsWith(".png") ||
    lower.endsWith(".webp") ||
    lower.endsWith(".heic")
  );
}

/**
 * Strips redundant `iDock — ` / `iDock · ` prefixes and verbose parenthetical suffixes from
 * mirror window titles so Dynamic Island & session pills always stay concise and crisp.
 */
export function formatSessionLabel(title: string, isAirplay = false): string {
  if (isAirplay) return "AirPlay";
  let cleaned = title
    .replace(/^iDock\s*[—–\-·:]\s*/i, "")
    .replace(/\s*\[[^\]]*\]\s*$/g, "")
    .replace(/\s*\([^)]*\)\s*$/g, "")
    .trim();
  if (/^airplay\b/i.test(cleaned)) return "AirPlay";
  if (!cleaned) cleaned = title.trim() || "iDock";
  return cleaned;
}
