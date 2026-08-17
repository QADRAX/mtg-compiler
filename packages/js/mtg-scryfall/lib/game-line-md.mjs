/**
 * Render a GameLine JSON document as an inspectable markdown tree.
 */

/**
 * @param {object} graph
 * @param {{
 *   oracle?: object,
 *   compiled?: object,
 *   decompiled?: object,
 *   closedOk?: boolean,
 *   closedReasons?: unknown[],
 *   diagnostics?: object[],
 *   gaps?: Array<{shape?: string}>,
 *   hasClause?: boolean,
 *   hasRawClause?: boolean,
 *   hasOpaqueEffect?: boolean,
 * }} [meta]
 */
export function renderGameLineMd(graph, meta = {}) {
  const name = graph?.name ?? graph?.oracleKey ?? meta.oracle?.oracleKey ?? "(unknown)";
  const flags = [
    flag("closed", meta.closedOk),
    meta.hasClause ? "clause" : null,
    meta.hasRawClause ? "raw_clause" : null,
    meta.hasOpaqueEffect ? "opaque" : null,
  ]
    .filter(Boolean)
    .join(" · ");

  const headerBits = [
    graph?.typeLine,
    playCostHint(graph?.playLines?.[0]),
    graph?.colorIdentity?.length ? `CI ${graph.colorIdentity.join("")}` : null,
  ].filter(Boolean);

  const compiled = meta.compiled ?? graph;
  const diags = meta.diagnostics ?? compiled?.diagnostics ?? [];

  const lines = [
    `# ${name}`,
    "",
    flags ? `- ${flags}` : null,
    headerBits.length ? `- ${headerBits.join(" · ")}` : null,
    graph?.keywords?.length ? `- keywords: ${graph.keywords.join(", ")}` : null,
    coverageLine(graph?.coverage),
    meta.closedReasons?.length
      ? `- reasons: ${meta.closedReasons.map((r) => `\`${typeof r === "string" ? r : JSON.stringify(r)}\``).join(", ")}`
      : null,
    meta.gaps?.length
      ? `- gaps: ${meta.gaps.map((g) => `\`${g.shape}\``).join(", ")}`
      : null,
    "",
    "## Oracle (input)",
    "",
    ...jsonBlock(meta.oracle),
    "",
    "## Compiled (output)",
    "",
    "### Tree",
    "",
    "```",
    ...renderTree(graph),
    "```",
    "",
    "### JSON",
    "",
    ...jsonBlock(compiled),
    "",
    ...(diags.length
      ? [
          "## Diagnostics",
          "",
          ...diags.map(
            (d) =>
              `- \`${d.code}\` @ \`${d.path ?? "?"}\` — ${d.snippet ? `"${String(d.snippet).replace(/"/g, '\\"')}"` : d.message}`,
          ),
          "",
        ]
      : []),
    "## Decompiled (output)",
    "",
    ...jsonBlock(meta.decompiled),
    "",
  ].filter((x) => x !== null);

  return lines.join("\n");
}

/**
 * @param {Array<{slug: string, oracleKey: string, closedOk?: boolean, hasClause?: boolean, typedRatio?: number, gapShapes?: string[]}>} rows
 * @param {string} set
 */
export function renderTreeIndexMd(rows, set) {
  const body = rows
    .map((r) => {
      const marks = [
        r.closedOk === false ? "closed✗" : "closed✓",
        r.hasClause ? "clause" : "",
        ...(r.gapShapes ?? []).slice(0, 2).map((s) => s.replace(/^gap\./, "")),
      ]
        .filter(Boolean)
        .join(" ");
      const ratio =
        typeof r.typedRatio === "number" ? r.typedRatio.toFixed(2) : "";
      return `| [${esc(r.oracleKey)}](./${r.slug}.md) | ${marks} | ${ratio} |`;
    })
    .join("\n");
  return `# GameLine trees — ${set}

Each card is the full pipeline: Oracle input → compiled GameLine (tree + JSON) → decompiled Oracle.

| card | flags | typedRatio |
|---|---|---:|
${body || "| _(none)_ | | |"}
`;
}

function jsonBlock(obj) {
  if (obj == null) return ["_(not available)_"];
  return ["```json", JSON.stringify(obj, null, 2), "```"];
}

function flag(label, v) {
  if (v === undefined) return null;
  return `${label} ${v ? "ok" : "FAIL"}`;
}

function coverageLine(c) {
  if (!c) return null;
  const ratio =
    typeof c.typedRatio === "number" ? c.typedRatio.toFixed(3) : "?";
  return `- coverage typedRatio=${ratio}`;
}

function playCostHint(pl) {
  if (!pl) return null;
  if (pl.kind === "play_land") return "play land";
  return pl.cost ?? pl.costs?.manaCost ?? null;
}

function renderTree(graph) {
  const root = `GameLine ${graph?.oracleKey ?? "?"}`;
  const kids = [];
  kids.push(leaf(`layout ${graph?.layout ?? "?"}`));
  if (graph?.typeLine) kids.push(leaf(`typeLine ${graph.typeLine}`));
  if (graph?.colorIdentity?.length) {
    kids.push(leaf(`colorIdentity ${graph.colorIdentity.join("")}`));
  }
  (graph?.playLines ?? []).forEach((pl, i) => {
    kids.push(playLineNode(pl, i));
  });
  (graph?.useLines ?? []).forEach((u, i) => {
    kids.push(useLineNode(u, i));
  });
  return formatAscii(root, kids);
}

function playLineNode(pl, i) {
  const cost = pl.cost ?? pl.costs?.manaCost;
  const bits = [
    `playLines[${i}] ${pl.kind}`,
    cost,
    pl.speed,
    pl.from ? `from ${pl.from}` : null,
    pl.costs?.payment?.mode,
  ].filter(Boolean);
  const kids = [];
  const obj = pl.asPermanent ?? pl.asSpell;
  if (obj) kids.push(objectNode(obj, pl.asSpell ? "as_spell" : "as_permanent"));
  if (pl.costs?.costReduction) {
    const r = pl.costs.costReduction;
    kids.push(
      leaf(
        `cost_reduction ${r.amount}${r.condition ? ` if ${r.condition}` : ""}`,
      ),
    );
  }
  if (pl.costs?.additional) {
    kids.push(leaf(`additional ${JSON.stringify(pl.costs.additional)}`));
  }
  if (pl.costs?.additionalCombo) {
    kids.push(leaf(`additional_combo ${JSON.stringify(pl.costs.additionalCombo)}`));
  }
  return node(bits.join(" "), kids);
}

function objectNode(obj, kind) {
  const st = obj.state ?? {};
  const kids = [stateNode(st)];
  const abs = obj.abilities ?? [];
  if (abs.length) {
    kids.push(node("abilities", abs.map(abilityNode)));
  } else {
    kids.push(leaf("abilities (none)"));
  }
  return node(kind, kids);
}

function stateNode(st) {
  const pt =
    st.power != null || st.toughness != null
      ? `${st.power ?? "?"}/${st.toughness ?? "?"}`
      : null;
  const bits = [
    st.name,
    typeFromState(st),
    pt,
    st.colors?.length ? `colors ${st.colors.join("")}` : null,
  ].filter(Boolean);
  return leaf(`state ${bits.join(" · ")}`);
}

function typeFromState(st) {
  const main = [...(st.supertypes ?? []), ...(st.types ?? [])].join(" ");
  const sub = (st.subtypes ?? []).join(" ");
  return sub ? `${main} — ${sub}` : main;
}

function abilityNode(ab) {
  const kind = ab.kind ?? "?";
  if (kind === "keyword_ability") {
    return leaf(`keyword ${ab.keyword}`);
  }
  if (kind === "keyword_line") {
    return leaf(`keyword_line ${q(ab.text)}`);
  }
  if (kind === "raw_clause") {
    return leaf(`raw_clause ${q(ab.text)}`);
  }

  const labelBits = [kind];
  if (ab.when) {
    if (typeof ab.when === "object") {
      labelBits.push(`when=${ab.when.event}`);
      if (ab.when.player) labelBits.push(`player=${ab.when.player}`);
    } else {
      labelBits.push(`when=${ab.when}`);
    }
  }
  if (ab.chapter != null) labelBits.push(`chapter=${ab.chapter}`);
  if (ab.timing) labelBits.push(`timing=${ab.timing}`);
  if (ab.tags?.length) labelBits.push(`tags=${ab.tags.join(",")}`);
  if (ab.restrictions?.length) {
    labelBits.push(
      `restrictions=${ab.restrictions.map((r) => r.kind ?? summarize(r)).join(",")}`,
    );
  }
  if (ab.limits?.oncePerTurn) labelBits.push("limits=oncePerTurn");
  const kids = [];
  if (ab.oracleParagraph) kids.push(leaf(`oracle ${q(ab.oracleParagraph)}`));
  if (ab.costs) kids.push(leaf(`cost ${formatActCost(ab.costs)}`));
  if (ab.condition) kids.push(leaf(`condition ${summarize(ab.condition)}`));
  const fx = ab.effects ?? [];
  if (fx.length) kids.push(node("effects", fx.map(effectNode)));
  if (ab.modal) kids.push(modalNode(ab.modal));
  return node(labelBits.join(" "), kids);
}

function modalNode(modal) {
  const modes = (modal.modes ?? []).map((m, i) =>
    node(`mode[${i}]`, (m.effects ?? []).map(effectNode)),
  );
  return node(`modal choose=${modal.choose ?? "?"}`, modes);
}

function effectNode(e) {
  const k = e?.kind ?? "?";
  switch (k) {
    case "damage":
      if (e.recipients?.length) {
        return leaf(
          `damage ${e.amount} → ${e.recipients.map(recipientLabel).join(", ")}`,
        );
      }
      return leaf(
        `damage ${e.amount} → ${targetsLabel(e.targets)}`,
      );
    case "draw_cards": {
      const who = e.who?.kind && e.who.kind !== "you" ? ` ${e.who.kind}` : "";
      return leaf(`draw ${e.amount}${who}`);
    }
    case "gain_life":
      return leaf(`gain_life ${e.amount}`);
    case "scry":
      return leaf(`scry ${e.amount}`);
    case "surveil":
      return leaf(`surveil ${e.amount}`);
    case "add_mana": {
      let label = `add_mana ${e.mana}`;
      if (e.spendOnly) label += ` spendOnly ${spendRestrictionLabel(e.spendOnly)}`;
      if (e.cantSpendTo) label += ` cantSpendTo ${spendRestrictionLabel(e.cantSpendTo)}`;
      return leaf(label);
    }
    case "put_counters":
      return leaf(
        `put_counters ${e.counter} ${quantityLabel(e.quantity)} on=${objectRefLabel(e.on)}`
          .replace(/\s+/g, " ")
          .trim(),
      );
    case "pump":
      return leaf(
        `pump ${signed(e.power)}/${signed(e.toughness)} ${e.filter}${e.untilEndOfTurn ? " UEOT" : ""}`,
      );
    case "modify_pt":
      return leaf(
        `modify_pt ${signed(e.power)}/${signed(e.toughness)} → ${e.to ?? "?"}`,
      );
    case "grant_keyword":
      return leaf(`grant ${e.keyword} → ${e.to ?? "?"}`);
    case "create_token": {
      const label = createTokenLabel(e);
      const abs = e.tokenBlueprint?.abilities;
      if (abs?.length) {
        return node(label, abs.map(abilityNode));
      }
      return leaf(label);
    }
    case "choose_one": {
      const arms = e.arms ?? [];
      return node(
        "choose_one",
        arms.map((arm, i) =>
          node(`arm[${i}]`, (Array.isArray(arm) ? arm : []).map(effectNode)),
        ),
      );
    }
    case "destroy":
      return leaf(`destroy ${e.filter}`);
    case "exile":
      return leaf(`exile ${e.filter}`);
    case "mill":
      return leaf(`mill ${e.amount}`);
    case "search_library":
      return leaf(`search ${q(e.text)}`);
    case "return":
      return leaf(`return ${q(e.text)}`);
    case "look_or_reveal":
      return leaf(`look/reveal ${q(e.text)}`);
    case "fight":
      return leaf(`fight ${q(e.text)}`);
    case "copy":
      return leaf(`copy ${q(e.text)}`);
    case "counter_spell":
      return leaf(`counter ${q(e.text)}`);
    case "clause":
      return leaf(`clause${e.verb ? `(${e.verb})` : ""} ${q(e.text)}`);
    case "raw_effect":
      return leaf(`raw_effect ${q(e.text)}`);
    case "sacrifice_self":
      return leaf("sacrifice_self");
    case "enters_tapped":
      return leaf("enters_tapped");
    case "connive":
      return leaf("connive");
    case "transform_permanent":
      return leaf(`transform${e.text ? ` ${q(e.text)}` : ""}`);
    case "enchant":
      return leaf(`enchant ${e.filter}`);
    case "attach":
      return leaf(`attach ${e.to}`);
    case "cant_attack_or_block":
      return leaf(`cant_attack_or_block → ${e.to ?? "?"}`);
    case "opponents_cant_cast":
      return leaf(`opponents_cant_cast ${e.during ?? ""}`.trim());
    default:
      return leaf(summarize(e));
  }
}

function useLineNode(u, i) {
  return leaf(
    `useLines[${i}] ${u.kind} ${u.mechanism ?? ""} ${u.cost ?? ""} from ${u.from ?? ""}`.trim(),
  );
}

function formatActCost(c) {
  const parts = [];
  if (c.manaCost) parts.push(c.manaCost);
  if (c.tap) parts.push("{T}");
  if (c.extra?.length) parts.push(...c.extra);
  return parts.join(", ") || "{}";
}

function createTokenLabel(e) {
  const bp = e.tokenBlueprint;
  if (!bp) return `create_token ${q(e.text)}`;
  const qty = quantityLabel(e.quantity);
  if (bp.predefined) {
    return `create_token ${qty} predefined=${bp.predefined}`.trim();
  }
  const st = bp.state ?? {};
  const pt =
    st.power != null || st.toughness != null
      ? `${st.power ?? "?"}/${st.toughness ?? "?"}`
      : "";
  const sub = (st.subtypes ?? []).join(" ");
  const col = st.colors?.length ? st.colors.join("") : "";
  return `create_token ${qty} ${sub} ${pt} ${col}`.replace(/\s+/g, " ").trim();
}

function quantityLabel(q) {
  if (!q) return "";
  if (q.kind === "fixed") return `×${q.amount}`;
  if (q.kind === "for_each") {
    const c = q.count;
    if (c?.kind === "objects") return `for_each ${filterLabel(c.filter)}`;
    if (c?.kind === "counters") {
      return `for_each counters=${c.counter} on=${objectRefLabel(c.on)}`;
    }
    if (q.filter) return `for_each ${filterLabel(q.filter)}`;
  }
  return "";
}

function objectRefLabel(on) {
  if (!on) return "?";
  if (typeof on === "string") return on;
  if (on.kind === "it" || on.kind === "this" || on.kind === "you") return on.kind;
  if (on.kind === "target") return `target ${filterLabel(on.filter)}`;
  if (on.kind === "filter") return filterLabel(on.filter);
  return summarize(on);
}

function recipientLabel(r) {
  if (r?.kind === "each") return `each ${filterLabel(r.filter)}`;
  return summarize(r);
}

function filterLabel(f) {
  if (!f) return "?";
  if (f.players) return f.players;
  const bits = [
    ...(f.types ?? []),
    ...(f.subtypes ?? []).map((s) => s),
    ...(f.notSubtypes ?? []).map((s) => `non-${s}`),
    f.controller ? `controller=${f.controller}` : null,
    f.text ?? null,
  ].filter(Boolean);
  return bits.join(" ") || summarize(f);
}

function targetsLabel(targets) {
  if (!targets?.length) return "(no target)";
  return targets
    .map((t) => {
      const f = t.filter ?? t;
      if (f.anyTarget) return "any_target";
      if (f.text) return f.text;
      return summarize(f);
    })
    .join(", ");
}

function signed(n) {
  if (n == null) return "?";
  return n > 0 ? `+${n}` : String(n);
}

function q(s) {
  const t = String(s).replace(/\s+/g, " ").trim();
  return t.length > 140 ? `"${t.slice(0, 137)}…"` : `"${t}"`;
}

function spendRestrictionLabel(r) {
  if (r == null) return "?";
  if (typeof r === "string") return q(r);
  if (typeof r !== "object" || !r.kind) return q(String(r));

  const kind = r.kind;
  let extra = "";
  switch (kind) {
    case "cast_spell":
      extra = objectFilterSummary(r.filter) ?? "";
      break;
    case "activate_ability": {
      const bits = [objectFilterSummary(r.sourceFilter), r.keyword].filter(Boolean);
      extra = bits.join(" ");
      break;
    }
    case "or":
      extra = `parts=${r.parts?.length ?? "?"}`;
      break;
    case "unknown":
      extra = r.text ? q(r.text) : "";
      break;
  }
  return extra ? `kind=${kind} ${extra}` : `kind=${kind}`;
}

function objectFilterSummary(f) {
  if (!f) return null;
  const c = f.characteristics ?? {};
  const bits = [
    f.kind && f.kind !== "permanent" ? f.kind : null,
    ...(c.types ?? []),
    ...(c.subtypes ?? []),
    ...(c.notTypes ?? []).map((t) => `non-${t}`),
    ...(c.notSubtypes ?? []).map((s) => `non-${s}`),
  ].filter(Boolean);
  return bits.length ? bits.join(" ") : null;
}

function summarize(v) {
  if (v == null) return "null";
  if (typeof v !== "object") return String(v);
  const k = v.kind ?? v.verb;
  try {
    const s = JSON.stringify(v);
    return (k ? `${k} ` : "") + (s.length > 80 ? s.slice(0, 77) + "…" : s);
  } catch {
    return String(v);
  }
}

function leaf(label) {
  return { label, kids: [] };
}

function node(label, kids) {
  return { label, kids: kids.filter(Boolean) };
}

function formatAscii(root, kids) {
  const out = [root];
  walk(kids, "", out);
  return out;
}

function walk(kids, prefix, out) {
  kids.forEach((k, i) => {
    const last = i === kids.length - 1;
    const branch = last ? "└── " : "├── ";
    out.push(prefix + branch + k.label);
    if (k.kids?.length) {
      walk(k.kids, prefix + (last ? "    " : "│   "), out);
    }
  });
}

function esc(s) {
  return String(s).replace(/\|/g, "\\|");
}
