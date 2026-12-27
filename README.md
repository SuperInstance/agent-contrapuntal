# agent-contrapuntal

**Species counterpoint as a fleet coordination protocol.**

When multiple agents need to coordinate, they need rules — just as voices in counterpoint need rules to create harmony rather than cacophony. This crate models the five species of counterpoint from Johann Joseph Fux's *Gradus ad Parnassum* as progressively sophisticated coordination levels for multi-agent systems.

## Core Concept

In traditional counterpoint, a **cantus firmus** (fixed melody) is paired with a **counterpoint** voice following strict rules. The result, when done well, is two independent lines that create something greater together than either could alone.

For multi-agent systems, the same principles apply:
- **No parallel fifths** → no redundant agents doing the same thing
- **No parallel octaves** → agents must maintain distinct roles
- **Contrary motion preferred** → agents should move in complementary directions
- **Begin/end with perfect consonance** → coordination starts and ends on stable ground

## The Five Species

| Species | Musical Name | Agent Coordination Level |
|---------|-------------|------------------------|
| I | Note-against-note | Simplest: one action per turn |
| II | Two-against-one | Two actions per partner turn |
| III | Four-against-one | Rich activity per cycle |
| IV | Syncopated | Offset timing, suspension patterns |
| V | Florid | Free combination, maximum expressiveness |

Agents train through these species progressively, leveling up as they demonstrate mastery.

The grader compares the voices note against note for every species; only the rule sets differ. Voices of different lengths, or empty ones, do not pass.

## Key Types

### `Species`
The five coordination levels, ordered by complexity. Each species has different rules, different allowed actions per cycle, and progressively more freedom.

### `Interval` & `IntervalQuality`
Model the "distance" between two agents' actions. Intervals are classified as:
- **Perfect consonance** (unison, fifth, octave) — maximum alignment
- **Imperfect consonance** (thirds, sixths) — good alignment with variety
- **Mild dissonance** (seconds, sevenths) — tension
- **Strong dissonance** (tritone) — conflict

### `ContrapuntalRule`
The constraints that govern agent interaction. Different species apply different rule sets. Rules like `NoParallelFifths` prevent redundant agent behavior, while `PreferContraryMotion` encourages complementary action.

### `VoicePair`
Two agents (voices) engaged in counterpoint. Tracks both the cantus firmus and counterpoint sequences, computes intervals, detects parallel motion, and measures consonance.

### `CounterpointGrade`
Evaluates how well a voice pair follows the rules of its species. Produces a numeric score (0.0–1.0), a letter grade, and detailed per-rule results with penalties.

### `SpeciesProgression`
Tracks an agent's journey through all five species. Agents start at Species I and advance by achieving a threshold score. The progression records attempts, best scores, and promotion history.

## Usage

```rust
use agent_contrapuntal::*;

// Create a voice pair for Species I
let mut pair = VoicePair::new(Species::First);
pair.add_pair(60, 67); // Perfect fifth — good start
pair.add_pair(62, 65); // Minor third — consonant
pair.add_pair(64, 69); // Perfect fifth — consonant

// Evaluate how well the agents coordinate
let grade = CounterpointGrade::evaluate(&pair);
println!("Score: {:.2} ({})", grade.overall_score, grade.letter_grade());

// Train an agent through all five species
let mut progression = SpeciesProgression::with_threshold(0.8);
// ... record grades and watch the agent level up
```

## Design Philosophy

The mapping from music theory to agent coordination isn't arbitrary — it's deeply structural:

1. **Voice independence** maps directly to agent autonomy
2. **Consonance/dissonance** maps to cooperation/conflict metrics
3. **Species progression** maps to skill development pipelines
4. **Counterpoint rules** map to multi-agent constraint satisfaction

This crate treats music theory not as metaphor but as a rigorous mathematical framework for understanding how independent entities can create coherent collective behavior.

## License

MIT
