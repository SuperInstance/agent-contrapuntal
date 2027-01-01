//! # agent-contrapuntal
//!
//! Species counterpoint as a fleet coordination protocol. Models five species of
//! counterpoint as coordination levels where agents (voices) learn to interact
//! following musical rules that map cleanly to multi-agent constraints.

use std::fmt;

/// The five species of counterpoint, ordered by increasing complexity.
///
/// Each species represents a more sophisticated level of agent coordination,
/// from simple one-to-one mapping (Species 1) to free-flowing ornamental
/// interaction (Species 5).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Species {
    /// Species 1: Note-against-note — simplest coordination, one action per turn.
    First,
    /// Species 2: Two notes against one — agents can act twice per partner turn.
    Second,
    /// Species 3: Four notes against one — richer agent activity per cycle.
    Third,
    /// Species 4: Syncopated — offset timing, agents act between beats.
    Fourth,
    /// Species 5: Florid — free combination of all prior species.
    Fifth,
}

impl Species {
    /// Returns all species in order from simplest to most complex.
    pub fn all() -> Vec<Species> {
        vec![
            Species::First,
            Species::Second,
            Species::Third,
            Species::Fourth,
            Species::Fifth,
        ]
    }

    /// Returns the maximum number of agent actions per coordination cycle.
    pub fn max_actions_per_cycle(&self) -> usize {
        match self {
            Species::First => 1,
            Species::Second => 2,
            Species::Third => 4,
            Species::Fourth => 2,
            Species::Fifth => 8,
        }
    }

    /// Human-readable description of the species.
    pub fn description(&self) -> &'static str {
        match self {
            Species::First => "Note-against-note: one action per turn, strictest rules",
            Species::Second => "Two-against-one: two actions per partner turn",
            Species::Third => "Four-against-one: four actions per partner turn",
            Species::Fourth => "Syncopated: offset timing, suspension patterns",
            Species::Fifth => "Florid: free combination of all species, maximum expressiveness",
        }
    }
}

impl fmt::Display for Species {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Species::First => write!(f, "Species I (Note-against-note)"),
            Species::Second => write!(f, "Species II (Two-against-one)"),
            Species::Third => write!(f, "Species III (Four-against-one)"),
            Species::Fourth => write!(f, "Species IV (Syncopated)"),
            Species::Fifth => write!(f, "Species V (Florid)"),
        }
    }
}

/// A semitone interval between two pitches, used to evaluate consonance/dissonance.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Interval(pub i32);

impl Interval {
    /// Perfect unison (0 semitones).
    pub const UNISON: Interval = Interval(0);
    /// Minor second (1 semitone).
    pub const MINOR_SECOND: Interval = Interval(1);
    /// Major second (2 semitones).
    pub const MAJOR_SECOND: Interval = Interval(2);
    /// Minor third (3 semitones).
    pub const MINOR_THIRD: Interval = Interval(3);
    /// Major third (4 semitones).
    pub const MAJOR_THIRD: Interval = Interval(4);
    /// Perfect fourth (5 semitones).
    pub const PERFECT_FOURTH: Interval = Interval(5);
    /// Tritone (6 semitones).
    pub const TRITONE: Interval = Interval(6);
    /// Perfect fifth (7 semitones).
    pub const PERFECT_FIFTH: Interval = Interval(7);
    /// Minor sixth (8 semitones).
    pub const MINOR_SIXTH: Interval = Interval(8);
    /// Major sixth (9 semitones).
    pub const MAJOR_SIXTH: Interval = Interval(9);
    /// Minor seventh (10 semitones).
    pub const MINOR_SEVENTH: Interval = Interval(10);
    /// Major seventh (11 semitones).
    pub const MAJOR_SEVENTH: Interval = Interval(11);
    /// Perfect octave (12 semitones).
    pub const OCTAVE: Interval = Interval(12);

    /// Compute the interval between two MIDI pitch values.
    pub fn between(a: i32, b: i32) -> Interval {
        Interval(b.saturating_sub(a).saturating_abs())
    }

    /// Reduce the interval to within one octave (0–11).
    pub fn simplified(&self) -> Interval {
        Interval((self.0.unsigned_abs() % 12) as i32)
    }
}

/// Classification of an interval's consonance or dissonance quality.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IntervalQuality {
    /// Perfect consonance: unison, fifth, octave.
    PerfectConsonance,
    /// Imperfect consonance: major/minor thirds and sixths.
    ImperfectConsonance,
    /// Mild dissonance: perfect fourth (context-dependent), seconds, sevenths.
    MildDissonance,
    /// Strong dissonance: tritone and compound intervals.
    StrongDissonance,
}

impl IntervalQuality {
    /// Classify an interval by its consonance quality.
    pub fn of(interval: Interval) -> IntervalQuality {
        match interval.simplified().0 {
            0 | 7 => IntervalQuality::PerfectConsonance,
            3 | 4 | 8 | 9 => IntervalQuality::ImperfectConsonance,
            1 | 2 | 10 | 11 => IntervalQuality::MildDissonance,
            5 => IntervalQuality::MildDissonance, // fourth is context-dependent
            6 => IntervalQuality::StrongDissonance,
            _ => IntervalQuality::StrongDissonance,
        }
    }

    /// Returns a numeric score from 0.0 (most dissonant) to 1.0 (most consonant).
    pub fn consonance_score(&self) -> f64 {
        match self {
            IntervalQuality::PerfectConsonance => 1.0,
            IntervalQuality::ImperfectConsonance => 0.75,
            IntervalQuality::MildDissonance => 0.35,
            IntervalQuality::StrongDissonance => 0.0,
        }
    }

    /// Whether the interval is considered consonant (perfect or imperfect).
    pub fn is_consonant(&self) -> bool {
        matches!(
            self,
            IntervalQuality::PerfectConsonance | IntervalQuality::ImperfectConsonance
        )
    }
}

impl fmt::Display for IntervalQuality {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            IntervalQuality::PerfectConsonance => write!(f, "Perfect Consonance"),
            IntervalQuality::ImperfectConsonance => write!(f, "Imperfect Consonance"),
            IntervalQuality::MildDissonance => write!(f, "Mild Dissonance"),
            IntervalQuality::StrongDissonance => write!(f, "Strong Dissonance"),
        }
    }
}

/// A rule of counterpoint that constrains agent behavior.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ContrapuntalRule {
    /// No parallel perfect fifths — prevents redundant agent behavior.
    NoParallelFifths,
    /// No parallel octaves — prevents agents from collapsing into identical roles.
    NoParallelOctaves,
    /// No parallel unisons — agents must remain distinct.
    NoParallelUnisons,
    /// No direct (hidden) fifths/octaves — outer voices moving in similar motion
    /// to a perfect consonance.
    NoDirectFifthsOrOctaves,
    /// Contrary motion preferred — agents should move in opposite directions.
    PreferContraryMotion,
    /// Begin with perfect consonance.
    BeginWithPerfectConsonance,
    /// End with perfect consonance.
    EndWithPerfectConsonance,
    /// No melodic tritones in individual agent lines.
    NoMelodicTritones,
    /// Maximum leap size limit (in semitones).
    MaxLeap(i32),
    /// Minimum interval between voices.
    MinVoiceSeparation(i32),
}

impl ContrapuntalRule {
    /// Returns the set of rules applicable to a given species.
    pub fn rules_for_species(species: Species) -> Vec<ContrapuntalRule> {
        let base = vec![
            ContrapuntalRule::NoParallelFifths,
            ContrapuntalRule::NoParallelOctaves,
            ContrapuntalRule::NoParallelUnisons,
            ContrapuntalRule::BeginWithPerfectConsonance,
            ContrapuntalRule::EndWithPerfectConsonance,
        ];
        match species {
            Species::First => {
                let mut rules = base;
                rules.push(ContrapuntalRule::PreferContraryMotion);
                rules.push(ContrapuntalRule::NoMelodicTritones);
                rules
            }
            Species::Second => {
                let mut rules = base;
                rules.push(ContrapuntalRule::PreferContraryMotion);
                rules
            }
            Species::Third => {
                let mut rules = base;
                rules.push(ContrapuntalRule::MaxLeap(5));
                rules
            }
            Species::Fourth => {
                let mut rules = base;
                rules.push(ContrapuntalRule::NoMelodicTritones);
                rules
            }
            Species::Fifth => base,
        }
    }

    /// Returns a human-readable description of the rule.
    pub fn description(&self) -> &'static str {
        match self {
            ContrapuntalRule::NoParallelFifths => {
                "No parallel fifths: agents must not produce the same perfect fifth interval consecutively"
            }
            ContrapuntalRule::NoParallelOctaves => {
                "No parallel octaves: agents must not double at the octave repeatedly"
            }
            ContrapuntalRule::NoParallelUnisons => {
                "No parallel unisons: agents must maintain distinct identities"
            }
            ContrapuntalRule::NoDirectFifthsOrOctaves => {
                "No direct fifths/octaves: outer agents must not converge on perfect intervals via similar motion"
            }
            ContrapuntalRule::PreferContraryMotion => {
                "Prefer contrary motion: agents should move in opposite directions for independence"
            }
            ContrapuntalRule::BeginWithPerfectConsonance => {
                "Begin with perfect consonance: coordination starts from a stable foundation"
            }
            ContrapuntalRule::EndWithPerfectConsonance => {
                "End with perfect consonance: coordination resolves to stability"
            }
            ContrapuntalRule::NoMelodicTritones => {
                "No melodic tritones: individual agent paths must avoid the augmented fourth"
            }
            ContrapuntalRule::MaxLeap(_) => {
                "Maximum leap: individual agent steps are bounded in range"
            }
            ContrapuntalRule::MinVoiceSeparation(_) => {
                "Minimum voice separation: agents must maintain a minimum distance"
            }
        }
    }
}

/// A pair of voices (agents) engaged in counterpoint.
#[derive(Debug, Clone, PartialEq)]
pub struct VoicePair {
    /// The cantus firmus (leading voice/agent).
    pub cantus_firmus: Vec<i32>,
    /// The counterpoint (responding voice/agent).
    pub counterpoint: Vec<i32>,
    /// The species being practiced.
    pub species: Species,
}

impl VoicePair {
    /// Create a new voice pair for a given species.
    pub fn new(species: Species) -> Self {
        VoicePair {
            cantus_firmus: Vec::new(),
            counterpoint: Vec::new(),
            species,
        }
    }

    /// Create a voice pair from existing note sequences.
    pub fn from_notes(cantus_firmus: Vec<i32>, counterpoint: Vec<i32>, species: Species) -> Self {
        VoicePair {
            cantus_firmus,
            counterpoint,
            species,
        }
    }

    /// Add a simultaneous pair of notes.
    pub fn add_pair(&mut self, cf_note: i32, cp_note: i32) {
        self.cantus_firmus.push(cf_note);
        self.counterpoint.push(cp_note);
    }

    /// Compute intervals at each position.
    pub fn intervals(&self) -> Vec<Interval> {
        self.cantus_firmus
            .iter()
            .zip(self.counterpoint.iter())
            .map(|(&cf, &cp)| Interval::between(cf, cp))
            .collect()
    }

    /// Check for parallel motion at consecutive positions.
    pub fn parallel_intervals(&self) -> Vec<(usize, Interval, Interval)> {
        let intervals = self.intervals();
        let mut parallels = Vec::new();
        for i in 1..intervals.len() {
            if self.cantus_firmus[i] != self.cantus_firmus[i - 1]
                && self.counterpoint[i] != self.counterpoint[i - 1]
            {
                let same_dir_cf = direction(&self.cantus_firmus, i);
                let same_dir_cp = direction(&self.counterpoint, i);
                if same_dir_cf == same_dir_cp && same_dir_cf != 0 {
                    parallels.push((i, intervals[i - 1], intervals[i]));
                }
            }
        }
        parallels
    }

    /// Check for contrary motion between two positions.
    pub fn is_contrary_at(&self, index: usize) -> bool {
        if index == 0 || index >= self.len() {
            return false;
        }
        let cf_dir = direction(&self.cantus_firmus, index);
        let cp_dir = direction(&self.counterpoint, index);
        cf_dir != 0 && cp_dir != 0 && cf_dir != cp_dir
    }

    /// Count positions with contrary motion.
    pub fn contrary_motion_count(&self) -> usize {
        (1..self.len()).filter(|&i| self.is_contrary_at(i)).count()
    }

    /// Length of the voice pair (number of note pairs).
    pub fn len(&self) -> usize {
        self.cantus_firmus.len().min(self.counterpoint.len())
    }

    /// Whether the voice pair is empty.
    pub fn is_empty(&self) -> bool {
        self.cantus_firmus.is_empty() || self.counterpoint.is_empty()
    }

    /// Get the interval at a specific position.
    pub fn interval_at(&self, index: usize) -> Option<Interval> {
        if index < self.cantus_firmus.len() && index < self.counterpoint.len() {
            Some(Interval::between(
                self.cantus_firmus[index],
                self.counterpoint[index],
            ))
        } else {
            None
        }
    }

    /// Check if all positions use consonant intervals.
    pub fn all_consonant(&self) -> bool {
        self.intervals()
            .iter()
            .all(|iv| IntervalQuality::of(*iv).is_consonant())
    }

    /// Compute the average consonance score across all positions.
    pub fn average_consonance(&self) -> f64 {
        if self.is_empty() {
            return 0.0;
        }
        let intervals = self.intervals();
        let total: f64 = intervals
            .iter()
            .map(|iv| IntervalQuality::of(*iv).consonance_score())
            .sum();
        total / intervals.len() as f64
    }
}

/// -1, 0 or 1: how `line` moves into `index`.
fn direction(line: &[i32], index: usize) -> i32 {
    line[index].cmp(&line[index - 1]) as i32
}

/// A grade evaluating how well a voice pair follows counterpoint rules.
#[derive(Debug, Clone, PartialEq)]
pub struct CounterpointGrade {
    /// Scores for each rule (rule name, passed, penalty).
    pub rule_results: Vec<(String, bool, f64)>,
    /// Overall score from 0.0 to 1.0.
    pub overall_score: f64,
    /// The species under which the pair was evaluated.
    pub species: Species,
}

impl CounterpointGrade {
    /// Evaluate a voice pair against the rules of its species.
    pub fn evaluate(pair: &VoicePair) -> Self {
        let rules = ContrapuntalRule::rules_for_species(pair.species);
        let mut rule_results = Vec::new();
        let mut total_penalty = 0.0;

        for rule in &rules {
            let (passed, penalty) = Self::check_rule(rule, pair);
            rule_results.push((format!("{:?}", rule), passed, penalty));
            if !passed {
                total_penalty += penalty;
            }
        }

        // Voices are compared note against note: without a note for every
        // note there is nothing to pass.
        if pair.is_empty() || pair.cantus_firmus.len() != pair.counterpoint.len() {
            rule_results.push(("EqualNonEmptyVoices".to_string(), false, 2.0));
            total_penalty += 2.0;
        }

        // Base score from consonance
        let consonance = pair.average_consonance();
        // Penalty factor (each violation reduces score)
        let penalty_factor = 1.0 / (1.0 + total_penalty);
        let overall_score = (consonance * penalty_factor).clamp(0.0, 1.0);

        CounterpointGrade {
            rule_results,
            overall_score,
            species: pair.species,
        }
    }

    fn check_rule(rule: &ContrapuntalRule, pair: &VoicePair) -> (bool, f64) {
        match rule {
            ContrapuntalRule::NoParallelFifths => {
                let parallels = pair.parallel_intervals();
                let has_parallel_fifths = parallels
                    .iter()
                    .any(|&(_, a, b)| a.simplified().0 == 7 && b.simplified().0 == 7);
                (
                    !has_parallel_fifths,
                    if has_parallel_fifths { 2.0 } else { 0.0 },
                )
            }
            ContrapuntalRule::NoParallelOctaves => {
                let parallels = pair.parallel_intervals();
                let has_parallel_octaves = parallels
                    .iter()
                    // A unison is not an octave; it has its own rule.
                    .any(|&(_, a, b)| {
                        let octave = |iv: Interval| iv.0 != 0 && iv.simplified().0 == 0;
                        octave(a) && octave(b)
                    });
                (
                    !has_parallel_octaves,
                    if has_parallel_octaves { 2.0 } else { 0.0 },
                )
            }
            ContrapuntalRule::NoParallelUnisons => {
                let parallels = pair.parallel_intervals();
                let has_parallel_unisons = parallels.iter().any(|&(_, a, b)| a.0 == 0 && b.0 == 0);
                (
                    !has_parallel_unisons,
                    if has_parallel_unisons { 2.0 } else { 0.0 },
                )
            }
            ContrapuntalRule::NoDirectFifthsOrOctaves => {
                // Simplified check: last interval is a perfect consonance reached by similar motion
                if pair.len() >= 2 {
                    let last = pair.len() - 1;
                    let last_iv = pair.interval_at(last).unwrap();
                    let simplified = last_iv.simplified().0;
                    if simplified == 0 || simplified == 7 {
                        let cf_dir = direction(&pair.cantus_firmus, last);
                        let cp_dir = direction(&pair.counterpoint, last);
                        if cf_dir == cp_dir && cf_dir != 0 {
                            return (false, 1.5);
                        }
                    }
                }
                (true, 0.0)
            }
            ContrapuntalRule::PreferContraryMotion => {
                if pair.len() < 2 {
                    return (true, 0.0);
                }
                let contrary = pair.contrary_motion_count();
                let total = pair.len() - 1;
                let ratio = contrary as f64 / total as f64;
                (ratio >= 0.4, if ratio < 0.4 { 0.5 } else { 0.0 })
            }
            ContrapuntalRule::BeginWithPerfectConsonance => {
                if let Some(iv) = pair.interval_at(0) {
                    let quality = IntervalQuality::of(iv);
                    (
                        quality == IntervalQuality::PerfectConsonance,
                        if quality != IntervalQuality::PerfectConsonance {
                            1.0
                        } else {
                            0.0
                        },
                    )
                } else {
                    (true, 0.0)
                }
            }
            ContrapuntalRule::EndWithPerfectConsonance => {
                if pair.is_empty() {
                    return (true, 0.0);
                }
                if let Some(iv) = pair.interval_at(pair.len() - 1) {
                    let quality = IntervalQuality::of(iv);
                    (
                        quality == IntervalQuality::PerfectConsonance,
                        if quality != IntervalQuality::PerfectConsonance {
                            1.0
                        } else {
                            0.0
                        },
                    )
                } else {
                    (true, 0.0)
                }
            }
            ContrapuntalRule::NoMelodicTritones => {
                let has_tritone = Self::has_melodic_tritone(&pair.cantus_firmus)
                    || Self::has_melodic_tritone(&pair.counterpoint);
                (!has_tritone, if has_tritone { 1.0 } else { 0.0 })
            }
            ContrapuntalRule::MaxLeap(max) => {
                let exceeds = Self::exceeds_leap(&pair.cantus_firmus, *max)
                    || Self::exceeds_leap(&pair.counterpoint, *max);
                (!exceeds, if exceeds { 0.5 } else { 0.0 })
            }
            ContrapuntalRule::MinVoiceSeparation(min) => {
                let violates = pair.intervals().iter().any(|iv| iv.0 < *min && iv.0 != 0);
                (!violates, if violates { 1.0 } else { 0.0 })
            }
        }
    }

    fn has_melodic_tritone(line: &[i32]) -> bool {
        for i in 1..line.len() {
            if line[i].abs_diff(line[i - 1]) == 6 {
                return true;
            }
        }
        false
    }

    fn exceeds_leap(line: &[i32], max: i32) -> bool {
        for i in 1..line.len() {
            if i64::from(line[i].abs_diff(line[i - 1])) > i64::from(max) {
                return true;
            }
        }
        false
    }

    /// Whether all rules passed.
    pub fn all_passed(&self) -> bool {
        self.rule_results.iter().all(|(_, passed, _)| *passed)
    }

    /// Count of failed rules.
    pub fn failed_count(&self) -> usize {
        self.rule_results.iter().filter(|(_, p, _)| !p).count()
    }

    /// Returns a letter grade.
    pub fn letter_grade(&self) -> char {
        if self.overall_score >= 0.9 {
            'A'
        } else if self.overall_score >= 0.8 {
            'B'
        } else if self.overall_score >= 0.7 {
            'C'
        } else if self.overall_score >= 0.6 {
            'D'
        } else {
            'F'
        }
    }
}

impl fmt::Display for CounterpointGrade {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(
            f,
            "Counterpoint Grade ({}) — Score: {:.2}",
            self.species, self.overall_score
        )?;
        writeln!(
            f,
            "Letter: {} | Failed: {} rules",
            self.letter_grade(),
            self.failed_count()
        )?;
        for (rule, passed, penalty) in &self.rule_results {
            let status = if *passed { "✓" } else { "✗" };
            writeln!(f, "  {} {} (penalty: {:.1})", status, rule, penalty)?;
        }
        Ok(())
    }
}

/// Tracks an agent's progression through the five species of counterpoint.
#[derive(Debug, Clone, PartialEq)]
pub struct SpeciesProgression {
    /// Current species level.
    pub current_species: Species,
    /// Scores achieved at each species level.
    pub scores: std::collections::HashMap<Species, f64>,
    /// Number of attempts at each species.
    pub attempts: std::collections::HashMap<Species, u32>,
    /// Minimum score required to advance (0.0–1.0).
    pub advancement_threshold: f64,
    /// History of promotions.
    pub promotion_history: Vec<(Species, f64)>,
}

impl SpeciesProgression {
    /// Create a new progression starting at Species 1.
    pub fn new() -> Self {
        SpeciesProgression {
            current_species: Species::First,
            scores: std::collections::HashMap::new(),
            attempts: std::collections::HashMap::new(),
            advancement_threshold: 0.8,
            promotion_history: Vec::new(),
        }
    }

    /// Create a progression with a custom advancement threshold.
    pub fn with_threshold(threshold: f64) -> Self {
        SpeciesProgression {
            advancement_threshold: threshold,
            ..Self::new()
        }
    }

    /// Record a grade attempt at the current species.
    /// Returns true if the agent advances to the next species.
    /// A grade for any other species is not recorded.
    pub fn record_grade(&mut self, grade: &CounterpointGrade) -> bool {
        if grade.species != self.current_species {
            return false;
        }
        *self.attempts.entry(self.current_species).or_insert(0) += 1;
        let best = self.scores.entry(self.current_species).or_insert(0.0);
        *best = best.max(grade.overall_score);

        if grade.overall_score >= self.advancement_threshold {
            self.promote()
        } else {
            false
        }
    }

    /// Attempt to promote to the next species level.
    pub fn promote(&mut self) -> bool {
        let score = self
            .scores
            .get(&self.current_species)
            .copied()
            .unwrap_or(0.0);
        match self.current_species {
            Species::First => {
                self.promotion_history.push((Species::First, score));
                self.current_species = Species::Second;
                true
            }
            Species::Second => {
                self.promotion_history.push((Species::Second, score));
                self.current_species = Species::Third;
                true
            }
            Species::Third => {
                self.promotion_history.push((Species::Third, score));
                self.current_species = Species::Fourth;
                true
            }
            Species::Fourth => {
                self.promotion_history.push((Species::Fourth, score));
                self.current_species = Species::Fifth;
                true
            }
            Species::Fifth => {
                if !self.passed_species().contains(&Species::Fifth) {
                    self.promotion_history.push((Species::Fifth, score));
                }
                false // Already at max
            }
        }
    }

    /// Whether the agent has mastered all species.
    pub fn is_master(&self) -> bool {
        self.current_species == Species::Fifth
            && self
                .scores
                .get(&Species::Fifth)
                .map(|&s| s >= self.advancement_threshold)
                .unwrap_or(false)
    }

    /// Get the best score achieved at a given species.
    pub fn best_score(&self, species: Species) -> Option<f64> {
        self.scores.get(&species).copied()
    }

    /// Number of attempts at the current species.
    pub fn current_attempts(&self) -> u32 {
        self.attempts
            .get(&self.current_species)
            .copied()
            .unwrap_or(0)
    }

    /// Which species the agent has passed.
    pub fn passed_species(&self) -> Vec<Species> {
        self.promotion_history.iter().map(|&(s, _)| s).collect()
    }

    /// Progress as a percentage (0–100).
    pub fn progress_percent(&self) -> f64 {
        let level = self.current_species as usize;
        let max = Species::Fifth as usize;
        (level as f64 / max as f64) * 100.0
    }
}

impl Default for SpeciesProgression {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_species_ordering() {
        assert!(Species::First < Species::Second);
        assert!(Species::Second < Species::Third);
        assert!(Species::Third < Species::Fourth);
        assert!(Species::Fourth < Species::Fifth);
    }

    #[test]
    fn test_species_actions_per_cycle() {
        assert_eq!(Species::First.max_actions_per_cycle(), 1);
        assert_eq!(Species::Third.max_actions_per_cycle(), 4);
        assert_eq!(Species::Fifth.max_actions_per_cycle(), 8);
    }

    #[test]
    fn test_species_all_order() {
        let all = Species::all();
        assert_eq!(all.len(), 5);
        assert_eq!(all[0], Species::First);
        assert_eq!(all[4], Species::Fifth);
    }

    #[test]
    fn test_species_display() {
        assert!(format!("{}", Species::First).contains("Note-against-note"));
        assert!(format!("{}", Species::Fifth).contains("Florid"));
    }

    #[test]
    fn test_interval_between() {
        assert_eq!(Interval::between(60, 67), Interval::PERFECT_FIFTH);
        assert_eq!(Interval::between(60, 60), Interval::UNISON);
        assert_eq!(Interval::between(60, 72), Interval::OCTAVE);
        assert_eq!(Interval::between(67, 60), Interval::PERFECT_FIFTH);
    }

    #[test]
    fn test_interval_simplified() {
        assert_eq!(Interval(19).simplified(), Interval(7)); // octave+fifth
        assert_eq!(Interval(24).simplified(), Interval(0)); // two octaves
    }

    #[test]
    fn test_interval_quality_consonance() {
        assert_eq!(
            IntervalQuality::of(Interval::UNISON),
            IntervalQuality::PerfectConsonance
        );
        assert_eq!(
            IntervalQuality::of(Interval::PERFECT_FIFTH),
            IntervalQuality::PerfectConsonance
        );
        assert_eq!(
            IntervalQuality::of(Interval::MAJOR_THIRD),
            IntervalQuality::ImperfectConsonance
        );
        assert_eq!(
            IntervalQuality::of(Interval::TRITONE),
            IntervalQuality::StrongDissonance
        );
        assert_eq!(
            IntervalQuality::of(Interval::MINOR_THIRD),
            IntervalQuality::ImperfectConsonance
        );
        assert_eq!(
            IntervalQuality::of(Interval::MINOR_SECOND),
            IntervalQuality::MildDissonance
        );
    }

    #[test]
    fn test_consonance_scores() {
        assert_eq!(IntervalQuality::PerfectConsonance.consonance_score(), 1.0);
        assert_eq!(
            IntervalQuality::ImperfectConsonance.consonance_score(),
            0.75
        );
        assert!(IntervalQuality::MildDissonance.consonance_score() < 0.5);
        assert_eq!(IntervalQuality::StrongDissonance.consonance_score(), 0.0);
    }

    #[test]
    fn test_is_consonant() {
        assert!(IntervalQuality::PerfectConsonance.is_consonant());
        assert!(IntervalQuality::ImperfectConsonance.is_consonant());
        assert!(!IntervalQuality::MildDissonance.is_consonant());
        assert!(!IntervalQuality::StrongDissonance.is_consonant());
    }

    #[test]
    fn test_rules_for_species() {
        let rules_1 = ContrapuntalRule::rules_for_species(Species::First);
        assert!(rules_1.contains(&ContrapuntalRule::PreferContraryMotion));
        assert!(rules_1.contains(&ContrapuntalRule::NoMelodicTritones));

        let rules_3 = ContrapuntalRule::rules_for_species(Species::Third);
        assert!(rules_3.contains(&ContrapuntalRule::MaxLeap(5)));

        let rules_5 = ContrapuntalRule::rules_for_species(Species::Fifth);
        // Fifth species has only base rules
        assert_eq!(rules_5.len(), 5);
    }

    #[test]
    fn test_rule_description() {
        assert!(ContrapuntalRule::NoParallelFifths
            .description()
            .contains("parallel fifths"));
        assert!(ContrapuntalRule::PreferContraryMotion
            .description()
            .contains("contrary"));
    }

    #[test]
    fn test_voice_pair_new() {
        let pair = VoicePair::new(Species::First);
        assert!(pair.is_empty());
        assert_eq!(pair.species, Species::First);
    }

    #[test]
    fn test_voice_pair_add_and_intervals() {
        let mut pair = VoicePair::new(Species::First);
        pair.add_pair(60, 67); // P5
        pair.add_pair(62, 65); // m3
        pair.add_pair(64, 67); // P4

        assert_eq!(pair.len(), 3);
        let intervals = pair.intervals();
        assert_eq!(intervals[0], Interval::PERFECT_FIFTH);
        assert_eq!(intervals[1], Interval::MINOR_THIRD);
    }

    #[test]
    fn test_voice_pair_consonance() {
        // All consonant: C-E (M3), D-F (m3), E-G (m3)
        let good = VoicePair::from_notes(vec![60, 62, 64], vec![64, 65, 67], Species::First);
        assert!(good.all_consonant());
        assert!(good.average_consonance() > 0.7);

        // Dissonant: C-C# (m2)
        let bad = VoicePair::from_notes(vec![60, 60], vec![61, 66], Species::First);
        assert!(!bad.all_consonant());
    }

    #[test]
    fn test_contrary_motion() {
        // Contrary: CF goes up (60→62), CP goes down (67→65)
        let mut pair = VoicePair::new(Species::First);
        pair.add_pair(60, 67);
        pair.add_pair(62, 65);
        assert!(pair.is_contrary_at(1));
        assert_eq!(pair.contrary_motion_count(), 1);

        // Similar motion: both go up
        let mut similar = VoicePair::new(Species::First);
        similar.add_pair(60, 64);
        similar.add_pair(62, 66);
        assert!(!similar.is_contrary_at(1));
    }

    #[test]
    fn test_parallel_intervals_detection() {
        // Parallel fifths: both intervals are P5 and motion is similar
        let pair = VoicePair::from_notes(
            vec![60, 62], // C → D
            vec![67, 69], // G → A (both up, P5 → P5)
            Species::First,
        );
        let parallels = pair.parallel_intervals();
        assert!(!parallels.is_empty());
    }

    #[test]
    fn test_counterpoint_grade_simple_passing() {
        // C-G (P5), D-A (P5) — parallel fifths, should fail
        let failing = VoicePair::from_notes(vec![60, 62], vec![67, 69], Species::First);
        let grade = CounterpointGrade::evaluate(&failing);
        assert!(!grade.all_passed());
        assert!(grade.failed_count() > 0);

        // Good counterpoint: C-G, D-F (P5 then m3, contrary-ish)
        let passing = VoicePair::from_notes(
            vec![60, 62, 64, 62, 60],
            vec![67, 65, 67, 69, 67],
            Species::First,
        );
        let grade = CounterpointGrade::evaluate(&passing);
        // Should have a reasonable score
        assert!(grade.overall_score > 0.0);
    }

    #[test]
    fn test_grade_letter() {
        let grade = CounterpointGrade {
            rule_results: vec![],
            overall_score: 0.95,
            species: Species::First,
        };
        assert_eq!(grade.letter_grade(), 'A');

        let grade_b = CounterpointGrade {
            rule_results: vec![],
            overall_score: 0.82,
            species: Species::First,
        };
        assert_eq!(grade_b.letter_grade(), 'B');

        let grade_f = CounterpointGrade {
            rule_results: vec![],
            overall_score: 0.3,
            species: Species::First,
        };
        assert_eq!(grade_f.letter_grade(), 'F');
    }

    #[test]
    fn test_grade_display() {
        let grade = CounterpointGrade {
            rule_results: vec![("TestRule".into(), true, 0.0)],
            overall_score: 0.85,
            species: Species::Third,
        };
        let s = format!("{}", grade);
        assert!(s.contains("0.85"));
        assert!(s.contains("Species III"));
    }

    #[test]
    fn test_species_progression_new() {
        let prog = SpeciesProgression::new();
        assert_eq!(prog.current_species, Species::First);
        assert!(!prog.is_master());
        assert_eq!(prog.progress_percent(), 0.0);
    }

    #[test]
    fn test_species_progression_advance() {
        let mut prog = SpeciesProgression::with_threshold(0.7);

        // Grade at Species 1 that passes
        let grade1 = CounterpointGrade {
            rule_results: vec![],
            overall_score: 0.85,
            species: Species::First,
        };
        let advanced = prog.record_grade(&grade1);
        assert!(advanced);
        assert_eq!(prog.current_species, Species::Second);
        assert_eq!(prog.passed_species(), vec![Species::First]);
    }

    #[test]
    fn test_species_progression_no_advance_on_low_score() {
        let mut prog = SpeciesProgression::with_threshold(0.8);

        let low_grade = CounterpointGrade {
            rule_results: vec![],
            overall_score: 0.5,
            species: Species::First,
        };
        let advanced = prog.record_grade(&low_grade);
        assert!(!advanced);
        assert_eq!(prog.current_species, Species::First);
        assert_eq!(prog.current_attempts(), 1);
    }

    #[test]
    fn test_species_progression_full_journey() {
        let mut prog = SpeciesProgression::with_threshold(0.7);

        for species in Species::all() {
            let grade = CounterpointGrade {
                rule_results: vec![],
                overall_score: 0.85,
                species,
            };
            prog.record_grade(&grade);
        }

        assert!(prog.is_master());
        assert_eq!(prog.promotion_history.len(), 5);
    }

    #[test]
    fn test_species_progression_best_score() {
        let mut prog = SpeciesProgression::new();

        let grade1 = CounterpointGrade {
            rule_results: vec![],
            overall_score: 0.6,
            species: Species::First,
        };
        prog.record_grade(&grade1);
        assert_eq!(prog.best_score(Species::First), Some(0.6));

        let grade2 = CounterpointGrade {
            rule_results: vec![],
            overall_score: 0.9,
            species: Species::First,
        };
        prog.record_grade(&grade2);
        assert_eq!(prog.best_score(Species::First), Some(0.9));
    }

    #[test]
    fn test_no_melodic_tritone_rule() {
        // Melodic tritone: 60 → 66
        let pair = VoicePair::from_notes(vec![60, 66], vec![67, 67], Species::First);
        let grade = CounterpointGrade::evaluate(&pair);
        assert!(grade
            .rule_results
            .iter()
            .any(|(r, passed, _)| { r.contains("NoMelodicTritones") && !passed }));
    }

    #[test]
    fn test_voice_pair_from_notes() {
        let pair = VoicePair::from_notes(vec![60, 62, 64], vec![64, 65, 67], Species::Second);
        assert_eq!(pair.len(), 3);
        assert_eq!(pair.species, Species::Second);
        assert!(!pair.is_empty());
    }

    #[test]
    fn test_empty_voice_pair_intervals() {
        let pair = VoicePair::new(Species::First);
        assert!(pair.intervals().is_empty());
        assert_eq!(pair.average_consonance(), 0.0);
    }

    #[test]
    fn test_parallel_octaves() {
        // Parallel octaves: both voices move in same direction by same amount
        let pair = VoicePair::from_notes(
            vec![60, 62],
            vec![72, 74], // octave above, same motion
            Species::First,
        );
        let grade = CounterpointGrade::evaluate(&pair);
        assert!(grade
            .rule_results
            .iter()
            .any(|(r, passed, _)| { r.contains("NoParallelOctaves") && !passed }));
    }

    #[test]
    fn test_begin_end_with_perfect_consonance() {
        // Bad: starts with M3 (imperfect), ends with m3 (imperfect)
        let pair = VoicePair::from_notes(vec![60, 62, 64], vec![64, 65, 67], Species::First);
        let grade = CounterpointGrade::evaluate(&pair);
        assert!(grade
            .rule_results
            .iter()
            .any(|(r, passed, _)| { r.contains("BeginWithPerfectConsonance") && !passed }));
    }

    #[test]
    fn test_progress_percent() {
        let mut prog = SpeciesProgression::new();
        assert_eq!(prog.progress_percent(), 0.0);

        prog.current_species = Species::Third;
        assert!(prog.progress_percent() > 0.0);
        assert!(prog.progress_percent() < 100.0);

        prog.current_species = Species::Fifth;
        assert_eq!(prog.progress_percent(), 100.0);
    }
}
