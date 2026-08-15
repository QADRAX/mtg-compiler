#!/usr/bin/env node
/**
 * Fetch one card from Scryfall → fixtures/cards/core|sets/<code>/<slug>/oracle.json (+ stub meta).
 *
 * Usage: node scripts/fetch-card.mjs "Shock"
 *        node scripts/fetch-card.mjs "Alien Invasion" --set msh
 *        node scripts/fetch-card.mjs <scryfall-uuid>
 */

import { mkdir, writeFile, access, constants as fsConstants } from "node:fs/promises";
import { join } from "node:path";

import {
  fetchJson,
  fixturesCardsDir,
  scryfallToOracle,
  slugify,
} from "../lib/paths.mjs";

function parseArgs(argv) {
  /** @type {{ query: string|null, set: string|null }} */
  const opts = { query: null, set: null };
  for (let i = 0; i < argv.length; i++) {
    const a = argv[i];
    if (a === "--set") opts.set = argv[++i]?.toLowerCase() ?? null;
    else if (!opts.query) opts.query = a;
  }
  return opts;
}

const opts = parseArgs(process.argv.slice(2));
if (!opts.query) {
  console.error(
    'Usage: fetch-card.mjs "<exact name>" | <scryfall-id> [--set msh]',
  );
  process.exit(2);
}

const query = opts.query;
const setCode = opts.set;

const looksUuid =
  query.length === 36 && (query.match(/-/g) || []).length === 4;
const url = looksUuid
  ? `https://api.scryfall.com/cards/${query}`
  : `https://api.scryfall.com/cards/named?exact=${encodeURIComponent(query)}`;

const card = await fetchJson(url);
const oracle = scryfallToOracle(card);
const slug = slugify(oracle.name);
const base = fixturesCardsDir();
const dir = setCode
  ? join(base, "sets", setCode, slug)
  : join(base, "core", slug);
await mkdir(dir, { recursive: true });

const oraclePath = join(dir, "oracle.json");
await writeFile(oraclePath, JSON.stringify(oracle, null, 2) + "\n", "utf8");
console.error(`wrote ${oraclePath}`);

const metaPath = join(dir, "meta.json");
let metaExists = true;
try {
  await access(metaPath, fsConstants.F_OK);
} catch {
  metaExists = false;
}
if (!metaExists) {
  const meta = {
    id: slug,
    harnessFor: [],
    patterns: [],
    scryfallId: card.id ?? null,
    scryfallUri: card.scryfall_uri ?? null,
    crRefs: [],
    notes:
      "Fetched from Scryfall; set harnessFor/patterns/compileGolden when ready.",
    roundTrip: "pending",
    compileGolden: false,
    ...(setCode ? { setCode } : {}),
  };
  await writeFile(metaPath, JSON.stringify(meta, null, 2) + "\n", "utf8");
  console.error(`wrote ${metaPath}`);
}
