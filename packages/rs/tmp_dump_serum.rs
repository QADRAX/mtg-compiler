fn main() {
  let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/corpora/data/sets/msh/cards.jsonl");
  let text = std::fs::read_to_string(&root).unwrap();
  for line in text.lines().filter(|l| !l.trim().is_empty()) {
    let raw: serde_json::Value = serde_json::from_str(line).unwrap();
    let Some(card) = mtg_compiler::scryfall_to_oracle(&raw) else { continue };
    if card.name != "Super-Soldier Serum" { continue; }
    let compiled = mtg_compiler::compile(&card).unwrap();
    println!("{}", serde_json::to_string_pretty(&compiled.graph.abilities).unwrap());
  }
}
