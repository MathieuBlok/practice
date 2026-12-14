// Builds the aim trainer (crates/aim-trainer) and copies it to the place where Tauri expects bundled programs:
// src-tauri/binaries/aim-trainer-<target triple>.exe. Run by `npm run dev`, `npm run build` and the release workflow.
import { execSync } from "node:child_process";
import { copyFileSync, existsSync, mkdirSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const desktop = join(here, "..");
const crates = join(desktop, "..", "crates");

const hostLine = execSync("rustc -vV", { encoding: "utf8" })
  .split("\n")
  .find((line) => line.startsWith("host:"));
const host = hostLine.split(":")[1].trim();

console.log(`Building the aim trainer for ${host} ...`);
execSync("cargo build --release -p aim-trainer", { cwd: crates, stdio: "inherit" });

const ext = host.includes("windows") ? ".exe" : "";
const built = join(crates, "target", "release", `aim-trainer${ext}`);
if (!existsSync(built)) {
  throw new Error(`Build output not found: ${built}`);
}
const outDir = join(desktop, "src-tauri", "binaries");
mkdirSync(outDir, { recursive: true });
copyFileSync(built, join(outDir, `aim-trainer-${host}${ext}`));
console.log("Aim trainer ready for bundling.");
