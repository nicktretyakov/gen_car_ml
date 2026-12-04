use actix_web::{get, post, web, HttpRequest, HttpResponse, Responder};
use diesel::prelude::*;
use linfa_linear::FittedLinearRegression;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::broadcast;

use crate::auth::{create_token, extract_claims, hash_password, verify_password};
use crate::db::DbPool;
use crate::ml::predict_duration;
use crate::models::{CreateUserRequest, NewRoute, NewUser, NewVehicle, Route, User, Vehicle};
use crate::optimization::genetic_algorithm;
use crate::schema::{routes, users, vehicles};

pub struct AppState {
    pub pool: DbPool,
    pub ml_model: Arc<FittedLinearRegression<f64>>,
    pub tx: broadcast::Sender<String>,
}

#[derive(Deserialize)]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
}

#[derive(Deserialize)]
pub struct OptimizeRequest {
    pub waypoints: Vec<(f64, f64)>,
}

#[derive(Serialize)]
pub struct OptimizeResponse {
    pub optimized_waypoints: Vec<(f64, f64)>,
    pub total_distance: f64,
    pub predicted_duration_minutes: f64,
}

#[post("/login")]
pub async fn login(
    state: web::Data<AppState>,
    creds: web::Json<LoginRequest>,
) -> impl Responder {
    let pool = state.pool.clone();
    let username = creds.username.clone();
    let password = creds.password.clone();

    let user_result = web::block(move || {
        let mut conn = pool.get().map_err(|_| "DB connection error")?;
        users::table
            .filter(users::username.eq(username))
            .first::<User>(&mut conn)
            .map_err(|_| "User not found")
    })
    .await;

    match user_result {
        Ok(Ok(user)) => {
            if verify_password(&password, &user.password_hash) {
                match create_token(&user.username, &user.role) {
                    Ok(token) => HttpResponse::Ok().json(serde_json::json!({ "token": token })),
                    Err(_) => HttpResponse::InternalServerError().finish(),
                }
            } else {
                HttpResponse::Unauthorized().body("Invalid credentials")
            }
        }
        _ => HttpResponse::Unauthorized().body("Invalid credentials"),
    }
}

#[get("/users")]
pub async fn get_users(req: HttpRequest, state: web::Data<AppState>) -> impl Responder {
    match extract_claims(&req) {
        Ok(claims) if claims.role == "admin" => {
            let pool = state.pool.clone();
            let res = web::block(move || {
                let mut conn = pool.get().unwrap();
                users::table.load::<User>(&mut conn)
            })
            .await;

            match res {
                Ok(Ok(data)) => HttpResponse::Ok().json(data),
                _ => HttpResponse::InternalServerError().finish(),
            }
        }
        Ok(_) => HttpResponse::Forbidden().body("Admin role required"),
        Err(msg) => HttpResponse::Unauthorized().body(msg),
    }
}

#[post("/users")]
pub async fn create_user(
    req: HttpRequest,
    state: web::Data<AppState>,
    payload: web::Json<CreateUserRequest>,
) -> impl Responder {
    match extract_claims(&req) {
        Ok(claims) if claims.role == "admin" => {
            let req_data = payload.into_inner();
            let hashed = match hash_password(&req_data.password) {
                Ok(h) => h,
                Err(_) => return HttpResponse::InternalServerError().body("Password hashing error"),
            };

            let new_user = NewUser {
                username: req_data.username,
                password_hash: hashed,
                role: req_data.role,
            };

            let pool = state.pool.clone();
            let res = web::block(move || {
                let mut conn = pool.get().unwrap();
                diesel::insert_into(users::table)
                    .values(&new_user)
                    .execute(&mut conn)
            })
            .await;

            match res {
                Ok(Ok(_)) => HttpResponse::Created().finish(),
                _ => HttpResponse::InternalServerError().finish(),
            }
        }
        Ok(_) => HttpResponse::Forbidden().body("Admin role required"),
        Err(msg) => HttpResponse::Unauthorized().body(msg),
    }
}

#[get("/vehicles")]
pub async fn get_vehicles(req: HttpRequest, state: web::Data<AppState>) -> impl Responder {
    if extract_claims(&req).is_err() {
        return HttpResponse::Unauthorized().finish();
    }

    let pool = state.pool.clone();
    let res = web::block(move || {
        let mut conn = pool.get().unwrap();
        vehicles::table.load::<Vehicle>(&mut conn)
    })
    .await;

    match res {
        Ok(Ok(data)) => HttpResponse::Ok().json(data),
        _ => HttpResponse::InternalServerError().finish(),
    }
}

#[post("/vehicles")]
pub async fn create_vehicle(
    req: HttpRequest,
    state: web::Data<AppState>,
    new_vehicle: web::Json<NewVehicle>,
) -> impl Responder {
    if extract_claims(&req).is_err() {
        return HttpResponse::Unauthorized().finish();
    }

    let pool = state.pool.clone();
    let vehicle_data = new_vehicle.into_inner();
    let res = web::block(move || {
        let mut conn = pool.get().unwrap();
        diesel::insert_into(vehicles::table)
            .values(&vehicle_data)
            .execute(&mut conn)
    })
    .await;

    match res {
        Ok(Ok(_)) => HttpResponse::Created().finish(),
        _ => HttpResponse::InternalServerError().finish(),
    }
}

#[get("/routes")]
pub async fn get_routes(req: HttpRequest, state: web::Data<AppState>) -> impl Responder {
    if extract_claims(&req).is_err() {
        return HttpResponse::Unauthorized().finish();
    }

    let pool = state.pool.clone();
    let res = web::block(move || {
        let mut conn = pool.get().unwrap();
        routes::table.load::<Route>(&mut conn)
    })
    .await;

    match res {
        Ok(Ok(data)) => HttpResponse::Ok().json(data),
        _ => HttpResponse::InternalServerError().finish(),
    }
}

#[post("/routes")]
pub async fn create_route(
    req: HttpRequest,
    state: web::Data<AppState>,
    new_route: web::Json<NewRoute>,
) -> impl Responder {
    if extract_claims(&req).is_err() {
        return HttpResponse::Unauthorized().finish();
    }

    let pool = state.pool.clone();
    let route_data = new_route.into_inner();
    let res = web::block(move || {
        let mut conn = pool.get().unwrap();
        diesel::insert_into(routes::table)
            .values(&route_data)
            .execute(&mut conn)
    })
    .await;

    match res {
        Ok(Ok(_)) => HttpResponse::Created().finish(),
        _ => HttpResponse::InternalServerError().finish(),
    }
}

#[post("/optimize_routes")]
pub async fn optimize_routes(
    req: HttpRequest,
    state: web::Data<AppState>,
    payload: web::Json<OptimizeRequest>,
) -> impl Responder {
    if extract_claims(&req).is_err() {
        return HttpResponse::Unauthorized().finish();
    }

    let waypoints = payload.into_inner().waypoints;
    let optimized = genetic_algorithm(100, 50, 0.05, waypoints);
    let duration = predict_duration(&state.ml_model, optimized.distance);

    HttpResponse::Ok().json(OptimizeResponse {
        optimized_waypoints: optimized.waypoints,
        total_distance: optimized.distance,
        predicted_duration_minutes: duration,
    })
}
