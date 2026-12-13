use laravel::model::update;

use crate::error::{NanasError, NanasResult};
use crate::models::{Item, Modifier, ModifierGroup, Product, Variant};
use crate::support::CatalogTarget;

use super::Catalog;

impl Catalog {
    /// Activates or deactivates one catalogue row.
    ///
    /// The row keeps its history; only the `active` flag changes. Items and
    /// products that are inactive disappear from [`Catalog::menu`], and
    /// inactive modifier groups disappear from [`Catalog::modifier_groups`].
    pub async fn set_active(&self, target: CatalogTarget, active: bool) -> NanasResult<()> {
        match target {
            CatalogTarget::Item(id) => {
                let mut item = Item::query()
                    .filter(Item::id.eq(id))
                    .first()
                    .await?
                    .ok_or_else(|| NanasError::ItemNotFound(id.to_string()))?;

                update!(item { active: active }).await?;
            }
            CatalogTarget::Product(id) => {
                let mut product = Product::query()
                    .filter(Product::id.eq(id))
                    .first()
                    .await?
                    .ok_or(NanasError::ProductNotFound(id))?;

                update!(product { active: active }).await?;
            }
            CatalogTarget::Variant(id) => {
                let mut variant = Variant::query()
                    .filter(Variant::id.eq(id))
                    .first()
                    .await?
                    .ok_or(NanasError::VariantNotFound(id))?;

                update!(variant { active: active }).await?;
            }
            CatalogTarget::Modifier(id) => {
                let mut modifier = Modifier::query()
                    .filter(Modifier::id.eq(id))
                    .first()
                    .await?
                    .ok_or(NanasError::ModifierNotFound(id))?;

                update!(modifier { active: active }).await?;
            }
            CatalogTarget::ModifierGroup(id) => {
                let mut group = ModifierGroup::query()
                    .filter(ModifierGroup::id.eq(id))
                    .first()
                    .await?
                    .ok_or_else(|| NanasError::GroupNotFound(id.to_string()))?;

                update!(group { active: active }).await?;
            }
        }

        Ok(())
    }
}
