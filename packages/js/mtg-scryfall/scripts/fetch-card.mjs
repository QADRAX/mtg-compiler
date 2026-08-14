#!/usr/bin/env node
/**
 * Fetch one card from Scryfall → fixtures/cards/<slug>/oracle.json (+ stub meta).
 *
 * Usage: node bin/fetch-card.mjs "Shock"
 *        node bin/fetch-card.mjs <scryfall-uuid>
 */

import { mkdir, writeFile, access, constants as fsConstants } from "node:fs/promises";
import { join } from "node:path";

import {
  fetchJson,
  fixturesCardsDir,
  scryfallToOracle,
  slugify,
} from "../lib/paths.mjs";

const query = process.argv[2];
if (!query) {
  console.error('Usage: fetch-card.mjs "<exact name>" | <scryfall-id>');
  process.exit(2);
}

const looksUuid =
  query.length === 36 && (query.match(/-/g) || []).length === 4;
const url = looksUuid
  ? `https://api.scryfall.com/cards/${query}`
  : `https://api.scryfall.com/cards/named?exact=${encodeURIComponent(query)}`;

const card = await fetchJson(url);
const oracle = scryfallToOracle(card);
const slug = slugify(oracle.name);
const dir = join(fixturesCardsDir(), slug);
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
  };
  await writeFile(metaPath, JSON.stringify(meta, null, 2) + "\n", "utf8");
  console.error(`wrote ${metaPath}`);
}
