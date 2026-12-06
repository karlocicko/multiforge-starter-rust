use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("posts", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table
                .foreign_id("category_id")
                .nullable()
                .constrained()
                .null_on_delete();
            table.string("title");
            table.string("slug").unique();
            table.text("excerpt").nullable();
            table.jsonb("content");
            table
                .foreign_id("featured_image_id")
                .nullable()
                .references("media")
                .null_on_delete();
            table
                .foreign_id("og_image_id")
                .nullable()
                .references("media")
                .null_on_delete();
            table.string("status").default("draft");
            table.timestamp("published_at").nullable();
            table.string("seo_title").nullable();
            table.text("seo_description").nullable();
            table.string("canonical_url").nullable();
            table.string("og_title").nullable();
            table.text("og_description").nullable();
            table.boolean("noindex").default(false);
            table.timestamps();

            table.index("status");
            table.index("published_at");
            table.index(["status", "published_at"]);
            table.index("updated_at");
        })
        .await
}
