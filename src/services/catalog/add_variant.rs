use laravel::model::create;

use crate::error::{NanasError, NanasResult};
use crate::events::VariantCreated;
use crate::models::{Product, Variant};
use crate::support::{NewVariant, normalize_key, normalize_name};

use super::Catalog;

impl Catalog {
    /// Adds a variant to a product. The key is unique within the product.
    pub async fn add_variant(&self, input: NewVariant) -> NanasResult<Variant> {
        Product::query()
            .filter(Product::id.eq(input.product_id))
            .first()
            .await?
            .ok_or(NanasError::ProductNotFound(input.product_id))?;

        let key = normalize_key(&input.key)?;
        let name = normalize_name(&input.name)?;

        let duplicate = Variant::query()
            .filter(Variant::product_id.eq(input.product_id))
            .filter(Variant::key.eq(key.as_str()))
            .exists()
            .await?;

        if duplicate {
            return Err(NanasError::DuplicateKey { key });
        }

        let variant = create!(Variant {
            product_id: input.product_id,
            key,
            name,
            sort: input.sort,
            active: input.active,
        })
        .await?;

        VariantCreated {
            variant_id: variant.id,
            product_id: variant.product_id,
        }
        .dispatch()
        .await?;

        Ok(variant)
    }
}
