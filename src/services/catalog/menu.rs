use dukupalembang_laravel::Money;

use crate::error::{NanasError, NanasResult};
use crate::models::{Channel, Item, Product};
use crate::support::{MenuEntry, currency_from_code};

use super::Catalog;

impl Catalog {
    /// Builds the menu for an outlet and channel.
    ///
    /// Only active products with an active item and a resolvable price are
    /// listed. Entries are grouped by category and sorted by product name.
    pub async fn menu(&self, outlet_key: Option<&str>, channel: Channel) -> NanasResult<Vec<MenuEntry>> {
        let products = Product::query()
            .filter(Product::active.eq(true))
            .order_by(Product::category)
            .get()
            .await?;

        let mut entries = Vec::new();

        for product in products {
            let Some(item) = Item::query()
                .filter(Item::id.eq(product.item_id))
                .filter(Item::active.eq(true))
                .first()
                .await?
            else {
                continue;
            };

            let Ok((amount, currency)) = self.resolve_priced(product.id, None, outlet_key, channel).await else {
                continue;
            };

            let currency = currency_from_code(&currency).map_err(|_| NanasError::InvalidCurrency {
                currency: currency.clone(),
            })?;

            entries.push(MenuEntry {
                product,
                item,
                price: Money::new(amount, currency),
            });
        }

        entries.sort_by(|left, right| {
            left.product
                .category
                .cmp(&right.product.category)
                .then_with(|| left.item.name.cmp(&right.item.name))
        });

        Ok(entries)
    }
}
