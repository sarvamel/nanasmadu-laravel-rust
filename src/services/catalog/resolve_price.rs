use laravel::time::ZonedDateTime;

use crate::error::{NanasError, NanasResult};
use crate::models::{Channel, Price};
use crate::support::currency_from_code;

use super::Catalog;

impl Catalog {
    /// Resolves the price for a product at an outlet, channel, and time.
    ///
    /// The most specific active price wins: a price for the variant and outlet
    /// beats a price for the variant only, which beats a price for the outlet
    /// only, which beats the general price. When two prices are equally
    /// specific, the one with the latest start wins.
    pub async fn resolve_price(
        &self,
        product_id: i64,
        variant_id: Option<i64>,
        outlet_key: Option<&str>,
        channel: Channel,
    ) -> NanasResult<i64> {
        self.resolve_priced(product_id, variant_id, outlet_key, channel)
            .await
            .map(|(amount, _)| amount)
    }

    /// Resolves the price and returns it with its currency code.
    pub async fn resolve_priced(
        &self,
        product_id: i64,
        variant_id: Option<i64>,
        outlet_key: Option<&str>,
        channel: Channel,
    ) -> NanasResult<(i64, String)> {
        let price = self
            .price_rows(product_id, channel, laravel::now())
            .await?
            .into_iter()
            .filter(|price| price.variant_id.is_none() || price.variant_id == variant_id)
            .filter(|price| price.outlet_key.is_none() || price.outlet_key.as_deref() == outlet_key)
            .max_by_key(|price| (specificity(price, variant_id, outlet_key), price.starts_at))
            .ok_or(NanasError::PriceNotFound(product_id))?;

        currency_from_code(&price.currency)?;

        Ok((price.amount, price.currency))
    }

    pub(crate) async fn price_rows(
        &self,
        product_id: i64,
        channel: Channel,
        now: ZonedDateTime,
    ) -> NanasResult<Vec<Price>> {
        Ok(Price::query()
            .filter(Price::product_id.eq(product_id))
            .filter(Price::channel.eq(channel))
            .filter(Price::starts_at.is_null() | Price::starts_at.le(&now))
            .filter(Price::ends_at.is_null() | Price::ends_at.gt(&now))
            .get()
            .await?)
    }
}

fn specificity(price: &Price, variant_id: Option<i64>, outlet_key: Option<&str>) -> u8 {
    let variant = u8::from(variant_id.is_some() && price.variant_id == variant_id);
    let outlet = u8::from(
        outlet_key.is_some() && price.outlet_key.as_deref().is_some() && price.outlet_key.as_deref() == outlet_key,
    );

    variant * 2 + outlet
}
