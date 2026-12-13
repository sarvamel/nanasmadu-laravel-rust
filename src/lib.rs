//! The catalogue for [Laravel for Rust](https://crates.io/crates/laravel-rust).
//!
//! The package owns the item master (`nanasmadu_items`), the sellable product rows
//! (`nanasmadu_products`), variants, modifier groups and modifiers, and price rows.
//! It keeps a Laravel for Rust [`NanasmaduServiceProvider`] and a [`Catalog`]
//! service. It does not know about orders, stock, or recipes; other packages
//! reference items by their stable `key`.
//!
//! ```no_run
//! use laravel::Application;
//! use nanasmadu_laravel::NanasmaduServiceProvider;
//!
//! let _app = Application::configure()
//!     .with_providers(|providers| {
//!         providers.add(NanasmaduServiceProvider);
//!     })
//!     .create();
//! ```
//!
//! ```no_run
//! use nanasmadu_laravel::{Catalog, Channel, NewItem, NewPrice, NewProduct, StockMode};
//!
//! async fn seed(catalog: Catalog) -> Result<(), nanasmadu_laravel::NanasError> {
//!     let item = catalog
//!         .create_item(NewItem::product("kopi-susu", "Kopi Susu", "ml"))
//!         .await?;
//!     let product = catalog
//!         .create_product(NewProduct::new(item.id, "Coffee", StockMode::Prepared))
//!         .await?;
//!     catalog
//!         .set_price(NewPrice::new(product.id, Channel::DineIn, 22_000, "IDR"))
//!         .await?;
//!
//!     Ok(())
//! }
//! ```

mod error;
mod events;
mod integration;
mod models;
mod provider;
mod services;
mod support;

pub use error::{NanasError, NanasResult};
pub use events::{ItemCreated, VariantCreated};
pub use integration::{
    HasCatalogItem, HasCatalogModifier, ITEM_COLUMN, ITEM_TABLE, ItemId, MODIFIER_COLUMN, MODIFIER_TABLE, ModifierId,
    VARIANT_COLUMN, VARIANT_TABLE, VariantId, item_column, modifier_column, variant_column,
};
pub use models::{Channel, Item, ItemKind, Modifier, ModifierGroup, Price, Product, StockMode, Variant};
pub use provider::NanasmaduServiceProvider;
pub use services::catalog::Catalog;
pub use support::{CatalogTarget, MenuEntry, NewItem, NewModifier, NewModifierGroup, NewPrice, NewProduct, NewVariant};
