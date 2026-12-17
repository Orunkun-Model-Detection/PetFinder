use actix_web::{App, http::StatusCode, test, web};
use petfinder_api::{AppState, configure};
use sqlx::postgres::PgPoolOptions;

#[actix_web::test]
#[ignore = "requires a dedicated PostgreSQL database in DATABASE_URL"]
async fn migrates_and_reports_database_readiness() {
    let url = std::env::var("DATABASE_URL").expect("set DATABASE_URL to a test database");
    let pool = PgPoolOptions::new().connect(&url).await.unwrap();
    sqlx::migrate!("./migrations").run(&pool).await.unwrap();
    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(AppState {
                database: Some(pool),
                ..Default::default()
            }))
            .configure(configure),
    )
    .await;
    let response =
        test::call_service(&app, test::TestRequest::get().uri("/readyz").to_request()).await;
    assert_eq!(response.status(), StatusCode::OK);
}
