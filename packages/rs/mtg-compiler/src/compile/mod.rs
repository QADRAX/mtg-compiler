//! Compile orchestration: spine + pattern registry + fallback.
//!
//! Pipeline is typed end-to-end; JSON appears only at API edges.

pub(crate) mod ability_word;
mod effect_text;
mod fallback;
pub(crate) mod keywords_702;
mod opaque;
mod paragraph;
mod patterns;
mod predefined_tokens;
pub mod spine;

pub use effect_text::{parse_effect_text, split_instructions};

use crate::decompile::{can_emit_ability, EmitCtx};
use crate::ir::{Ability, CompileResult, Coverage, CostPatch, GameLine, PlayLine, IR_VERSION};
use crate::oracle::CardOracle;
use crate::Result;

use fallback::raw_clause;
use paragraph::{coalesce_modal_paragraphs, split_paragraphs};
use patterns::{try_match_paragraph, PatternCtx};
use spine::{
    base_costs, empty_cast, empty_play_land, is_instant_or_sorcery, is_land, keyword_abilities,
    parse_type_line,
};

/// Compiles a `CardOracle` into a typed `GameLine` tree.
///
/// Pure w.r.t. I/O: deterministic for a given oracle document.
pub fn compile(card: &CardOracle) -> Result<CompileResult> {
    if let Some(faces) = &card.faces {
        if faces.len() >= 2 {
            return compile_multiface(card, faces);
        }
    }
    compile_face(card, None)
}

/// Compiles one face (or a single-faced card).
fn compile_face(card: &CardOracle, face_index: Option<usize>) -> Result<CompileResult> {
    let parts = parse_type_line(card.type_line.as_deref().unwrap_or(""));
    let mut diagnostics = Vec::new();
    let mut abilities = keyword_abilities(card);
    let mut extra_use = Vec::new();
    let mut cost_patch: Option<CostPatch> = None;

    let paragraphs =
        coalesce_modal_paragraphs(&split_paragraphs(card.oracle_text.as_deref().unwrap_or("")));

    let path = if is_land(&parts) {
        "playLines[0].asPermanent.abilities"
    } else if is_instant_or_sorcery(&parts) {
        "playLines[0].asSpell.abilities"
    } else {
        "playLines[0].asPermanent.abilities"
    };

    let ctx = PatternCtx { card };
    let source_types = parts.types.clone();
    let emit_ctx = EmitCtx {
        source_types: &source_types,
        source_supertypes: &parts.supertypes,
        source_subtypes: &parts.subtypes,
        source_name: Some(card.name.as_str()),
    };
    for para in &paragraphs {
        match try_match_paragraph(para, &ctx) {
            Some((m, diags)) => {
                diagnostics.extend(diags);
                let mut stamped: Vec<_> = m
                    .abilities
                    .into_iter()
                    .map(|a| {
                        if can_emit_ability(&a, &emit_ctx) {
                            a
                        } else {
                            a.with_oracle_paragraph(para.clone())
                        }
                    })
                    .collect();
                let has_recoverable = stamped.iter().any(|a| a.oracle_paragraph().is_some());
                if !has_recoverable
                    && (!stamped.is_empty()
                        || !m.use_lines.is_empty()
                        || m.cost_patch.is_some())
                {
                    // Cost-only paragraphs (Teamwork / This spell costs…) live on Costs —
                    // do not park a KeywordLine sidecar that honest strip would drop.
                    let cost_only = stamped.is_empty()
                        && m.use_lines.is_empty()
                        && m.cost_patch.is_some();
                    if !cost_only && !stamped.iter().any(|a| can_emit_ability(a, &emit_ctx)) {
                        let line = crate::compile::paragraph::strip_reminders(para);
                        if !line.is_empty() {
                            stamped.insert(
                                0,
                                Ability::KeywordLine {
                                    text: line,
                                },
                            );
                        }
                    }
                }
                abilities.extend(stamped);
                extra_use.extend(m.use_lines);
                if let Some(patch) = m.cost_patch {
                    cost_patch = Some(patch);
                }
            }
            None => {
                let (node, diag) = raw_clause(para, card, path);
                abilities.push(node);
                diagnostics.push(diag);
            }
        }
    }

    let mut costs = base_costs(card);
    if let Some(patch) = cost_patch {
        if let Some(additional) = patch.additional {
            costs = costs.with_additional(additional);
        }
        if let Some(reduction) = patch.cost_reduction {
            costs = costs.with_cost_reduction(reduction);
        }
    }

    let mut play_line = if is_land(&parts) {
        empty_play_land(card, &parts, abilities, face_index)
    } else {
        empty_cast(card, &parts, abilities, costs, face_index)
    };

    if let Some(idx) = face_index {
        play_line.set_face_index(idx);
    }

    diagnostics.extend(opaque::collect_opaque(&play_line, &card.oracle_key));

    let coverage = Coverage::from_abilities(play_line.ability_slice());
    let use_lines = if extra_use.is_empty() {
        None
    } else {
        Some(extra_use)
    };

    let graph = GameLine {
        ir_version: IR_VERSION.into(),
        oracle_key: card.oracle_key.clone(),
        name: Some(card.name.clone()),
        layout: card.layout.clone(),
        type_line: card.type_line.clone(),
        color_identity: card.color_identity.clone(),
        keywords: card.keywords.clone(),
        play_lines: vec![play_line],
        use_lines,
        diagnostics: if diagnostics.is_empty() {
            None
        } else {
            Some(diagnostics.clone())
        },
        coverage: Some(coverage.clone()),
    };

    Ok(CompileResult {
        graph,
        diagnostics,
        coverage: Some(coverage),
    })
}

/// Compiles each face of a multiface card into separate play lines.
fn compile_multiface(
    card: &CardOracle,
    faces: &[crate::oracle::CardFace],
) -> Result<CompileResult> {
    let mut all_play: Vec<PlayLine> = Vec::new();
    let mut all_diag = Vec::new();
    let mut use_acc = Vec::new();
    for (i, face) in faces.iter().enumerate() {
        let face_card = CardOracle::from_face(card, face);
        let mut r = compile_face(&face_card, Some(i))?;
        all_diag.append(&mut r.diagnostics);
        if let Some(u) = r.graph.use_lines.take() {
            use_acc.extend(u);
        }
        all_play.extend(r.graph.play_lines);
    }
    let coverage = Coverage::multiface_placeholder();
    Ok(CompileResult {
        graph: GameLine {
            ir_version: IR_VERSION.into(),
            oracle_key: card.oracle_key.clone(),
            name: Some(card.name.clone()),
            layout: card.layout.clone(),
            type_line: card.type_line.clone(),
            color_identity: card.color_identity.clone(),
            keywords: card.keywords.clone(),
            play_lines: all_play,
            use_lines: if use_acc.is_empty() {
                None
            } else {
                Some(use_acc)
            },
            diagnostics: if all_diag.is_empty() {
                None
            } else {
                Some(all_diag.clone())
            },
            coverage: Some(coverage.clone()),
        },
        diagnostics: all_diag,
        coverage: Some(coverage),
    })
}

/// Best-effort decompile toward CardOracle fields.
pub fn decompile(graph: &GameLine) -> Result<CardOracle> {
    crate::decompile::decompile(graph)
}
