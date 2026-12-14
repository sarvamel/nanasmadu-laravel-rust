# Architecture

`src/` is grouped by responsibility, and each file holds one implementation. A file that grows a
second type, operation, or model is a misplaced directory, not a longer file. The exception is
`models/`: only a model stands alone as a file there, and an enum that types a model column lives
in that model's file.

## Tree

```text
src/
├── lib.rs                     module declarations and public re-exports
├── provider.rs                NanasmaduServiceProvider: package migrations and discovery
├── error.rs                   NanasError and NanasResult
├── events.rs                  ItemCreated, VariantCreated
├── integration.rs             consumer traits, typed IDs, table/column constants, migration fragments
├── models/
│   ├── mod.rs
│   ├── item.rs                Item and ItemKind
│   ├── product.rs             Product and StockMode
│   ├── variant.rs             Variant
│   ├── modifier.rs            Modifier
│   ├── modifier_group.rs      ModifierGroup
│   └── price.rs               Price and Channel
├── services/catalog/
│   ├── mod.rs                 the stateless Catalog handle and its constructor
│   ├── create_item.rs         create_item
│   ├── create_product.rs      create_product
│   ├── add_variant.rs         add_variant
│   ├── add_modifier.rs        add_modifier
│   ├── create_modifier_group.rs
│   ├── set_price.rs           set_price
│   ├── resolve_price.rs       resolve_price, resolve_priced
│   ├── menu.rs                menu
│   ├── set_active.rs          set_active
│   ├── find.rs                find_item, find_product_by_item, variants, modifiers, modifier_groups, prices
│   └── integration.rs         find_item_by_id, find_variant_by_id, find_modifier_by_id,
│                               item_for, variant_for, modifier_for, batch lookups
└── support/
    ├── mod.rs                 normalize_key, normalize_name, normalize_unit, normalize_currency,
    │                         currency_from_code
    ├── catalog_target.rs      CatalogTarget
    ├── menu_entry.rs          MenuEntry
    ├── new_item.rs            NewItem
    ├── new_product.rs         NewProduct
    ├── new_variant.rs         NewVariant
    ├── new_modifier.rs        NewModifier
    ├── new_modifier_group.rs  NewModifierGroup
    └── new_price.rs           NewPrice
```

## Rules

- `models/`: one model per file, named after the model in snake_case. `ItemKind` types the `kind`
  column of `Item`, so it lives in `src/models/item.rs`. `StockMode` types the `stock_mode` column of
  `Product`, so it lives in `src/models/product.rs`. `Channel` types the `channel` column of `Price`, so it
  lives in `src/models/price.rs`.
- `services/catalog/`: one public operation per file, named after the operation. The lookups and
  their helpers stay in `src/services/catalog/find.rs` and
`src/services/catalog/integration.rs`.
- `support/`: input types (`NewItem`, `NewProduct`, `NewVariant`, `NewModifierGroup`, `NewModifier`,
  `NewPrice`), `CatalogTarget`, and `MenuEntry`. The normalization helpers are private and live in
  `src/support/mod.rs`.
- `src/error.rs` holds `NanasError` and the `NanasResult` alias.
- `src/events.rs` holds `ItemCreated` and `VariantCreated`.
- `src/integration.rs` holds the typed IDs, the consumer traits, the table and column constants, and
  the migration fragments.

## Where new code goes

| Addition | File |
| --- | --- |
| Model | `models/<model>.rs` and `src/models/mod.rs` |
| Enum for a model column | the model file, next to the field it types |
| Input or value type | `src/support/<type>.rs` and `src/support/mod.rs` |
| Catalog operation | `src/services/catalog/<operation>.rs` and `src/services/catalog/mod.rs` |
| Lookup or consumer trait | `src/services/catalog/find.rs`, `src/services/catalog/integration.rs`, or `src/integration.rs` |
| Table or column constant | `src/integration.rs` |
| Migration | `database/migrations/` |

## Adding a feature

A new catalog operation touches the operation file and its `mod` declaration in
`src/services/catalog/mod.rs`. A new model touches the model file and `src/models/mod.rs`. A new
input type touches its file and `src/support/mod.rs`.
