use laravel::db::Transaction;

/// Create the catalogue tables.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("nanasmadu_items", |table| {
            table.id();
            table.string("key").length(191).unique();
            table.string("name");
            table.string("kind");
            table.string("base_unit").length(16);
            table.string("ledger_key").length(191).nullable().unique();
            table.boolean("active").default(true);
            table.timestamps();

            table.index(["kind", "active"]);
        })
        .await?;

    tx.schema()
        .create("nanasmadu_products", |table| {
            table.id();
            table
                .foreign_id("item_id")
                .references("nanasmadu_items")
                .cascade_on_delete();
            table.string("category");
            table.text("description").nullable();
            table.string("stock_mode");
            table.boolean("taxable").default(true);
            table.boolean("service_chargeable").default(true);
            table.boolean("active").default(true);
            table.timestamps();

            table.unique(["item_id"]);
            table.index(["category", "active"]);
        })
        .await?;

    tx.schema()
        .create("nanasmadu_variants", |table| {
            table.id();
            table
                .foreign_id("product_id")
                .references("nanasmadu_products")
                .cascade_on_delete();
            table.string("key").length(191);
            table.string("name");
            table.big_integer("sort").default(0);
            table.boolean("active").default(true);

            table.unique(["product_id", "key"]);
        })
        .await?;

    tx.schema()
        .create("nanasmadu_modifier_groups", |table| {
            table.id();
            table.string("key").length(191).unique();
            table.string("name");
            table.big_integer("min_select").default(0);
            table.big_integer("max_select").default(1);
            table.boolean("required").default(false);
            table.boolean("active").default(true);
        })
        .await?;

    tx.schema()
        .create("nanasmadu_modifiers", |table| {
            table.id();
            table
                .foreign_id("group_id")
                .references("nanasmadu_modifier_groups")
                .cascade_on_delete();
            table.string("key").length(191);
            table.string("name");
            table.big_integer("price_delta").default(0);
            table.string("currency").length(3);
            table.boolean("active").default(true);

            table.unique(["group_id", "key"]);
        })
        .await?;

    tx.schema()
        .create("nanasmadu_prices", |table| {
            table.id();
            table
                .foreign_id("product_id")
                .references("nanasmadu_products")
                .cascade_on_delete();
            table.foreign_id("variant_id").nullable().references("nanasmadu_variants");
            table.string("outlet_key").length(191).nullable();
            table.string("channel");
            table.big_integer("amount");
            table.string("currency").length(3);
            table.timestamp("starts_at").nullable();
            table.timestamp("ends_at").nullable();
            table.timestamps();

            table.index(["product_id", "channel", "starts_at"]);
            table.index(["outlet_key", "channel"]);
        })
        .await
}
