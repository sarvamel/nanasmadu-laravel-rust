# Compatibility

Reference summary for `nanasmadu-laravel` `0.1.2` (`6a9411f`). The full detail lives in
[docs/compatibility.md](../../../../docs/compatibility.md).

## Versions

| Item | Value |
| --- | --- |
| Package/library | `nanasmadu-laravel` 0.1.2 / `nanasmadu_laravel` |
| MSRV / edition | Rust 1.99 / 2024 |
| Framework dep | `laravel-rust` 0.3.0 (feature `database`) |
| Workspace deps | `serde 1.0.230`, `thiserror 2.0.21`, `dukupalembang-laravel 0.1.0`, `sawomatang-laravel 0.1.0` |
| License | MIT |

## Features and drivers

| Feature | Effect |
| --- | --- |
| `sqlite` | forwards to `laravel-rust/database-sqlite` |
| `postgres` | forwards to `laravel-rust/database-postgres` |
| `mysql` | forwards to `laravel-rust/database-mysql` |

No default driver feature; the application selects its driver.

## CI

fmt, clippy `-D warnings`, sqlite tests and doctests, all-features check, rustdoc `-D warnings`,
publish dry-run; postgres and mysql service jobs; playground smoke test; MSRV 1.99 check; package
file list.

## Known drift

- D-001: README and docs were Indonesian; rewritten in English.
- D-004: no `AGENTS.md` or `AGENT.md` in the package.
- D-005: only `create_item` and `add_variant` dispatch events.
- D-006: the provider registers migrations and discovery; it registers no singleton.
- D-007: `NanasError` does not implement a Laravel HTTP status.
- D-008: no scheduled price expiry job.
