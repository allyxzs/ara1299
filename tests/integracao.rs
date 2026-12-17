use ara1299::catalogo::CATALOG;
use ara1299::grafico::chart_svg;
use ara1299::nucleo::{normalize, result_json, search, themes};
use ara1299::web::PAGE;

#[test]
fn catalog_has_100_without_gaps() {
    assert_eq!(CATALOG.len(), 100);
    for (i, e) in CATALOG.iter().enumerate() { assert_eq!(e.n, 1200 + i as u32); }
    assert_eq!(CATALOG[0].name, "Gestor de Vendas");
    assert_eq!(CATALOG[99].name, "Central Suprema Trabalho");
}
#[test]
fn theme_counts_sum_to_100() {
    let th = themes();
    assert_eq!(th.iter().map(|t| t.1).sum::<usize>(), 100);
    assert!(th.iter().any(|t| t.0 == "Estoque" && t.1 == 5));
    assert!(th.iter().any(|t| t.0 == "Pequenas Lojas" && t.1 == 4));
    assert!(th.iter().any(|t| t.0 == "Central / Hub" && t.1 == 1));
}
#[test]
fn search_by_term_theme_and_number() {
    assert_eq!(search("estoque", "").len(), 5);
    assert_eq!(search("", "Logística").len(), 5);
    assert_eq!(search("logistica", "").len(), 5); // accent-insensitive
    assert_eq!(search("1277", "").len(), 1);
    assert_eq!(search("reunioes", "Reuniões").len(), 5);
    assert_eq!(search("inexistente-zzz", "").len(), 0);
    assert_eq!(normalize("Reuniões Ç"), "reunioes c");
}
#[test]
fn links_are_github_repos() {
    for e in CATALOG { assert_eq!(e.url(), format!("https://github.com/allyxzs/ara{}", e.n)); }
    let j = result_json("estoque", "");
    assert!(j.contains("\"count\":5") && j.contains("https://github.com/allyxzs/ara1210"));
}
#[test]
fn chart_is_deterministic() {
    assert_eq!(chart_svg(), chart_svg());
    assert!(chart_svg().contains("Estoque"));
}
#[test]
fn page_is_trilingual() {
    for marker in ["data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"",
                   "localStorage.getItem(\"ara1299-lang\")", "localStorage.setItem(\"ara1299-lang\""] {
        assert!(PAGE.contains(marker), "missing {marker}");
    }
    let keys = ["title", "subtitle", "search", "placeholder", "all", "agents", "themes", "showing", "of", "open", "catalog_note", "try_title", "tryhint", "run", "ok", "err", "limits"];
    let en = PAGE.split("\"pt\": {").next().unwrap();
    let pt = PAGE.split("\"pt\": {").nth(1).unwrap().split("\"es\": {").next().unwrap();
    let es = PAGE.split("\"es\": {").nth(1).unwrap();
    for k in keys {
        let pat = format!("\"{}\":", k);
        assert!(en.contains(&pat) && pt.contains(&pat) && es.contains(&pat), "key {k}");
    }
}
#[test]
fn readmes_exist_and_link() {
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let s = std::fs::read_to_string(f).unwrap_or_else(|_| panic!("{f}"));
        assert!(s.contains("README.pt-BR.md") && s.contains("README.es.md") && s.contains("assets/demo.gif"), "{f}");
    }
}
