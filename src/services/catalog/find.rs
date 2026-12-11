use crate::error::NanasResult;
use crate::models::{Item, Modifier, ModifierGroup, Price, Product, Variant};
use crate::support::normalize_key;

use super::Catalog;

impl Catalog {
    /// Finds an item by its key.
    pub async fn find_item(&self, key: &str) -> NanasResult<Option<Item>> {
        let key = normalize_key(key)?;

        Ok(Item::query().filter(Item::key.eq(key.as_str())).first().await?)
    }

    /// Finds a product by its item ID.
    pub async fn find_product_by_item(&self, item_id: i64) -> NanasResult<Option<Product>> {
        Ok(Product::query().filter(Product::item_id.eq(item_id)).first().await?)
    }

    /// Lists a product's variants in menu order.
    pub async fn variants(&self, product_id: i64) -> NanasResult<Vec<Variant>> {
        Ok(Variant::query()
            .filter(Variant::product_id.eq(product_id))
            .order_by(Variant::sort)
            .get()
            .await?)
    }

    /// Lists the modifiers of a group.
    pub async fn modifiers(&self, group_id: i64) -> NanasResult<Vec<Modifier>> {
        Ok(Modifier::query()
            .filter(Modifier::group_id.eq(group_id))
            .order_by(Modifier::name)
            .get()
            .await?)
    }

    /// Lists active modifier groups.
    pub async fn modifier_groups(&self) -> NanasResult<Vec<ModifierGroup>> {
        Ok(ModifierGroup::query()
            .filter(ModifierGroup::active.eq(true))
            .order_by(ModifierGroup::name)
            .get()
            .await?)
    }

    /// Lists every price row of a product, newest window first.
    pub async fn prices(&self, product_id: i64) -> NanasResult<Vec<Price>> {
        Ok(Price::query()
            .filter(Price::product_id.eq(product_id))
            .order_by(Price::starts_at.desc())
            .get()
            .await?)
    }
}
