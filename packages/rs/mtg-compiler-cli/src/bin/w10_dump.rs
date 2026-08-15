fn main() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../fixtures/corpora/data/sets/msh/cards.jsonl");
    let text = std::fs::read_to_string(&root).unwrap();
    for want in [
        "Political Triumph",
        "S.H.I.E.L.D. Flying Car",
        "Swordsman, Sharp Scoundrel",
        "The Mighty Thor, Jane Foster",
        "Wiccan, Rising Magician",
    ] {
        for line in text.lines() {
            let raw: serde_json::Value = serde_json::from_str(line).unwrap();
            let Some(card) = mtg_compiler::scryfall_to_oracle(&raw) else { continue };
            if card.name != want { continue; }
            let report = mtg_compiler::honest_ok(&card).unwrap();
            let c = mtg_compiler::compile(&card).unwrap();
            let a = mtg_compiler::normalize_oracle(&card);
            let deco = mtg_compiler::decompile(&c.graph).unwrap();
            let b = mtg_compiler::normalize_oracle(&deco);
            let st = mtg_compiler::strip_recoverable_text(&c.graph);
            let d2 = mtg_compiler::decompile(&st).unwrap();
            let b2 = mtg_compiler::normalize_oracle(&d2);
            println!("=== {} ok={} {:?} ===", card.name, report.ok, report.reasons);
            println!("IN : {:?}", a.oracle_text);
            println!("OUT: {:?}", b.oracle_text);
            println!("STR: {:?}", b2.oracle_text);
            println!("{}", serde_json::to_string_pretty(&c.graph.play_lines).unwrap().chars().take(2500).collect::<String>());
            println!();
        }
    }
}
