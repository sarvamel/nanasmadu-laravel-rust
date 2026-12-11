use laravel::model::create;

use crate::error::{NanasError, NanasResult};
use crate::models::{Price, Product, Variant};
use crate::support::{NewPrice, normalize_currency, normalize_optional_key};

use super::Catalog;

impl Catalog {
    /// Stores a price row.
    pub async fn set_price(&self, input: NewPrice) -> NanasResult<Price> {
        Product::query()
            .filter(Product::id.eq(input.product_id))
            .first()
            .await?
            .ok_or(NanasError::ProductNotFound(input.product_id))?;

        if input.amount < 0 {
            return Err(NanasError::InvalidAmount { amount: input.amount });
        }

        if let (Some(starts), Some(ends)) = (input.starts_at, input.ends_at)
            && ends <= starts
        {
            return Err(NanasError::InvalidWindow);
        }

        if let Some(variant_id) = input.variant_id {
            let belongs = Variant::query()
                .filter(Variant::id.eq(variant_id))
                .filter(Variant::product_id.eq(input.product_id))
                .exists()
                .await?;

            if !belongs {
                return Err(NanasError::VariantNotFound(variant_id));
            }
        }

        let currency = normalize_currency(&input.currency)?;
        let outlet_key = normalize_optional_key(input.outlet_key.as_deref())?;

        Ok(create!(Price {
            product_id: input.product_id,
            variant_id: input.variant_id,
            outlet_key,
            channel: input.channel,
            amount: input.amount,
            currency,
            starts_at: input.starts_at,
            ends_at: input.ends_at,
            ..
        })
        .await?)
    }
}
