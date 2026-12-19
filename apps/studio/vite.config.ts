import { execFileSync } from "node:child_process";
import fs from "node:fs";
import path from "node:path";
import { defineConfig } from "vite";
import vue from "@vitejs/plugin-vue";
import tailwindcss from "@tailwindcss/vite";

const pkg = JSON.parse(
  fs.readFileSync(path.resolve(__dirname, "package.json"), "utf8"),
) as { version: string };

function resolveBuildVersion(baseVersion: string): string {
  const envCommit = (process.env.OTOHA_GIT_COMMIT ?? "").trim().toLowerCase();
  if (/^[0-9a-f]{7,40}$/.test(envCommit)) {
    const dirtyEnv = /^(1|true|yes)$/i.test((process.env.OTOHA_GIT_DIRTY ?? "").trim());
    return `${baseVersion}+g${envCommit.slice(0, 7)}${dirtyEnv ? ".dirty" : ""}`;
  }
  const repoRoot = path.resolve(__dirname, "../..");
  try {
    const sha = execFileSync("git", ["rev-parse", "--short=7", "HEAD"], {
      cwd: repoRoot,
      encoding: "utf8",
      stdio: ["ignore", "pipe", "ignore"],
    })
      .trim()
      .toLowerCase();
    if (!/^[0-9a-f]{7,40}$/.test(sha)) return baseVersion;
    const status = execFileSync("git", ["status", "--porcelain", "--untracked-files=no"], {
      cwd: repoRoot,
      encoding: "utf8",
      stdio: ["ignore", "pipe", "ignore"],
    }).trim();
    return `${baseVersion}+g${sha.slice(0, 7)}${status.length > 0 ? ".dirty" : ""}`;
  } catch {
    return baseVersion;
  }
}

export default defineConfig({
  plugins: [vue(), tailwindcss()],
  define: {
    __APP_VERSION__: JSON.stringify(resolveBuildVersion(pkg.version)),
  },
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
    watch: {
      ignored: ["**/src-tauri/**"],
    },
  },
});
