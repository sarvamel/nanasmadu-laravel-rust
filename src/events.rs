//! Catalogue events dispatched after the write commits.

use laravel::event::Event;

/// An item was created.
#[derive(Clone, Debug, Event)]
pub struct ItemCreated {
    /// The new item.
    pub item_id: i64,
}

/// A variant was added to a product.
#[derive(Clone, Debug, Event)]
pub struct VariantCreated {
    /// The new variant.
    pub variant_id: i64,
    /// The product that owns it.
    pub product_id: i64,
}
