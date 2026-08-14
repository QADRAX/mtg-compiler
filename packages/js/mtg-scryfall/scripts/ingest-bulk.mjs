#!/usr/bin/env node
/**
 * Download Scryfall bulk (default: oracle_cards) into gitignored corpora data.
 *
 * Usage: node bin/ingest-bulk.mjs [oracle_cards]
 */

import { mkdir, writeFile } from "node:fs/promises";
import { join } from "node:path";

import {
  corporaDataDir,
  downloadToFile,
  fetchJson,
  sha256File,
} from "../lib/paths.mjs";

const bulkType = process.argv[2] ?? "oracle_cards";
const index = await fetchJson("https://api.scryfall.com/bulk-data");
const entry = (index.data ?? []).find((e) => e.type === bulkType);
if (!entry?.download_uri) {
  console.error(`bulk type not found: ${bulkType}`);
  process.exit(1);
}

const dataDir = corporaDataDir();
const bulkDir = join(dataDir, "bulk");
await mkdir(bulkDir, { recursive: true });
const dest = join(bulkDir, `${bulkType}.json`);

console.error(`downloading ${bulkType} → ${dest}`);
const bytes = await downloadToFile(entry.download_uri, dest);
const hash = await sha256File(dest);

const meta = {
  bulkType,
  downloadUri: entry.download_uri,
  updatedAt: entry.updated_at ?? null,
  contentHash: `sha256:${hash}`,
  bytes,
};
const metaPath = join(dataDir, "meta.json");
await writeFile(metaPath, JSON.stringify(meta, null, 2) + "\n", "utf8");

console.error(`wrote ${dest} (${bytes} bytes, sha256:${hash})`);
console.error(`wrote ${metaPath}`);
