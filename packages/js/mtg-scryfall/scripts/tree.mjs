#!/usr/bin/env node
/**
 * Print a card pipeline report (Oracle → compiled GameLine → decompiled).
 *
 * Usage:
 *   node packages/js/mtg-scryfall/scripts/tree.mjs fixtures/cards/shock/oracle.json
 *   node packages/js/mtg-scryfall/scripts/tree.mjs fixtures/cards/shock/game-line.json
 */

import { spawnSync } from "node:child_process";
import { readFile } from "node:fs/promises";

import { compilerBin } from "../lib/paths.mjs";
import { renderGameLineMd } from "../lib/game-line-md.mjs";

const path = process.argv[2];
if (!path || path === "-h" || path === "--help") {
  console.error(
    "Usage: tree.mjs <oracle.json|game-line.json>\nPrints Oracle → compiled GameLine → decompiled markdown to stdout.",
  );
  process.exit(path ? 0 : 2);
}

const raw = await readFile(path, "utf8");
const doc = JSON.parse(raw);
const isGraph =
  doc.playLines != null || doc.irVersion != null || doc.graph != null;

const bin = compilerBin();
let graph;
let compiledDoc;
let oracle;
let decompiled;

if (isGraph) {
  graph = doc.graph ?? doc;
  compiledDoc = doc;
  const dec = spawnSync(bin, ["decompile", path], {
    encoding: "utf8",
    maxBuffer: 8 * 1024 * 1024,
  });
  if (dec.status === 0) {
    try {
      decompiled = JSON.parse(dec.stdout);
    } catch {
      decompiled = undefined;
    }
  }
} else {
  oracle = doc;
  const compiled = spawnSync(bin, ["compile", path], {
    encoding: "utf8",
    maxBuffer: 8 * 1024 * 1024,
  });
  if (compiled.status !== 0) {
    console.error((compiled.stderr || compiled.stdout || "compile failed").trim());
    process.exit(1);
  }
  compiledDoc = JSON.parse(compiled.stdout);
  graph = compiledDoc.graph ?? compiledDoc;
  const rt = spawnSync(bin, ["round-trip", path], {
    encoding: "utf8",
    maxBuffer: 8 * 1024 * 1024,
  });
  try {
    decompiled = JSON.parse(rt.stdout || "{}").decompiled;
  } catch {
    decompiled = undefined;
  }
}

process.stdout.write(
  renderGameLineMd(graph, {
    oracle,
    compiled: compiledDoc,
    decompiled,
  }),
);
