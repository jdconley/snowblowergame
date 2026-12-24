// Writes the config the deploy job gives wrangler: crates/server/wrangler.jsonc, minus the build command,
// pointed at files an earlier job built. The deploy job holds the Cloudflare token, so nothing here may
// make wrangler run or bundle the repo's own code.
//
//   node .github/deploy/config.mjs DIR    reads DIR/built/{worker,public}, writes DIR/wrangler.json
import { lstatSync, readdirSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { experimental_readRawConfig as readRawConfig } from "wrangler";

// A setting that isn't listed fails the build. Before adding one, make sure it can't have wrangler run a command,
// build a container or read files outside DIR.
const allowed = new Set([
  "$schema", "name", "main", "build", "compatibility_date", "compatibility_flags", "workers_dev", "preview_urls",
  "routes", "assets", "durable_objects", "migrations", "ratelimits", "observability",
]);

const dir = resolve(process.argv[2]);

// The built files come from a job that ran the repo's code. A link could point at anything on this machine.
for (const entry of readdirSync(join(dir, "built"), { recursive: true })) {
  const path = join(dir, "built", entry);
  const stat = lstatSync(path);
  if (!stat.isFile() && !stat.isDirectory()) throw new Error(`${path} is not a plain file`);
}

const source = fileURLToPath(new URL("../../crates/server/wrangler.jsonc", import.meta.url));
const { rawConfig } = readRawConfig({ config: source });
const unknown = Object.keys(rawConfig).filter((key) => !allowed.has(key));
if (unknown.length) throw new Error(`crates/server/wrangler.jsonc sets ${unknown.join(", ")}: see "allowed" in .github/deploy/config.mjs`);

const config = {
  ...rawConfig,
  $schema: undefined,
  build: undefined,
  main: "built/worker/index.js",
  no_bundle: true,
  assets: { ...rawConfig.assets, directory: "built/public" },
};
writeFileSync(join(dir, "wrangler.json"), JSON.stringify(config, null, 2) + "\n");
