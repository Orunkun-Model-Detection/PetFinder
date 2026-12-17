use actix_web::{App, HttpServer, dev::Service, web};
use petfinder_api::{AppState, configure};
use sqlx::postgres::PgPoolOptions;
use std::{env, io, time::Duration};
use tracing::Instrument;
use tracing_subscriber::EnvFilter;

#[actix_web::main]
async fn main() -> io::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .json()
        .init();
    let database = match env::var("DATABASE_URL") {
        Ok(url) => {
            let pool = PgPoolOptions::new()
                .max_connections(5)
                .acquire_timeout(Duration::from_secs(5))
                .connect(&url)
                .await
                .map_err(io::Error::other)?;
            sqlx::migrate!("./migrations")
                .run(&pool)
                .await
                .map_err(io::Error::other)?;
            Some(pool)
        }
        Err(env::VarError::NotPresent) => None,
        Err(error) => return Err(io::Error::other(error)),
    };
    let state = web::Data::new(AppState {
        database,
        ..Default::default()
    });
    let bind = env::var("PETFINDER_BIND").unwrap_or_else(|_| "127.0.0.1:8080".into());
    tracing::info!(address = %bind, "starting PetFinder foundation API");
    HttpServer::new(move || {
        App::new()
            .app_data(state.clone())
            .wrap_fn(|req, service| {
                let span =
                    tracing::info_span!("http_request", method = %req.method(), path = %req.path());
                let future = service.call(req);
                async move {
                    let response = future.await;
                    if let Ok(ref response) = response {
                        tracing::info!(status = response.status().as_u16(), "request completed");
                    }
                    response
                }
                .instrument(span)
            })
            .configure(configure)
    })
    .bind(bind)?
    .run()
    .await
}
