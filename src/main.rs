use actix_web::{middleware, web, App, HttpServer};
use dotenv::dotenv;
use std::sync::Arc;
use tokio::sync::broadcast;

mod auth;
mod db;
mod ml;
mod models;
mod optimization;
mod routes;
mod schema;
mod tracker;
mod ws;

use crate::db::{init_pool, seed_admin_user};
use crate::ml::train_model;
use crate::routes::{
    create_route, create_user, create_vehicle, get_routes, get_users, get_vehicles, login,
    optimize_routes, AppState,
};
use crate::tracker::start_tracking_simulation;
use crate::ws::vehicle_ws;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    dotenv().ok();
    env_logger::init();

    let pool = init_pool();
    seed_admin_user(&pool);

    let ml_model = Arc::new(train_model());
    log::info!("ML model successfully trained");

    let (tx, _rx) = broadcast::channel::<String>(16);

    let tracker_pool = pool.clone();
    let tracker_tx = tx.clone();
    tokio::spawn(async move {
        start_tracking_simulation(tracker_pool, tracker_tx).await;
    });
    log::info!("Real-time GPS tracking simulation started");

    let app_state = web::Data::new(AppState { pool, ml_model, tx });

    HttpServer::new(move || {
        App::new()
            .app_data(app_state.clone())
            .wrap(middleware::Logger::new(r#"%a "%m %U" %s %b %T"#))
            .service(login)
            .service(get_users)
            .service(create_user)
            .service(get_vehicles)
            .service(create_vehicle)
            .service(get_routes)
            .service(create_route)
            .service(optimize_routes)
            .service(vehicle_ws)
    })
    .bind("127.0.0.1:8080")?
    .run()
    .await
}
