use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("redirects", |table| {
            table.id();
            table.string("from_path").unique();
            table.string("to_path");
            table.small_integer("status_code").default(301);
            table.timestamps();
        })
        .await
}
