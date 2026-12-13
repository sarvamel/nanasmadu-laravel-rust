use crate::error::NanasResult;
use crate::integration::{HasCatalogItem, HasCatalogModifier, ItemId, ModifierId, VariantId};
use crate::models::{Item, Modifier, Variant};

use super::Catalog;

impl Catalog {
    /// Finds an item by typed ID.
    pub async fn find_item_by_id(&self, id: ItemId) -> NanasResult<Option<Item>> {
        Ok(Item::query().filter(Item::id.eq(id.get())).first().await?)
    }

    /// Looks up the item a consumer model refers to.
    pub async fn item_for(&self, owner: &impl HasCatalogItem) -> NanasResult<Option<Item>> {
        match owner.item_id() {
            Some(id) => self.find_item_by_id(id).await,
            None => Ok(None),
        }
    }

    /// Finds a variant by typed ID.
    pub async fn find_variant_by_id(&self, id: VariantId) -> NanasResult<Option<Variant>> {
        Ok(Variant::query().filter(Variant::id.eq(id.get())).first().await?)
    }

    /// Looks up the variant a consumer model refers to.
    pub async fn variant_for(&self, owner: &impl HasCatalogItem) -> NanasResult<Option<Variant>> {
        match owner.variant_id() {
            Some(id) => self.find_variant_by_id(id).await,
            None => Ok(None),
        }
    }

    /// Loads several items in one query.
    pub async fn items_by_ids(&self, ids: &[ItemId]) -> NanasResult<Vec<Item>> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }

        let raw: Vec<i64> = ids.iter().map(|id| id.get()).collect();

        Ok(Item::query()
            .filter(Item::id.is_in(raw))
            .order_by(Item::id)
            .get()
            .await?)
    }

    /// Finds a modifier by typed ID.
    pub async fn find_modifier_by_id(&self, id: ModifierId) -> NanasResult<Option<Modifier>> {
        Ok(Modifier::query().filter(Modifier::id.eq(id.get())).first().await?)
    }

    /// Looks up the modifier a consumer model refers to.
    pub async fn modifier_for(&self, owner: &impl HasCatalogModifier) -> NanasResult<Option<Modifier>> {
        match owner.modifier_id() {
            Some(id) => self.find_modifier_by_id(id).await,
            None => Ok(None),
        }
    }

    /// Loads several modifiers in one query.
    pub async fn modifiers_by_ids(&self, ids: &[ModifierId]) -> NanasResult<Vec<Modifier>> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }

        let raw: Vec<i64> = ids.iter().map(|id| id.get()).collect();

        Ok(Modifier::query()
            .filter(Modifier::id.is_in(raw))
            .order_by(Modifier::id)
            .get()
            .await?)
    }

    /// Loads several variants in one query.
    pub async fn variants_by_ids(&self, ids: &[VariantId]) -> NanasResult<Vec<Variant>> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }

        let raw: Vec<i64> = ids.iter().map(|id| id.get()).collect();

        Ok(Variant::query()
            .filter(Variant::id.is_in(raw))
            .order_by(Variant::id)
            .get()
            .await?)
    }
}
