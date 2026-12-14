# Recipes

Concrete tasks for `nanasmadu-laravel` `0.1.2`.

## 1. Install and register

```toml
[dependencies]
nanasmadu-laravel = "0.1"
laravel-rust = { version = "0.3", features = ["database-postgres"] }
```

```rust
use laravel::Application;
use nanasmadu_laravel::NanasmaduServiceProvider;

let _app = Application::configure()
    .with_providers(|providers| {
        providers.add(NanasmaduServiceProvider);
    })
    .create();
```

Run `laravel migrate`. The provider adds the package migrations and discovery; it registers no
singleton, so construct `Catalog::new()` where you need it.

## 2. Create an ingredient and a product

```rust
use nanasmadu_laravel::{Catalog, NewItem, NewProduct, StockMode};

let bean = catalog
    .create_item(NewItem::ingredient("bean-arabica", "Arabica", "g", "stock:bean"))
    .await?;

let drink = catalog
    .create_item(NewItem::product("kopi-susu", "Kopi Susu", "ml"))
    .await?;

let product = catalog
    .create_product(NewProduct::new(drink.id, "Coffee", StockMode::Prepared))
    .await?;
```

An ingredient without a ledger key fails. A `Prepared` or `Service` product item that carries a
ledger key fails; a `Stocked` product item without one fails.

## 3. Add variants

```rust
use nanasmadu_laravel::NewVariant;

let large = catalog
    .add_variant(NewVariant::new(product.id, "large", "Large").sort(1))
    .await?;
```

Keys are unique within the product.

## 4. Modifier groups and modifiers

```rust
use nanasmadu_laravel::{NewModifier, NewModifierGroup};

let milk = catalog
    .create_modifier_group(
        NewModifierGroup::new("milk", "Milk").selection(0, 1).required(true),
    )
    .await?;

let oat = catalog
    .add_modifier(NewModifier::new(milk.id, "oat", "Oat", 5_000, "IDR"))
    .await?;
```

`price_delta` may be negative. The currency must be three ASCII uppercase letters.

## 5. Set and resolve prices

```rust
use nanasmadu_laravel::{Channel, NewPrice};

catalog
    .set_price(NewPrice::new(product.id, Channel::DineIn, 20_000, "IDR"))
    .await?;
catalog
    .set_price(NewPrice::new(product.id, Channel::DineIn, 25_000, "IDR").variant(large.id))
    .await?;
catalog
    .set_price(NewPrice::new(product.id, Channel::DineIn, 30_000, "IDR").outlet("outlet-a"))
    .await?;

let amount = catalog
    .resolve_price(product.id, Some(large.id), Some("outlet-a"), Channel::DineIn)
    .await?;

let (amount, currency) = catalog
    .resolve_priced(product.id, None, None, Channel::DineIn)
    .await?;
```

Specificity: variant+outlet (3) > variant only (2) > outlet only (1) > general (0). Equal
specificity uses the latest `starts_at`.

## 6. Build a menu

```rust
let menu = catalog.menu(Some("outlet-a"), Channel::DineIn).await?;

for entry in &menu {
    println!("{} {} {}", entry.product.category, entry.item.name, entry.price);
}
```

Only active products with active items and a resolvable price appear. Entries are sorted by
category then item name.

## 7. Toggle active flags

```rust
use nanasmadu_laravel::CatalogTarget;

catalog.set_active(CatalogTarget::Product(product.id), false).await?;
catalog.set_active(CatalogTarget::Item(item.id), true).await?;
```

Targets: `Item`, `Product`, `Variant`, `Modifier`, `ModifierGroup`. Missing rows return the
matching not-found error.

## 8. Consumer integration

```rust
use nanasmadu_laravel::{
    Catalog, HasCatalogItem, HasCatalogModifier, ItemId, ModifierId, VariantId,
};

struct OrderLine {
    item_id: Option<i64>,
    variant_id: Option<i64>,
}

impl HasCatalogItem for OrderLine {
    fn item_id(&self) -> Option<ItemId> { self.item_id.map(ItemId::new) }
    fn variant_id(&self) -> Option<VariantId> { self.variant_id.map(VariantId::new) }
}

let item = catalog.item_for(&line).await?;
let variant = catalog.variant_for(&line).await?;
```

Migration fragments: `item_column`, `variant_column`, `modifier_column`.

## 9. Look up by typed ID

```rust
let item = catalog.find_item_by_id(ItemId::new(7)).await?;
let items = catalog.items_by_ids(&[ItemId::new(7), ItemId::new(8)]).await?;
```

Batch lookups return rows ordered by ID, not by the input order.
