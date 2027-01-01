use agent_contrapuntal::*;

fn grade(cf: &[i32], cp: &[i32]) -> CounterpointGrade {
    CounterpointGrade::evaluate(&VoicePair::from_notes(
        cf.to_vec(),
        cp.to_vec(),
        Species::First,
    ))
}
fn failed(g: &CounterpointGrade, rule: &str) -> bool {
    g.rule_results
        .iter()
        .any(|(n, passed, _)| n == rule && !passed)
}

#[test]
fn parallel_rules_match_a_plain_check_of_every_step() {
    let mut seed = 17u64;
    let mut rnd = |n: u64| {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        (seed >> 33) % n
    };
    for _ in 0..4000 {
        let n = 2 + rnd(3) as usize;
        let cf: Vec<i32> = (0..n).map(|_| 60 + rnd(4) as i32).collect();
        let cp: Vec<i32> = (0..n)
            .map(|i| cf[i] + [0, 0, 7, 12, 3][rnd(5) as usize])
            .collect();
        let (mut unison, mut octave) = (false, false);
        for i in 1..n {
            let up = cf[i] > cf[i - 1] && cp[i] > cp[i - 1];
            let down = cf[i] < cf[i - 1] && cp[i] < cp[i - 1];
            let (a, b) = ((cp[i - 1] - cf[i - 1]).abs(), (cp[i] - cf[i]).abs());
            unison |= (up || down) && a == 0 && b == 0;
            octave |= (up || down) && a > 0 && b > 0 && a % 12 == 0 && b % 12 == 0;
        }
        let g = grade(&cf, &cp);
        assert_eq!(failed(&g, "NoParallelUnisons"), unison, "{cf:?} {cp:?}");
        assert_eq!(failed(&g, "NoParallelOctaves"), octave, "{cf:?} {cp:?}");
    }
}

#[test]
fn unequal_or_empty_voices_fail_without_panicking() {
    let g = grade(&[60, 62, 64], &[67, 65]);
    assert!(!g.all_passed());
    assert!(!grade(&[], &[]).all_passed());
}

#[test]
fn extreme_pitches_do_not_overflow() {
    let g = grade(&[i32::MIN, i32::MAX], &[i32::MAX, i32::MIN]);
    assert!(g.overall_score <= 1.0);
}

#[test]
fn a_grade_only_counts_for_its_own_species() {
    let g = grade(&[60, 62, 60], &[67, 65, 67]);
    let mut p = SpeciesProgression::with_threshold(0.0);
    assert!(p.record_grade(&g));
    assert!(!p.record_grade(&g));
    assert_eq!(p.current_species, Species::Second);
    assert_eq!(p.current_attempts(), 0);
}
