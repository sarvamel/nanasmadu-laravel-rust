/// Which catalogue row an activation change targets.
///
/// The catalogue has five rows that carry an `active` flag; this enum names one
/// of them by its primary key so a single method can change any of them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CatalogTarget {
    /// An item in the item master.
    Item(i64),
    /// A sellable product.
    Product(i64),
    /// A product variant.
    Variant(i64),
    /// A choice inside a modifier group.
    Modifier(i64),
    /// A group of modifiers.
    ModifierGroup(i64),
}
