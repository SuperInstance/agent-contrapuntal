# Changelog

## 0.2.0

- Parallel unisons are caught wherever they occur, and no longer counted as parallel octaves.
- Voices of different lengths, or empty, fail the grade instead of panicking or passing.
- Extreme pitch numbers no longer overflow.
- `record_grade` ignores a grade for another species and keeps the best score.
