//! The catalogue: items, products, variants, modifiers, and prices.

mod add_modifier;
mod add_variant;
mod create_item;
mod create_modifier_group;
mod create_product;
mod find;
mod integration;
mod menu;
mod resolve_price;
mod set_active;
mod set_price;

/// Reads and writes the item master, menu, and prices.
#[derive(Clone, Copy, Debug, Default)]
pub struct Catalog;

impl Catalog {
    /// A catalogue service with no state.
    pub fn new() -> Self {
        Self
    }
}
