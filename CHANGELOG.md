# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project uses
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## 0.1.8 - 2026-12-15

### Changed

- Bump crate and internal dependency versions for release consistency.

## 0.1.3 - 2026-12-15

### Changed

- Update crate dependencies (lockfile refresh).

## 0.1.2 - 2026-12-13

### Added

- Consumer integration surface for modifiers: `ModifierId`, `HasCatalogModifier`,
  `MODIFIER_TABLE`, `MODIFIER_COLUMN`, and `modifier_column`.
- `Catalog::find_modifier_by_id`, `Catalog::modifier_for`, and `Catalog::modifiers_by_ids`.

## 0.1.0 - 2026-12-11

### Added

- Initial package scaffold from the `everything-laravel-rust` template.
- Item, product, variant, modifier, and price models with the `Catalog` service: ledger-key rules per stock mode, price resolution by specificity and window, and menu building.
