use ara1083::grafico::demo_chart;
use ara1083::json::parse_buildings;
use ara1083::nucleo::{assess, demo_buildings, level, summary_json, Building};
use ara1083::web::PAGE;
#[test] fn demo_ranks_worst_first() {
    let s = assess(&demo_buildings()).unwrap();
    assert_eq!(s.count, 4); assert_eq!(s.worst, "Torre Aurora");
    assert!(s.ranking[0].overall > s.ranking[3].overall);
    assert_eq!(s.ranking[0].dominant, "fire");
    assert!(s.ranking[0].actions.contains(&"clear_exits"));
}
#[test] fn exposure_amplifies() {
    let mk = |floors, occ| Building{name:"X".into(),floors,occupancy:occ,fire:5.0,electrical:5.0,structural:5.0,hydraulic:5.0};
    let small = assess(&[mk(2.0, 10.0)]).unwrap().ranking[0].overall;
    let big = assess(&[mk(30.0, 1000.0)]).unwrap().ranking[0].overall;
    assert!(big > small);
}
#[test] fn levels_and_validation() {
    assert_eq!(level(8.0), "critical"); assert_eq!(level(6.0), "high");
    assert_eq!(level(4.0), "moderate"); assert_eq!(level(1.0), "low");
    let bad = Building{name:"B".into(),floors:1.0,occupancy:0.0,fire:11.0,electrical:0.0,structural:0.0,hydraulic:0.0};
    assert!(assess(&[bad]).is_err()); assert!(assess(&[]).is_err());
}
#[test] fn parse_and_json() {
    let raw = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/exemplo/predios.json")).unwrap();
    let b = parse_buildings(&raw).unwrap(); assert_eq!(b.len(), 4);
    let j = summary_json(&assess(&b).unwrap());
    assert!(j.contains("\"worst\":\"Torre Aurora\"")); assert!(parse_buildings("{}").is_err());
}
#[test] fn chart_deterministic() {
    assert_eq!(demo_chart(), demo_chart());
    assert!(demo_chart().contains("mean risk per system"));
}
#[test] fn page_trilingual_keys_equal() {
    for marker in ["data-lang=\"en\"","data-lang=\"pt\"","data-lang=\"es\"","localStorage","ara1083-lang","Building Guardian","Guardião de Prédios","Guardián de Edificios"] {
        assert!(PAGE.contains(marker), "missing {}", marker);
    }
    for key in ["{title:\"","subtitle:\"","matrix:\"","actions:\"","limits:\"","fire:\"","electrical:\"","structural:\"","hydraulic:\"","test_alarms:\"","keep_routine:\"","ok:\"","err:\""] {
        assert_eq!(PAGE.matches(key).count(), 3, "key {} must exist in en/pt/es", key);
    }
}
#[test] fn readmes_exist_and_link() {
    let root = env!("CARGO_MANIFEST_DIR");
    for f in ["README.md","README.pt-BR.md","README.es.md"] {
        let t = std::fs::read_to_string(format!("{}/{}", root, f)).unwrap();
        assert!(t.contains("README.pt-BR.md") && t.contains("README.es.md") && t.contains("assets/demo.gif"), "{}", f);
    }
}
