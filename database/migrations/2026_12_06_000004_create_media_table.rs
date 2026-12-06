use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("media", |table| {
            table.id();
            table.string("disk");
            table.string("path");
            table.string("filename");
            table.string("original_filename");
            table.string("mime_type");
            table.string("extension").length(16);
            table.big_integer("size");
            table.integer("width").nullable();
            table.integer("height").nullable();
            table.string("alt_text").nullable();
            table.text("caption").nullable();
            table.timestamps();

            table.index(["disk", "path"]);
        })
        .await
}
