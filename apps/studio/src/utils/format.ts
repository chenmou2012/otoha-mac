/** 字节数与包体积统一格式化工具。 */

export function formatBytes(bytes: number): string {
  if (!Number.isFinite(bytes) || bytes <= 0) return "0 B";
  if (bytes >= 1024 * 1024) return `${(bytes / (1024 * 1024)).toFixed(2)} MiB`;
  if (bytes >= 1024) return `${(bytes / 1024).toFixed(1)} KiB`;
  return `${Math.round(bytes)} B`;
}

export function formatMiB(bytes: number, digits = 1): string {
  if (!Number.isFinite(bytes) || bytes <= 0) return `${(0).toFixed(digits)} MiB`;
  return `${(bytes / (1024 * 1024)).toFixed(digits)} MiB`;
}
