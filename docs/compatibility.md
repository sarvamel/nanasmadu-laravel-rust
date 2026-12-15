# Compatibility

Version evidence for `nanasmadu-laravel` 0.1.8 at commit `6a9411f` (2026-12-15 audit).

## Versions

| Item | Value | Source |
| --- | --- | --- |
| Package | `nanasmadu-laravel` 0.1.8 | `Cargo.toml:1-3` |
| Library | `nanasmadu_laravel` | `Cargo.toml:22-24` |
| MSRV / edition | Rust 1.99 / 2024 | `Cargo.toml:4-5` |
| Framework dep | `laravel-rust` 0.3.0 with feature `database` | `Cargo.toml:41-46` |
| Workspace deps | `serde 1.0.230`, `thiserror 2.0.21`, `dukupalembang-laravel 0.1.0`, `sawomatang-laravel 0.1.0` | `Cargo.toml:41-46`, `Cargo.lock` |
| License | MIT | `Cargo.toml:6`, `LICENSE.md` |
| Lints | `unsafe_code = "forbid"`, `missing_docs = "warn"`, clippy `dbg_macro`/`todo`/`unimplemented` = `"warn"` | `Cargo.toml:29-36` |

## Features and drivers

| Feature | Effect | Source |
| --- | --- | --- |
| `sqlite` | forwards to `laravel-rust/database-sqlite` | `Cargo.toml:50-53` |
| `postgres` | forwards to `laravel-rust/database-postgres` | `Cargo.toml:50-53` |
| `mysql` | forwards to `laravel-rust/database-mysql` | `Cargo.toml:50-53` |

No default driver feature. The application selects its driver; the package features exist so the
crate can build on its own for CI, docs.rs, and `cargo publish`. docs.rs metadata uses `sqlite`
(`Cargo.toml:55-56`).

## CI coverage

From [`.github/workflows/ci.yml`](../.github/workflows/ci.yml):

- `test`: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`,
  `cargo test -p nanasmadu-laravel --all-targets --features sqlite`,
  `cargo test -p nanasmadu-laravel --doc --features sqlite`, `cargo check -p nanasmadu-laravel
  --all-features`, `cargo doc --no-deps -p nanasmadu-laravel --features sqlite` with
  `RUSTDOCFLAGS="-D warnings"`, and `cargo publish -p nanasmadu-laravel --dry-run --features sqlite`.
- `postgres`: PostgreSQL 18 service, tests and doctests with `--features postgres`.
- `mysql`: MySQL 8.4 service, tests and doctests with `--features mysql`.
- `playground`: smoke test.
- `msrv`: Rust 1.99.0 check, including the postgres feature.
- `package`: `cargo package -p nanasmadu-laravel --list`.

## Public surface

- `Catalog` operations: `create_item`, `create_product`, `add_variant`, `add_modifier`,
  `create_modifier_group`, `set_price`, `resolve_price`, `resolve_priced`, `menu`, `set_active`,
  `find_item`, `find_product_by_item`, `variants`, `modifiers`, `modifier_groups`, `prices`, and
  the integration lookups in `src/services/catalog/integration.rs`.
- Types: `Item`, `ItemKind`, `Product`, `StockMode`, `Variant`, `ModifierGroup`, `Modifier`, `Price`,
  `Channel`, and the input types `NewItem`, `NewProduct`, `NewVariant`, `NewModifierGroup`,
  `NewModifier`, `NewPrice`, `CatalogTarget`, `MenuEntry`.
- Errors and events: `NanasError`, `NanasResult`, `ItemCreated`, `VariantCreated`.
- Consumer integration: `ItemId`, `VariantId`, `ModifierId`, `HasCatalogItem`,
  `HasCatalogModifier`, `ITEM_TABLE`, `ITEM_COLUMN`, `VARIANT_TABLE`, `VARIANT_COLUMN`,
  `MODIFIER_TABLE`, `MODIFIER_COLUMN`, `item_column`, `variant_column`, `modifier_column`.
- Provider: `NanasmaduServiceProvider`.

## Known drift / notes

| ID | Status | Detail |
| --- | --- | --- |
| D-001 | fixed in this docs pass | README and docs were Indonesian; rewritten in English. |
| D-002 | fixed in this docs pass | Usage, architecture, errors, and compatibility docs were missing; added. |
| D-003 | fixed in this docs pass | The skill and its references were missing; added. |
| D-004 | open | No `AGENTS.md` or `AGENT.md` in the package. |
| D-005 | open | Only `create_item` and `add_variant` dispatch events. |
| D-006 | open | The provider registers migrations and discovery; it registers no singleton. |
| D-007 | open | `NanasError` does not implement a Laravel HTTP status; a wrapper maps variants. |
| D-008 | open | Prices are matched by specificity and current time; no scheduled expiry job. |

Source: [`src/lib.rs:46-55`](../src/lib.rs#L46-L55).
