//! Contract test for the consumer integration surface.

mod common;

use laravel::Application;

use nanasmadu_laravel::{
    Catalog, HasCatalogItem, ITEM_COLUMN, ITEM_TABLE, ItemId, NewItem, NewProduct, NewVariant, StockMode,
    VARIANT_COLUMN, VARIANT_TABLE, VariantId,
};

struct ConsumerOrderLine {
    item_id: Option<i64>,
    variant_id: Option<i64>,
}

impl HasCatalogItem for ConsumerOrderLine {
    fn item_id(&self) -> Option<ItemId> {
        self.item_id.map(ItemId::new)
    }

    fn variant_id(&self) -> Option<VariantId> {
        self.variant_id.map(VariantId::new)
    }
}

#[laravel::test(app = common::create)]
async fn resolves_an_item_and_variant(_app: Application) -> laravel::Result<()> {
    let item = Catalog::new()
        .create_item(NewItem::product("latte", "Latte", "pcs"))
        .await?;
    let product = Catalog::new()
        .create_product(NewProduct::new(item.id, "Coffee", StockMode::Prepared))
        .await?;
    let variant = Catalog::new()
        .add_variant(NewVariant::new(product.id, "large", "Large"))
        .await?;

    let line = ConsumerOrderLine {
        item_id: Some(item.id),
        variant_id: Some(variant.id),
    };

    assert_eq!(
        Catalog::new().item_for(&line).await?.expect("item for owner").id,
        item.id
    );
    assert_eq!(
        Catalog::new().variant_for(&line).await?.expect("variant for owner").id,
        variant.id
    );
    assert_eq!(
        Catalog::new()
            .find_item_by_id(ItemId::new(item.id))
            .await?
            .expect("item by typed ID")
            .id,
        item.id
    );
    assert_eq!(ITEM_TABLE, "nanasmadu_items");
    assert_eq!(ITEM_COLUMN, "item_id");
    assert_eq!(VARIANT_TABLE, "nanasmadu_variants");
    assert_eq!(VARIANT_COLUMN, "variant_id");

    Ok(())
}
