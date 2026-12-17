//! Foundation API: liveness, database readiness, status and Prometheus exposition.
use actix_web::{HttpResponse, Responder, web};
use petfinder_core::FoundationStatus;
use sqlx::PgPool;
use std::sync::atomic::{AtomicU64, Ordering};

#[derive(Default)]
pub struct AppState {
    pub database: Option<PgPool>,
    pub health_checks: AtomicU64,
}

pub fn configure(config: &mut web::ServiceConfig) {
    config
        .route("/healthz", web::get().to(health))
        .route("/readyz", web::get().to(readiness))
        .route("/metrics", web::get().to(metrics))
        .route("/api/v1/foundation", web::get().to(foundation));
}

async fn health(state: web::Data<AppState>) -> impl Responder {
    state.health_checks.fetch_add(1, Ordering::Relaxed);
    HttpResponse::Ok().json(serde_json::json!({"status": "ok", "service": "petfinder-api"}))
}

async fn readiness(state: web::Data<AppState>) -> impl Responder {
    let Some(pool) = &state.database else {
        return HttpResponse::ServiceUnavailable()
            .json(serde_json::json!({"status": "not_ready", "reason": "database_not_configured"}));
    };
    match sqlx::query_scalar::<_, String>("SELECT value FROM app_metadata WHERE key = 'project'")
        .fetch_one(pool)
        .await
    {
        Ok(project) if project == "PetFinder" => {
            HttpResponse::Ok().json(serde_json::json!({"status": "ready"}))
        }
        _ => HttpResponse::ServiceUnavailable()
            .json(serde_json::json!({"status": "not_ready", "reason": "database_unavailable"})),
    }
}

async fn foundation(state: web::Data<AppState>) -> impl Responder {
    HttpResponse::Ok().json(FoundationStatus {
        project: "PetFinder — AI Fur Good".into(),
        version: env!("CARGO_PKG_VERSION").into(),
        database_configured: state.database.is_some(),
        model_loaded: false,
        payments: "simulation".into(),
    })
}

async fn metrics(state: web::Data<AppState>) -> impl Responder {
    HttpResponse::Ok()
        .content_type("text/plain; version=0.0.4; charset=utf-8")
        .body(format!(
            "# HELP petfinder_health_checks_total Liveness checks handled.\n# TYPE petfinder_health_checks_total counter\npetfinder_health_checks_total {}\n# HELP petfinder_model_loaded Whether a trained model is loaded.\n# TYPE petfinder_model_loaded gauge\npetfinder_model_loaded 0\n",
            state.health_checks.load(Ordering::Relaxed)
        ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use actix_web::{App, http::StatusCode, test};

    #[actix_web::test]
    async fn separates_liveness_from_database_readiness() {
        let app = test::init_service(
            App::new()
                .app_data(web::Data::new(AppState::default()))
                .configure(configure),
        )
        .await;
        let live =
            test::call_service(&app, test::TestRequest::get().uri("/healthz").to_request()).await;
        assert_eq!(live.status(), StatusCode::OK);
        let ready =
            test::call_service(&app, test::TestRequest::get().uri("/readyz").to_request()).await;
        assert_eq!(ready.status(), StatusCode::SERVICE_UNAVAILABLE);
        let status: FoundationStatus = test::call_and_read_body_json(
            &app,
            test::TestRequest::get()
                .uri("/api/v1/foundation")
                .to_request(),
        )
        .await;
        assert!(!status.model_loaded);
        assert_eq!(status.payments, "simulation");
        let body =
            test::call_and_read_body(&app, test::TestRequest::get().uri("/metrics").to_request())
                .await;
        assert!(
            std::str::from_utf8(&body)
                .unwrap()
                .contains("petfinder_health_checks_total 1\n")
        );
    }
}
