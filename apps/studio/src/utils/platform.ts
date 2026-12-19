/** 宿主操作系统探测（用于快捷键文案、示例路径与应用标识占位符）。 */

function detectPlatformString(): string {
  if (typeof navigator === "undefined") return "";
  return navigator.platform || navigator.userAgent || "";
}

const platformText = detectPlatformString();

export const isMacPlatform = /mac/i.test(platformText);
export const isWindowsPlatform = /win/i.test(platformText);
export const isLinuxPlatform = !isMacPlatform && !isWindowsPlatform;
