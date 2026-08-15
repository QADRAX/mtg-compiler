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
import { gapsFromDiagnostics } from "../lib/gap-shape.mjs";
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
let closedOk = 0;
let withRaw = 0;
let withRawEffect = 0;
let withClause = 0;
let withOpaqueEffect = 0;
let typedSum = 0;
const failures = [];
const cardLines = [];
/** @type {Array<{slug: string, oracleKey: string, closedOk?: boolean, hasClause?: boolean, typedRatio?: number}>} */
const treeIndex = [];
/** @type {string[]} */
const eligible = [];
/** @type {Map<string, number>} */
const closedReasonCounts = new Map();
/** @type {Map<string, number>} */
const shapeCounts = new Map();
/** @type {Map<string, number>} */
const templateCounts = new Map();
/** @type {Map<string, string[]>} */
const shapeCards = new Map();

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
          closedOk: false,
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

    const diags = result.diagnostics ?? [];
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
    let decompiled;
    try {
      const parsed = JSON.parse(rt.stdout || "{}");
      decompiled = parsed.decompiled;
    } catch {
      decompiled = undefined;
    }

    const slug = slugify(oracle.oracleKey) || String(cardsN);
    const cardClosedOk =
      result.closedOk === true || result.honestOk === true;
    const closedReasons = Array.isArray(result.closedReasons)
      ? result.closedReasons
      : Array.isArray(result.honestFailReasons)
        ? result.honestFailReasons
        : [];
    if (cardClosedOk) {
      closedOk++;
      eligible.push(slug);
    } else {
      const gaps = gapsFromDiagnostics(diags, oracle.oracleKey);
      failures.push(
        JSON.stringify({
          oracleKey: oracle.oracleKey,
          slug,
          closedReasons,
          gaps,
          error: gaps[0]?.shape ?? closedReasons[0] ?? "closed_fail",
        }),
      );
      for (const r of closedReasons) {
        const key = typeof r === "string" ? r : String(r);
        closedReasonCounts.set(key, (closedReasonCounts.get(key) ?? 0) + 1);
      }
      const cardShapes = new Set();
      for (const g of gaps) {
        shapeCounts.set(g.shape, (shapeCounts.get(g.shape) ?? 0) + 1);
        const tplKey = `${g.shape} | ${g.template}`;
        templateCounts.set(tplKey, (templateCounts.get(tplKey) ?? 0) + 1);
        cardShapes.add(g.shape);
      }
      for (const shape of cardShapes) {
        const list = shapeCards.get(shape) ?? [];
        if (list.length < 12) list.push(slug);
        shapeCards.set(shape, list);
      }
      cardLines.push(
        JSON.stringify({
          oracleKey: oracle.oracleKey,
          layout: oracle.layout,
          typedRatio,
          hasRawClause: hasRaw,
          hasClause,
          closedOk: false,
          closedReasons,
          gaps,
          tree: `trees/${slug}.md`,
          diagnostics: diags.length,
        }),
      );
      treeIndex.push({
        slug,
        oracleKey: oracle.oracleKey,
        closedOk: false,
        hasClause,
        typedRatio,
        gapShapes: [...cardShapes],
      });
      await writeFile(
        join(treesDir, `${slug}.md`),
        renderGameLineMd(graph, {
          oracle,
          compiled: {
            graph,
            coverage: result.coverage ?? graph.coverage,
            diagnostics: diags,
            closedOk: false,
            closedReasons,
            gaps,
          },
          decompiled,
          closedOk: false,
          closedReasons,
          diagnostics: diags,
          gaps,
          hasClause,
          hasRawClause: hasRaw,
          hasOpaqueEffect,
        }),
        "utf8",
      );
      continue;
    }
    treeIndex.push({
      slug,
      oracleKey: oracle.oracleKey,
      closedOk: cardClosedOk,
      hasClause,
      typedRatio,
    });
    await writeFile(
      join(treesDir, `${slug}.md`),
      renderGameLineMd(graph, {
        oracle,
        compiled: {
          graph,
          coverage: result.coverage ?? graph.coverage,
          diagnostics: diags,
          closedOk: cardClosedOk,
          closedReasons,
        },
        decompiled,
        closedOk: cardClosedOk,
        closedReasons,
        diagnostics: diags,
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
        closedOk: cardClosedOk,
        closedReasons,
        tree: `trees/${slug}.md`,
        diagnostics: diags.length,
      }),
    );
  }
} finally {
  await rm(tmp, { recursive: true, force: true });
}

const typedAvg = cardsN === 0 ? 0 : typedSum / cardsN;
const summary = {
  runId: reportRoot.split(/[/\\]/).pop(),
  irVersion: "0.3.0",
  meta: {
    createdAt: new Date().toISOString(),
    filter: { set, unique: "cards" },
    cachePath,
    cardCountFetched: scryfallCards.length,
    compilerBin: bin,
  },
  totals: {
    cards: cardsN,
    closedOk,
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
      closedOk,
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
const shapesSorted = [...shapeCounts.entries()].sort(
  (a, b) => b[1] - a[1] || a[0].localeCompare(b[0]),
);
const templatesSorted = [...templateCounts.entries()].sort(
  (a, b) => b[1] - a[1] || a[0].localeCompare(b[0]),
);

function mdEsc(s) {
  return String(s).replace(/\|/g, "\\|").replace(/`/g, "\\`");
}

const gapsMd =
  "# Gaps top-k\n\n" +
  `closedOk: **${closedOk}** (${((closedOk / Math.max(cardsN, 1)) * 100).toFixed(1)}%) · open: **${cardsN - closedOk}**\n\n` +
  "## Gap shapes (from diagnostics)\n\n| count | shape | sample cards |\n|---:|---|---|\n" +
  (shapesSorted.length
    ? shapesSorted
        .map(([shape, c]) => {
          const samples = (shapeCards.get(shape) ?? [])
            .slice(0, 5)
            .map((s) => `[\`${s}\`](./trees/${s}.md)`)
            .join(", ");
          return `| ${c} | \`${shape}\` | ${samples || "—"} |`;
        })
        .join("\n")
    : "| 0 | _(none)_ | |") +
  "\n\n## Top templates (normalized snippet)\n\n| count | shape \\| template |\n|---:|---|\n" +
  (templatesSorted.length
    ? templatesSorted
        .slice(0, 50)
        .map(([s, c]) => `| ${c} | \`${mdEsc(s)}\` |`)
        .join("\n")
    : "| 0 | _(none)_ |") +
  "\n\n## closedReasons (coarse gate)\n\n| count | reason |\n|---:|---|\n" +
  ([...closedReasonCounts.entries()]
    .sort((a, b) => b[1] - a[1])
    .map(([s, c]) => `| ${c} | \`${s}\` |`)
    .join("\n") || "| 0 | _(none)_ |") +
  "\n\n## raw_clause prefixes\n\n| count | sample |\n|---:|---|\n" +
  (gapsSorted.length
    ? gapsSorted
        .slice(0, 40)
        .map(([s, c]) => `| ${c} | \`${mdEsc(s)}\` |`)
        .join("\n")
    : "| 0 | _(none)_ |") +
  "\n\n## opaque effect snippets\n\n| count | sample |\n|---:|---|\n" +
  (opaqueSorted.length
    ? opaqueSorted
        .slice(0, 40)
        .map(([s, c]) => `| ${c} | \`${mdEsc(s)}\` |`)
        .join("\n")
    : "| 0 | _(none)_ |") +
  "\n";

const summaryMd = `# Corpus ${set}

- cards: **${cardsN}**
- closedOk: **${closedOk}** (${((closedOk / Math.max(cardsN, 1)) * 100).toFixed(1)}%) ← promotable goldens
- typedRatioAvg: **${typedAvg.toFixed(3)}**
- withClause: **${withClause}** (depth)
- withOpaqueEffect: **${withOpaqueEffect}** (depth)
- withRawClause: **${withRaw}** / withRawEffect: **${withRawEffect}**
- eligible: **${eligible.length}** (\`promote-set ${set}\`)

Top open shapes: ${
  shapesSorted
    .slice(0, 5)
    .map(([s, c]) => `\`${s}\`×${c}`)
    .join(", ") || "_(none)_"
}

See \`trees/index.md\` for per-card reports.
See \`gaps-topk.md\` for shape/template triage (not coarse \`untyped\`).
`;

summary.totals.gapShapes = Object.fromEntries(shapesSorted);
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
  `baseline: cards=${cardsN} closedOk=${closedOk} typedRatioAvg=${typedAvg.toFixed(3)} withClause=${withClause} withOpaqueEffect=${withOpaqueEffect} withRaw=${withRaw}`,
);
