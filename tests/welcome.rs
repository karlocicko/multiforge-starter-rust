use laravel::testing::prelude::*;

#[laravel::test]
async fn theWelcomePageRenders(app: Application) {
    app.get("/").await.assert_ok();
}
