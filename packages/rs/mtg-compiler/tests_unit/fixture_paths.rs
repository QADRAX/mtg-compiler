use super::*;
use std::fs;

#[test]
fn discovers_core_and_set_fixtures() {
    let tmp = std::env::temp_dir().join(format!("mtg-fix-paths-{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(tmp.join("core/shock")).unwrap();
    fs::write(tmp.join("core/shock/oracle.json"), "{}").unwrap();
    fs::create_dir_all(tmp.join("sets/msh/alien-invasion")).unwrap();
    fs::write(tmp.join("sets/msh/alien-invasion/oracle.json"), "{}").unwrap();

    let found = discover_fixtures(&tmp).unwrap();
    assert_eq!(found.len(), 2);
    let shock = found.iter().find(|f| f.slug == "shock").unwrap();
    assert!(shock.set_code.is_none());
    let alien = found.iter().find(|f| f.slug == "alien-invasion").unwrap();
    assert_eq!(alien.set_code.as_deref(), Some("msh"));

    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn duplicate_slug_errors() {
    let tmp = std::env::temp_dir().join(format!("mtg-fix-dup-{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(tmp.join("core/shock")).unwrap();
    fs::write(tmp.join("core/shock/oracle.json"), "{}").unwrap();
    fs::create_dir_all(tmp.join("sets/msh/shock")).unwrap();
    fs::write(tmp.join("sets/msh/shock/oracle.json"), "{}").unwrap();
    let err = discover_fixtures(&tmp).unwrap_err();
    assert!(err.to_string().contains("duplicate"));
    let _ = fs::remove_dir_all(&tmp);
}
