//! Building risk core: weighted risk per system, level, dominant system, actions.
#[derive(Debug, Clone, PartialEq)]
pub struct Building { pub name: String, pub floors: f64, pub occupancy: f64,
    pub fire: f64, pub electrical: f64, pub structural: f64, pub hydraulic: f64 }
#[derive(Debug, Clone, PartialEq)]
pub struct Assessment { pub name: String, pub floors: f64, pub occupancy: f64,
    pub fire: f64, pub electrical: f64, pub structural: f64, pub hydraulic: f64,
    pub overall: f64, pub level: &'static str, pub dominant: &'static str,
    pub actions: Vec<&'static str> }
#[derive(Debug, Clone, PartialEq)]
pub struct Summary { pub ranking: Vec<Assessment>, pub count: usize,
    pub mean_overall: f64, pub high: usize, pub worst: String }
pub fn level(v: f64) -> &'static str {
    if v >= 7.5 { "critical" } else if v >= 5.5 { "high" }
    else if v >= 3.5 { "moderate" } else { "low" }
}
fn actions_for(b: &Building) -> Vec<&'static str> {
    let mut a = Vec::new();
    if b.fire >= 5.5 { a.extend(["test_alarms","clear_exits","service_extinguishers"]); }
    else if b.fire >= 3.5 { a.push("test_alarms"); }
    if b.electrical >= 5.5 { a.extend(["thermography","replace_breakers","label_panels"]); }
    else if b.electrical >= 3.5 { a.push("label_panels"); }
    if b.structural >= 5.5 { a.extend(["structural_survey","monitor_cracks","restrict_loads"]); }
    else if b.structural >= 3.5 { a.push("monitor_cracks"); }
    if b.hydraulic >= 5.5 { a.extend(["find_leaks","service_pumps","test_valves"]); }
    else if b.hydraulic >= 3.5 { a.push("test_valves"); }
    if a.is_empty() { a.push("keep_routine"); }
    a
}
pub fn assess(buildings: &[Building]) -> Result<Summary, String> {
    if buildings.is_empty() { return Err("no buildings".into()); }
    let mut ranking = Vec::new();
    for b in buildings {
        for (k, v) in [("fire",b.fire),("electrical",b.electrical),("structural",b.structural),("hydraulic",b.hydraulic)] {
            if !(0.0..=10.0).contains(&v) { return Err(format!("{} score out of 0-10 for {}", k, b.name)); }
        }
        if b.floors < 1.0 || b.occupancy < 0.0 { return Err(format!("invalid floors/occupancy for {}", b.name)); }
        // Exposure: taller, busier buildings amplify the same defect scores.
        let exposure = 1.0 + (b.floors.min(30.0) / 30.0) * 0.08 + (b.occupancy.min(1000.0) / 1000.0) * 0.07;
        let base = b.fire*0.34 + b.electrical*0.26 + b.structural*0.25 + b.hydraulic*0.15;
        let overall = (base * exposure).min(10.0);
        let dominant = [("fire",b.fire),("electrical",b.electrical),("structural",b.structural),("hydraulic",b.hydraulic)]
            .into_iter().max_by(|a,c| a.1.partial_cmp(&c.1).unwrap()).unwrap().0;
        ranking.push(Assessment { name: b.name.clone(), floors: b.floors, occupancy: b.occupancy,
            fire: b.fire, electrical: b.electrical, structural: b.structural, hydraulic: b.hydraulic,
            overall, level: level(overall), dominant, actions: actions_for(b) });
    }
    ranking.sort_by(|a,c| c.overall.partial_cmp(&a.overall).unwrap());
    let mean = ranking.iter().map(|a| a.overall).sum::<f64>() / ranking.len() as f64;
    let high = ranking.iter().filter(|a| a.overall >= 5.5).count();
    let worst = ranking[0].name.clone();
    Ok(Summary { count: ranking.len(), ranking, mean_overall: mean, high, worst })
}
pub fn demo_buildings() -> Vec<Building> { vec![
    Building{name:"Torre Aurora".into(),floors:18.0,occupancy:420.0,fire:8.2,electrical:6.4,structural:4.1,hydraulic:5.7},
    Building{name:"Ed. Ipê".into(),floors:9.0,occupancy:160.0,fire:5.9,electrical:7.1,structural:3.2,hydraulic:4.4},
    Building{name:"Cond. Lago".into(),floors:12.0,occupancy:300.0,fire:3.8,electrical:3.1,structural:6.8,hydraulic:6.1},
    Building{name:"Casa Verde".into(),floors:3.0,occupancy:24.0,fire:2.2,electrical:2.6,structural:1.8,hydraulic:2.9},
]}
pub fn summary_json(s: &Summary) -> String {
    let esc = crate::json::escape;
    let rows: Vec<String> = s.ranking.iter().map(|a| format!(
        "{{\"name\":\"{}\",\"floors\":{:.0},\"occupancy\":{:.0},\"fire\":{:.1},\"electrical\":{:.1},\"structural\":{:.1},\"hydraulic\":{:.1},\"overall\":{:.2},\"level\":\"{}\",\"dominant\":\"{}\",\"actions\":[{}]}}",
        esc(&a.name), a.floors, a.occupancy, a.fire, a.electrical, a.structural, a.hydraulic,
        a.overall, a.level, a.dominant,
        a.actions.iter().map(|x| format!("\"{}\"", x)).collect::<Vec<_>>().join(","))).collect();
    format!("{{\"count\":{},\"mean_overall\":{:.2},\"high\":{},\"worst\":\"{}\",\"ranking\":[{}]}}",
        s.count, s.mean_overall, s.high, esc(&s.worst), rows.join(","))
}
