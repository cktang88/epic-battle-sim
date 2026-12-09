//! Micro test of Tuning::win_rec_k: under contact_rec_k 3 the blows a body takes are beyond its
//! officers' help only while it is being driven back (beaten in the last 3 x bout_lull_s); a body at
//! close that is not being driven back recovers as one out of contact (Sabin JRS 90, 2000, p. 15:
//! men 'cut down and driven back face to face' lose heart). World:
//! scenarios/tests/melee_fatigue_lulls.json (equal lines locked head on, never relieved).

fn morale_after(win_rec: f32) -> Vec<(f32, bool)> {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../scenarios/tests/melee_fatigue_lulls.json");
    let src = std::fs::read_to_string(path).unwrap();
    let mut w = battlesim::World::from_json(&src).unwrap();
    w.tun.win_rec_k = win_rec;
    assert!(w.tun.contact_rec_k >= 3.0);
    while w.t < 900.0 {
        w.step();
    }
    let lull = w.tun.bout_lull_s;
    w.els.iter().filter(|e| e.present).map(|e| (e.morale, w.t - e.beaten_t < 3.0 * lull)).collect()
}

#[test]
fn only_the_driven_back_lose_the_blows() {
    let m0 = morale_after(0.0);
    let m1 = morale_after(1.0);
    let not_beaten = |m: &Vec<(f32, bool)>| -> f32 {
        let v: Vec<f32> = m.iter().filter(|x| !x.1).map(|x| x.0).collect();
        v.iter().sum::<f32>() / v.len().max(1) as f32
    };
    let (a, b) = (not_beaten(&m0), not_beaten(&m1));
    eprintln!("after 15 min locked: mean morale of bodies not driven back lately: win_rec_k 0 {a:.3}, 1 {b:.3}; all: {:?} / {:?}", m0, m1);
    assert!(b > a, "a body at close that is not being driven back keeps its heart: {b} vs {a}");
}
