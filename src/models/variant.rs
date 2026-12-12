use laravel::model::model;

/// A named variation of a product, such as `Large` or `Hot`.
#[model(table = "nanasmadu_variants")]
pub struct Variant {
    /// The primary key.
    pub id: i64,
    /// The product this variant belongs to.
    pub product_id: i64,
    /// The key, unique within the product.
    pub key: String,
    /// The display name.
    pub name: String,
    /// The order in menus.
    #[default]
    pub sort: i64,
    /// Whether the variant can be sold.
    #[default]
    pub active: bool,
}
