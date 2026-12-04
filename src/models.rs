use crate::schema::{routes, users, vehicles};
use diesel::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Queryable, Selectable, Serialize, Deserialize)]
#[diesel(table_name = users)]
pub struct User {
    pub id: i32,
    pub username: String,
    #[serde(skip_serializing)]
    pub password_hash: String,
    pub role: String,
}

#[derive(Deserialize)]
pub struct CreateUserRequest {
    pub username: String,
    pub password: String,
    pub role: String,
}

#[derive(Insertable)]
#[diesel(table_name = users)]
pub struct NewUser {
    pub username: String,
    pub password_hash: String,
    pub role: String,
}

#[derive(Queryable, Selectable, Serialize, Deserialize, Clone)]
#[diesel(table_name = vehicles)]
pub struct Vehicle {
    pub id: i32,
    pub name: String,
    pub driver_id: Option<i32>,
    pub lat: f64,
    pub lng: f64,
}

#[derive(Insertable, Deserialize)]
#[diesel(table_name = vehicles)]
pub struct NewVehicle {
    pub name: String,
    pub driver_id: Option<i32>,
    pub lat: f64,
    pub lng: f64,
}

#[derive(Queryable, Selectable, Serialize, Deserialize)]
#[diesel(table_name = routes)]
pub struct Route {
    pub id: i32,
    pub vehicle_id: i32,
    pub waypoints: String,
    pub distance: f64,
    pub duration: f64,
}

#[derive(Insertable, Deserialize)]
#[diesel(table_name = routes)]
pub struct NewRoute {
    pub vehicle_id: i32,
    pub waypoints: String,
    pub distance: f64,
    pub duration: f64,
}
