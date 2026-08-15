/**
 * Classify compile diagnostics into triage shapes for corpus gaps reports.
 */

/**
 * @param {string} snippet
 * @returns {string} shape id e.g. gap.trigger_whenever
 */
export function classifySnippetShape(snippet) {
  const s = String(snippet || "")
    .replace(/\s+/g, " ")
    .trim();
  const lower = s.toLowerCase();

  if (!s) return "gap.empty";

  // Saga chapters before ability-word heuristic (I — … looks like ability word)
  if (/^(i|ii|iii|iv|v|vi|vii|viii|ix|x)\s*[—–-]/i.test(s)) return "gap.saga_chapter";

  // Modal before ability-word (Choose one — …)
  if (/^choose (one|two|one or both)\b/i.test(s)) return "gap.modal_choose";
  if (/^choose up to\b/i.test(s)) return "gap.modal_choose";

  // Ability words / keyword abilities with rem text
  if (/^power-up\b/i.test(s) || /^power-up\s*[—–-]/i.test(s)) return "gap.power_up";
  if (/^enrage\b/i.test(s) || /^enrage\s*[—–-]/i.test(s)) return "gap.enrage";
  if (/^boast\b/i.test(s) || /^boast\s*[—–-]/i.test(s)) return "gap.boast";
  if (
    /^[a-z][a-z0-9'’ .-]{1,40}\s*[—–-]\s+/i.test(s) &&
    !/^(when|whenever|at |choose )\b/i.test(s) &&
    !/^(i|ii|iii|iv|v|vi|vii|viii|ix|x)\s*[—–-]/i.test(s)
  ) {
    return "gap.ability_word";
  }

  // Triggers
  if (/^whenever\b/i.test(s)) return "gap.trigger_whenever";
  if (/^when\b/i.test(s)) return "gap.trigger_when";
  if (/^at the beginning\b/i.test(s)) return "gap.trigger_at";
  if (/^at the end\b/i.test(s)) return "gap.trigger_at";  // Activated (cost: effect)
  if (/^\{[^}]+\}\s*,\s*\{t\}:/i.test(s) || /^\{t\}:/i.test(s)) return "gap.activated";
  if (/^\{[^}]+\}:\s/i.test(s)) return "gap.activated";
  if (/^\{x\}/i.test(s) && /:/i.test(s)) return "gap.activated";

  // Static
  if (/^as long as\b/i.test(s)) return "gap.static_as_long_as";
  if (/^other .+ you control get\b/i.test(s)) return "gap.static_pump";
  if (/^sneak\b/i.test(s)) return "gap.sneak";

  // Plan / replacement-ish openings
  if (/^if you would\b/i.test(s)) return "gap.replacement";
  if (/^exile the top card\b/i.test(s)) return "gap.spell_effect";
  if (/^gain control of\b/i.test(s)) return "gap.spell_effect";
  if (/^return .+ from your graveyard\b/i.test(s)) return "gap.spell_effect";

  // Fallback bucket by first few words
  const head = lower.split(/\s+/).slice(0, 4).join(" ");
  if (head) return `gap.other`;

  return "gap.other";
}

/**
 * Normalize snippet to a coarse template for grouping.
 * @param {string} snippet
 */
export function normalizeGapTemplate(snippet) {
  let s = String(snippet || "")
    .replace(/\s+/g, " ")
    .trim();
  // Mana symbols
  s = s.replace(/\{[^}]+\}/g, "{M}");
  // Em dashes
  s = s.replace(/[—–]/g, "—");
  // Leading ability word kept; strip long proper-name runs after first verb-ish word is hard —
  // collapse capitalized multiword names (heuristic)
  s = s.replace(/\b[A-Z][a-z]+(?:\s+[A-Z][a-z]+){1,4}\b/g, "NAME");
  // Numbers
  s = s.replace(/\b\d+\b/g, "N");
  // Truncate
  if (s.length > 90) s = s.slice(0, 90).trimEnd() + "…";
  return s;
}

/**
 * @param {Array<{code?: string, path?: string, snippet?: string, message?: string}>} diagnostics
 * @param {string} [oracleKey]
 * @returns {Array<{shape: string, code: string, path?: string, snippet: string, template: string}>}
 */
export function gapsFromDiagnostics(diagnostics, oracleKey) {
  if (!Array.isArray(diagnostics) || diagnostics.length === 0) {
    return [
      {
        shape: "gap.no_diagnostics",
        code: "none",
        snippet: "",
        template: oracleKey ? `(no diagnostics) ${oracleKey}` : "(no diagnostics)",
      },
    ];
  }
  /** @type {Array<{shape: string, code: string, path?: string, snippet: string, template: string}>} */
  const out = [];
  const seen = new Set();
  for (const d of diagnostics) {
    const code = d.code || "unknown";
    const snippet = d.snippet || "";
    const shape =
      code === "parse.opaque_effect"
        ? "gap.opaque_effect"
        : code === "lexicon.unknown_keyword"
          ? "gap.unknown_keyword"
          : classifySnippetShape(snippet);
    const template = normalizeGapTemplate(snippet);
    const key = `${shape}|${code}|${template}`;
    if (seen.has(key)) continue;
    seen.add(key);
    out.push({
      shape,
      code,
      path: d.path,
      snippet: snippet.slice(0, 120),
      template,
    });
  }
  return out;
}
