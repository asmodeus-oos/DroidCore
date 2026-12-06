# Debloat Center and Package Intelligence (8)

Implemented in `crates/debloat-engine` and `apps/macos` (`Features/Debloat`).

## Catalog (8.1)

- Catalog schema with identity key, manufacturer/firmware matching, API compatibility,
  category taxonomy, risk/recommendation scales, evidence, versioning, reviewer metadata.
- Provenance required for nontrivial recommendations.

## Risk and recommendation (8.2)

- Classification: essential, recommended-keep, optional, bloatware, unknown, advanced.
- Matching by manufacturer, firmware, Android API; dependency/hardware roles.
- Confidence lowered for incomplete profile matching.
- Unknown packages are never inferred safe; recommendations are explainable with evidence.

## Workflow (8.3)

- Scan inventory, identify profile, match catalog, display unmatched packages.
- Cleaning levels (conservative/moderate/aggressive), preview, dry-run, confirmation.
- Sequential execution with verification and post-operation report + rollback instructions.

## Presets (8.4)

- Preset model with device/firmware scope and package actions.
- Validation against current device, missing/changed package detection, preview before apply.

## Acceptance

- Every recommendation explainable; unknown not auto-safe; preset requires compatibility validation; before/after inventory retained.
