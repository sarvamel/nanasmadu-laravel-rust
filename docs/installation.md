# Installation

## In an application

Add the crate:

```toml
[dependencies]
nanasmadu-laravel = "0.1"
```

Register the provider:

```rust
use laravel::Application;
use nanasmadu_laravel::NanasmaduServiceProvider;

let _app = Application::configure()
    .with_providers(|providers| {
        providers.add(NanasmaduServiceProvider);
    })
    .create();
```

Run the application's migrations:

```sh
laravel migrate
```

The provider registers the package's migration directory and crate discovery. It registers no
singleton.

The package creates six prefixed tables:

- `nanasmadu_items`
- `nanasmadu_products`
- `nanasmadu_variants`
- `nanasmadu_modifier_groups`
- `nanasmadu_modifiers`
- `nanasmadu_prices`

The package does not select a database driver. The application enables the driver it uses on its
own `laravel-rust` dependency, such as `database-postgres` or `database-sqlite`.

## Requirements

- Rust 1.99 or newer.
- A database. The package tests default to SQLite in memory.
- A `laravel-rust` version that provides `db::Transaction`, `lock_for_update`, and model query
  helpers. The crate targets `laravel-rust = "0.3"`.

## While developing the package

Use a path dependency from an application:

```toml
[dependencies]
nanasmadu-laravel = { path = "../nanasmadu-laravel-rust" }
```

To test a local checkout against an application that already depends on the registry version, use a
temporary patch:

```toml
[patch.crates.io]
nanasmadu-laravel = { path = "../nanasmadu-laravel-rust" }
```

Do not commit the patch unless the application is intentionally tracking the local checkout.
