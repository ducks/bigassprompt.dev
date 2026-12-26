# Milestone 2 design questions

A future resolver could verify immutable snapshots and pass ordered
Document values to the existing renderer. Keep source acquisition outside
rendering. A possible bap.lock would pin skill resolution. Cargo.lock and
flake.lock pin development inputs for BAP itself.

- Does content identity cover raw files, normalized bodies or a whole tree?
- How should nested dependencies be ordered, deduplicated and checked for cycles?
- Who authorizes a source, and how should reviewers inspect trust changes?
- What verifies a cache hit, and how should an offline miss be reported?

V1 has no resolver, skill lock or cache.
