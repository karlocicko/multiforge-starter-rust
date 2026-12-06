use laravel::testing::prelude::*;

#[laravel::test]
async fn theApiReportsLaravelsVersion(app: Application) {
    app.get("/api/version")
        .await
        .assert_ok()
        .assert_json(json!({ "laravel": laravel::VERSION }));
}
