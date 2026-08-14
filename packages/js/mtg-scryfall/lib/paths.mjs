/**
 * Shared paths + Scryfall helpers (Node stdlib only).
 */

import { createHash } from "node:crypto";
import { createWriteStream, existsSync } from "node:fs";
import {
  access,
  constants as fsConstants,
  mkdir,
  readFile,
  writeFile,
} from "node:fs/promises";
import { dirname, join } from "node:path";
import { Readable } from "node:stream";
import { pipeline } from "node:stream/promises";
import { fileURLToPath } from "node:url";

const __dirname = dirname(fileURLToPath(import.meta.url));
const UA = "mtg-compiler-scryfall/0.1";

/** Repo root: packages/js/mtg-scryfall/lib → ../../../.. */
export function repoRoot() {
  return join(__dirname, "../../../..");
}

export function corporaDataDir() {
  return process.env.MTG_COMPILER_CORPORA
    ? process.env.MTG_COMPILER_CORPORA
    : join(repoRoot(), "fixtures/corpora/data");
}

export function fixturesCardsDir() {
  return process.env.MTG_COMPILER_FIXTURES
    ? process.env.MTG_COMPILER_FIXTURES
    : join(repoRoot(), "fixtures/cards");
}

export function reportsDir() {
  return process.env.MTG_COMPILER_REPORTS
    ? process.env.MTG_COMPILER_REPORTS
    : join(repoRoot(), "reports");
}

/**
 * Prefer built binary under packages/rs/target, else `mtg-compiler` on PATH.
 */
export function compilerBin() {
  if (process.env.MTG_COMPILER_BIN) return process.env.MTG_COMPILER_BIN;
  const root = repoRoot();
  for (const p of [
    join(root, "packages/rs/target/release/mtg-compiler.exe"),
    join(root, "packages/rs/target/release/mtg-compiler"),
    join(root, "packages/rs/target/debug/mtg-compiler.exe"),
    join(root, "packages/rs/target/debug/mtg-compiler"),
  ]) {
    if (existsSync(p)) return p;
  }
  return "mtg-compiler";
}

/**
 * @param {string} url
 */
export async function fetchJson(url) {
  const res = await fetch(url, {
    headers: { "User-Agent": UA, Accept: "application/json" },
  });
  if (!res.ok) {
    const body = await res.text();
    throw new Error(`GET ${url} → ${res.status}: ${body.slice(0, 200)}`);
  }
  return res.json();
}

/**
 * @param {string} url
 * @param {string} destPath
 */
export async function downloadToFile(url, destPath) {
  await mkdir(dirname(destPath), { recursive: true });
  const res = await fetch(url, {
    headers: { "User-Agent": UA },
    redirect: "follow",
  });
  if (!res.ok || !res.body) {
    throw new Error(`download ${url} → ${res.status}`);
  }
  const file = createWriteStream(destPath);
  await pipeline(Readable.fromWeb(res.body), file);
  const buf = await readFile(destPath);
  return buf.length;
}

/**
 * @param {string} filePath
 */
export async function sha256File(filePath) {
  const buf = await readFile(filePath);
  return createHash("sha256").update(buf).digest("hex");
}

/**
 * @param {string} query
 * @param {{ unique?: string }} [opts]
 */
export async function searchAllCards(query, opts = {}) {
  const unique = opts.unique ?? "cards";
  let url = `https://api.scryfall.com/cards/search?q=${encodeURIComponent(query)}&unique=${unique}`;
  /** @type {object[]} */
  const out = [];
  while (url) {
    const page = await fetchJson(url);
    if (Array.isArray(page.data)) out.push(...page.data);
    if (!page.has_more) break;
    url = page.next_page;
    await sleep(100);
  }
  return out;
}

/** @param {number} ms */
export function sleep(ms) {
  return new Promise((r) => setTimeout(r, ms));
}

/** @param {string} name */
export function slugify(name) {
  return name
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, "-")
    .replace(/^-+|-+$/g, "");
}

/**
 * Map Scryfall card JSON → CardOracle shape.
 * @param {object} card
 */
export function scryfallToOracle(card) {
  const facesRaw = card.card_faces;
  const faces =
    Array.isArray(facesRaw) && facesRaw.length >= 2
      ? facesRaw.map((f) => ({
          name: f.name ?? "",
          manaCost: f.mana_cost ?? null,
          typeLine: f.type_line ?? null,
          oracleText: f.oracle_text ?? null,
          colors: f.colors ?? null,
          power: f.power ?? null,
          toughness: f.toughness ?? null,
          loyalty: f.loyalty ?? null,
          defense: null,
          keywords: [],
        }))
      : null;

  const multiface = faces != null;
  return {
    oracleKey: card.name,
    name: card.name,
    manaCost: card.mana_cost ?? null,
    cmc: card.cmc ?? null,
    typeLine: card.type_line ?? null,
    oracleText: multiface ? null : (card.oracle_text ?? null),
    colors: card.colors ?? null,
    colorIdentity: card.color_identity ?? [],
    keywords: card.keywords ?? [],
    power: multiface ? null : (card.power ?? null),
    toughness: multiface ? null : (card.toughness ?? null),
    loyalty: card.loyalty ?? null,
    defense: null,
    layout: card.layout ?? "normal",
    faces,
  };
}

/** @param {string} path */
export async function pathExists(path) {
  try {
    await access(path, fsConstants.F_OK);
    return true;
  } catch {
    return false;
  }
}

/**
 * @param {string} path
 * @param {object[]} cards
 */
export async function writeJsonl(path, cards) {
  await mkdir(dirname(path), { recursive: true });
  await writeFile(
    path,
    cards.map((c) => JSON.stringify(c)).join("\n") + "\n",
    "utf8",
  );
}

/** @param {string} path */
export async function readJsonl(path) {
  const text = await readFile(path, "utf8");
  return text
    .split("\n")
    .map((l) => l.trim())
    .filter(Boolean)
    .map((l) => JSON.parse(l));
}
