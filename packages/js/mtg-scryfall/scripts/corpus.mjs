#!/usr/bin/env node
/**
 * Corpus run for a set (oracle-unique via Scryfall search).
 * Compiles via local `mtg-compiler` binary; writes gitignored reports.
 *
 * Usage: node bin/corpus.mjs --set msh [--refresh] [--out reports/custom-id]
 */

import { spawnSync } from "node:child_process";
import { mkdir, mkdtemp, writeFile, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";

import { renderGameLineMd, renderTreeIndexMd } from "../lib/game-line-md.mjs";
import {
  compilerBin,
  corporaDataDir,
  pathExists,
  readJsonl,
  reportsDir,
  scryfallToOracle,
  searchAllCards,
  slugify,
  writeJsonl,
} from "../lib/paths.mjs";

function parseArgs(argv) {
  /** @type {{ set: string|null, refresh: boolean, out: string|null }} */
  const opts = { set: null, refresh: false, out: null };
  for (let i = 0; i < argv.length; i++) {
    const a = argv[i];
    if (a === "--set") opts.set = argv[++i];
    else if (a === "--refresh") opts.refresh = true;
    else if (a === "--out") opts.out = argv[++i];
    else if (a === "--help" || a === "-h") opts.help = true;
  }
  return opts;
}

const opts = parseArgs(process.argv.slice(2));
if (opts.help || !opts.set) {
  console.error(
    "Usage: corpus.mjs --set msh [--refresh] [--out reports/<runId>]",
  );
  process.exit(opts.help ? 0 : 2);
}

const set = opts.set.toLowerCase();
const cachePath = join(corporaDataDir(), "sets", set, "cards.jsonl");

let scryfallCards;
if (!opts.refresh && (await pathExists(cachePath))) {
  console.error(`using cache ${cachePath}`);
  scryfallCards = await readJsonl(cachePath);
} else {
  console.error(`searching Scryfall set:${set} unique:cards …`);
  scryfallCards = await searchAllCards(`set:${set}`);
  await writeJsonl(cachePath, scryfallCards);
  console.error(`cached ${scryfallCards.length} cards → ${cachePath}`);
}

const bin = compilerBin();
console.error(`compiler: ${bin}`);
console.error(`compiling ${scryfallCards.length} cards…`);

const runId = opts.out ?? join(reportsDir(), `${set}-${Date.now()}`);
const reportRoot = opts.out?.includes("/") || opts.out?.includes("\\")
  ? opts.out
  : opts.out
    ? join(reportsDir(), opts.out)
    : runId;

await mkdir(reportRoot, { recursive: true });
const treesDir = join(reportRoot, "trees");
await mkdir(treesDir, { recursive: true });

/** @type {Map<string, number>} */
const gapCounts = new Map();
/** @type {Map<string, number>} */
const rawEffectGapCounts = new Map();
/** @type {Map<string, number>} */
const opaqueGapCounts = new Map();
let cardsN = 0;
let validateOk = 0;
let roundTripOk = 0;
let honestOk = 0;
let withRaw = 0;
let withRawEffect = 0;
let withClause = 0;
let withOpaqueEffect = 0;
let typedSum = 0;
const failures = [];
const cardLines = [];
/** @type {Array<{slug: string, oracleKey: string, roundTripOk?: boolean, honestOk?: boolean, validateOk?: boolean, hasClause?: boolean, typedRatio?: number}>} */
const treeIndex = [];
/** @type {string[]} */
const eligible = [];
/** @type {Map<string, number>} */
const fieldDiffCounts = new Map();

const tmp = await mkdtemp(join(tmpdir(), "mtg-corpus-"));

try {
  for (const raw of scryfallCards) {
    cardsN++;
    let oracle;
    try {
      oracle = scryfallToOracle(raw);
    } catch (e) {
      failures.push(JSON.stringify({ name: raw.name, error: String(e) }));
      continue;
    }

    const oraclePath = join(tmp, `${cardsN}.json`);
    await writeFile(oraclePath, JSON.stringify(oracle), "utf8");

    const compiled = spawnSync(bin, ["compile", oraclePath], {
      encoding: "utf8",
      maxBuffer: 8 * 1024 * 1024,
    });

    if (compiled.status !== 0) {
      const err = (compiled.stderr || compiled.stdout || "compile failed").trim();
      failures.push(
        JSON.stringify({ oracleKey: oracle.oracleKey, error: err }),
      );
      cardLines.push(
        JSON.stringify({
          oracleKey: oracle.oracleKey,
          error: err,
          validateOk: false,
          hasRawClause: true,
          typedRatio: 0,
        }),
      );
      withRaw++;
      continue;
    }

    let result;
    try {
      result = JSON.parse(compiled.stdout);
    } catch (e) {
      failures.push(
        JSON.stringify({
          oracleKey: oracle.oracleKey,
          error: `bad compile JSON: ${e}`,
        }),
      );
      continue;
    }

    const graph = result.graph ?? result;
    const glPath = join(tmp, `${cardsN}.gl.json`);
    await writeFile(glPath, JSON.stringify(graph), "utf8");
    const v2 = spawnSync(bin, ["validate", glPath], { encoding: "utf8" });
    const ok = v2.status === 0;
    if (ok) validateOk++;

    const typedRatio =
      result.coverage?.typedRatio ?? graph.coverage?.typedRatio ?? 0;
    typedSum += typedRatio;

    let hasRaw = false;
    let hasClause = false;
    /** @type {string[]} */
    const rawEffects = [];
    for (const pl of graph.playLines ?? []) {
      const abs =
        pl.asPermanent?.abilities ?? pl.asSpell?.abilities ?? [];
      for (const ab of abs) {
        if (ab.kind === "raw_clause" && ab.text) {
          hasRaw = true;
          const key = ab.text.split(/\s+/).slice(0, 8).join(" ").slice(0, 80);
          gapCounts.set(key, (gapCounts.get(key) ?? 0) + 1);
        }
        const fx = ab.effects ?? ab.modal?.modes?.flatMap((m) => m.effects) ?? [];
        for (const e of fx) {
          if (e?.kind === "raw_effect" && e.text) {
            rawEffects.push(e.text);
            const key = e.text.split(/\s+/).slice(0, 8).join(" ").slice(0, 80);
            rawEffectGapCounts.set(key, (rawEffectGapCounts.get(key) ?? 0) + 1);
          }
          if (e?.kind === "clause") hasClause = true;
        }
      }
    }
    if (hasRaw) withRaw++;
    if (rawEffects.length) withRawEffect++;
    if (hasClause) withClause++;

    const diags = result.diagnostics ?? graph.diagnostics ?? [];
    const hasOpaqueEffect = diags.some((d) => d.code === "parse.opaque_effect");
    if (hasOpaqueEffect) {
      withOpaqueEffect++;
      for (const d of diags) {
        if (d.code !== "parse.opaque_effect" || !d.snippet) continue;
        const key = String(d.snippet).split(/\s+/).slice(0, 8).join(" ").slice(0, 80);
        opaqueGapCounts.set(key, (opaqueGapCounts.get(key) ?? 0) + 1);
      }
    }

    const rt = spawnSync(bin, ["round-trip", oraclePath], {
      encoding: "utf8",
      maxBuffer: 8 * 1024 * 1024,
    });
    let rtOk = rt.status === 0;
    let decompiled;
    try {
      const parsed = JSON.parse(rt.stdout || "{}");
      decompiled = parsed.decompiled;
      if (parsed?.ok === false) rtOk = false;
    } catch {
      decompiled = undefined;
    }
    if (rtOk) roundTripOk++;
    else if (decompiled === undefined && rt.status !== 0) {
      fieldDiffCounts.set(
        "roundtrip.error",
        (fieldDiffCounts.get("roundtrip.error") ?? 0) + 1,
      );
    } else if (!rtOk) {
      fieldDiffCounts.set(
        "roundtrip.mismatch",
        (fieldDiffCounts.get("roundtrip.mismatch") ?? 0) + 1,
      );
    }

    if (!ok) {
      failures.push(
        JSON.stringify({ oracleKey: oracle.oracleKey, error: "validate failed" }),
      );
    } else if (!rtOk) {
      failures.push(
        JSON.stringify({ oracleKey: oracle.oracleKey, error: "roundtrip.mismatch" }),
      );
    }

    const slug = slugify(oracle.oracleKey) || String(cardsN);
    const cardHonestOk = result.honestOk === true;
    if (cardHonestOk) {
      honestOk++;
      eligible.push(slug);
    }
    treeIndex.push({
      slug,
      oracleKey: oracle.oracleKey,
      roundTripOk: rtOk,
      honestOk: cardHonestOk,
      validateOk: ok,
      hasClause,
      typedRatio,
    });
    await writeFile(
      join(treesDir, `${slug}.md`),
      renderGameLineMd(graph, {
        oracle,
        compiled: result,
        decompiled,
        roundTripOk: rtOk,
        validateOk: ok,
        hasClause,
        hasRawClause: hasRaw,
        hasOpaqueEffect,
      }),
      "utf8",
    );

    cardLines.push(
      JSON.stringify({
        oracleKey: oracle.oracleKey,
        layout: oracle.layout,
        typedRatio,
        hasRawClause: hasRaw,
        hasClause,
        validateOk: ok,
        roundTripOk: rtOk,
        honestOk: cardHonestOk,
        tree: `trees/${slug}.md`,
        diagnostics: (result.diagnostics ?? graph.diagnostics ?? []).length,
      }),
    );
  }
} finally {
  await rm(tmp, { recursive: true, force: true });
}

const typedAvg = cardsN === 0 ? 0 : typedSum / cardsN;
const summary = {
  runId: reportRoot.split(/[/\\]/).pop(),
  irVersion: "0.1.0",
  meta: {
    createdAt: new Date().toISOString(),
    filter: { set, unique: "cards" },
    cachePath,
    cardCountFetched: scryfallCards.length,
    compilerBin: bin,
  },
  totals: {
    cards: cardsN,
    roundTripOk,
    honestOk,
    validateOk,
    typedRatioAvg: typedAvg,
    withRawClause: withRaw,
    withRawEffect,
    withClause,
    withOpaqueEffect,
  },
  eligible,
  bySet: {
    [set]: {
      cards: cardsN,
      roundTripOk,
      honestOk,
      typedRatioAvg: typedAvg,
    },
  },
};

const gapsSorted = [...gapCounts.entries()].sort(
  (a, b) => b[1] - a[1] || a[0].localeCompare(b[0]),
);
const rawFxSorted = [...rawEffectGapCounts.entries()].sort(
  (a, b) => b[1] - a[1] || a[0].localeCompare(b[0]),
);
const opaqueSorted = [...opaqueGapCounts.entries()].sort(
  (a, b) => b[1] - a[1] || a[0].localeCompare(b[0]),
);
const gapsMd =
  "# Gaps top-k\n\n" +
  `roundTripOk: **${roundTripOk}** (${((roundTripOk / Math.max(cardsN, 1)) * 100).toFixed(1)}%) · ` +
  `honestOk: **${honestOk}** (${((honestOk / Math.max(cardsN, 1)) * 100).toFixed(1)}%) · ` +
  `withRawClause: **${withRaw}** · withClause: **${withClause}** · withRawEffect: **${withRawEffect}** · withOpaqueEffect: **${withOpaqueEffect}**\n\n` +
  "## round-trip failures\n\n| count | code |\n|---:|---|\n" +
  ([...fieldDiffCounts.entries()]
    .sort((a, b) => b[1] - a[1])
    .map(([s, c]) => `| ${c} | \`${s}\` |`)
    .join("\n") || "| 0 | _(none)_ |") +
  "\n\n## raw_clause prefixes\n\n| count | sample |\n|---:|---|\n" +
  (gapsSorted.length
    ? gapsSorted
        .slice(0, 40)
        .map(([s, c]) => `| ${c} | \`${s.replace(/\|/g, "\\|")}\` |`)
        .join("\n")
    : "| 0 | _(none)_ |") +
  "\n\n## raw_effect prefixes (legacy)\n\n| count | sample |\n|---:|---|\n" +
  (rawFxSorted.length
    ? rawFxSorted
        .slice(0, 40)
        .map(([s, c]) => `| ${c} | \`${s.replace(/\|/g, "\\|")}\` |`)
        .join("\n")
    : "| 0 | _(none)_ |") +
  "\n\n## opaque effect snippets (`parse.opaque_effect`)\n\n| count | sample |\n|---:|---|\n" +
  (opaqueSorted.length
    ? opaqueSorted
        .slice(0, 40)
        .map(([s, c]) => `| ${c} | \`${s.replace(/\|/g, "\\|")}\` |`)
        .join("\n")
    : "| 0 | _(none)_ |") +
  "\n";

const summaryMd = `# Corpus ${set}

- cards: **${cardsN}**
- roundTripOk: **${roundTripOk}** (${((roundTripOk / Math.max(cardsN, 1)) * 100).toFixed(1)}%) ← pipeline
- honestOk: **${honestOk}** (${((honestOk / Math.max(cardsN, 1)) * 100).toFixed(1)}%) ← promotable goldens
- validateOk: **${validateOk}** (${((validateOk / Math.max(cardsN, 1)) * 100).toFixed(1)}%)
- typedRatioAvg: **${typedAvg.toFixed(3)}**
- withClause: **${withClause}** (depth)
- withOpaqueEffect: **${withOpaqueEffect}** (depth)
- withRawClause: **${withRaw}** / withRawEffect: **${withRawEffect}**
- eligible: **${eligible.length}** (\`promote-set ${set}\`)

See \`trees/index.md\` for per-card reports: Oracle input, compiled GameLine (tree + JSON), and decompiled Oracle.
See \`gaps-topk.md\` for triage. Honest gate = round-trip without recoverable English.
`;

await writeFile(
  join(reportRoot, "summary.json"),
  JSON.stringify(summary, null, 2) + "\n",
);
await writeFile(
  join(reportRoot, "meta.json"),
  JSON.stringify(summary.meta, null, 2) + "\n",
);
await writeFile(join(reportRoot, "summary.md"), summaryMd);
await writeFile(
  join(treesDir, "index.md"),
  renderTreeIndexMd(treeIndex, set),
);
await writeFile(join(reportRoot, "gaps-topk.md"), gapsMd);
await writeFile(join(reportRoot, "failures.jsonl"), failures.join("\n") + (failures.length ? "\n" : ""));
await writeFile(join(reportRoot, "cards.jsonl"), cardLines.join("\n") + (cardLines.length ? "\n" : ""));

console.error(`wrote ${reportRoot}`);
console.error(
  `baseline: cards=${cardsN} roundTripOk=${roundTripOk} honestOk=${honestOk} validateOk=${validateOk} typedRatioAvg=${typedAvg.toFixed(3)} withClause=${withClause} withOpaqueEffect=${withOpaqueEffect} withRaw=${withRaw}`,
);

function pct(n, d) {
  return d === 0 ? "0.0" : ((100 * n) / d).toFixed(1);
}
