//! Micro test of Tuning::wedge_depth_k (visual_defects.md 5, thin bodies). On
//! scenarios/tests/thin_column.json four battalion columns of 690 men (nine ranks of 1 m, files of
//! 0.65 m: 50 x 9 m; Reglement du 1er aout 1791, drill_manuals_1791_1792.md 2.3) stand one behind
//! another, each 4 m into the next, the middle two wedged; a fifth marches 400 m and loses 30% of
//! its men on the way (applied here). Each column must keep at least half its ranks (one doubling of
//! the front at most, Asclepiodotus, Tactics 10.17-18) and no more than twice its frontage
//! throughout, and its losses must come off its files: at the end it stands its nine ranks deep.

fn run(k: f32) -> (f32, f32, f32, f32, f32) {
    let p = concat!(env!("CARGO_MANIFEST_DIR"), "/../../scenarios/tests/thin_column.json");
    let mut w = battlesim::World::from_json(&std::fs::read_to_string(p).unwrap()).unwrap();
    w.tun.wedge_depth_k = k;
    let ia = w.els.iter().position(|e| e.name == "Column M").unwrap();
    let cols: Vec<usize> = w.els.iter().enumerate().filter(|(_, e)| e.name.starts_with("Column")).map(|(i, _)| i).collect();
    let (mut min_d, mut max_wr) = (f32::MAX, 0.0f32);
    while !w.ended && w.t < 360.0 {
        w.step();
        // losses on the march: 0.2% of the marching column's men a tick, 30% in all by the end
        if w.t < 360.0 {
            let e = &mut w.els[ia];
            e.men *= 0.998;
        }
        for &i in &cols {
            let e = &w.els[i];
            if e.form_left > 0.0 || e.state.fleeing() {
                continue;
            }
            min_d = min_d.min(e.depth);
            // frontage against the column's own: men / 9 ranks x 0.65 m
            max_wr = max_wr.max(e.width / (e.men / 9.0 * 0.65));
        }
    }
    let a = &w.els[ia];
    (min_d, max_wr, a.depth, a.men, 1300.0 - a.pos.y)
}

#[test]
fn wedged_columns_keep_their_ranks() {
    let (d1, wr1, ad1, m1, go1) = run(1.0);
    let (d0, wr0, ad0, m0, _) = run(0.0);
    eprintln!("wedge_depth_k 1: min depth {d1:.2} max width/own {wr1:.2}, M at end {ad1:.2} m deep, {m1:.0} men, marched {go1:.0} m");
    eprintln!("wedge_depth_k 0: min depth {d0:.2} max width/own {wr0:.2}, M at end {ad0:.2} m deep, {m0:.0} men");
    assert!(d0 < 4.5, "without the switch the wedged columns thin below half their ranks: {d0} m");
    assert!(go1 > 200.0, "the column marched: {go1} m");
    assert!(d1 >= 4.5 - 1e-3, "a column of nine ranks thinned below half its ranks: {d1} m");
    assert!(wr1 <= 2.0 + 0.05, "a column spread past twice its frontage: x{wr1}");
    assert!(m1 < 0.8 * 690.0, "the losses were applied: {m1}");
    assert!((ad1 - 9.0).abs() < 0.5, "losses came off the ranks, not the files: {ad1} m deep");
}
