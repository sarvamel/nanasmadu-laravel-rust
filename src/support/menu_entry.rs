use dukupalembang_laravel::Money;

use crate::models::{Item, Product};

/// One priced product in a menu.
#[derive(Clone, Debug)]
pub struct MenuEntry {
    /// The product.
    pub product: Product,
    /// The product's item.
    pub item: Item,
    /// The resolved price.
    pub price: Money,
}
