use diesel::pg::PgConnection;
use diesel::prelude::*;
use diesel::r2d2::{self, ConnectionManager};
use std::env;

use crate::auth::hash_password;
use crate::models::{NewUser, User};
use crate::schema::users;

pub type DbPool = r2d2::Pool<ConnectionManager<PgConnection>>;

pub fn init_pool() -> DbPool {
    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let manager = ConnectionManager::<PgConnection>::new(database_url);
    r2d2::Pool::builder()
        .build(manager)
        .expect("Failed to create database pool")
}

pub fn seed_admin_user(pool: &DbPool) {
    let admin_username = env::var("ADMIN_USERNAME").unwrap_or_else(|_| "admin".to_string());
    let admin_password = env::var("ADMIN_PASSWORD").unwrap_or_else(|_| "admin123".to_string());

    let mut conn = pool.get().expect("Failed to get DB connection for seeding");

    let existing_admin = users::table
        .filter(users::username.eq(&admin_username))
        .first::<User>(&mut conn)
        .optional()
        .expect("Error querying users table");

    if existing_admin.is_none() {
        let hashed = hash_password(&admin_password).expect("Failed to hash admin password");
        let new_admin = NewUser {
            username: admin_username.clone(),
            password_hash: hashed,
            role: "admin".to_string(),
        };

        diesel::insert_into(users::table)
            .values(&new_admin)
            .execute(&mut conn)
            .expect("Failed to insert default admin user");

        log::info!("Default admin user '{}' created successfully", admin_username);
    } else {
        log::info!("Admin user '{}' already exists, skipping seed", admin_username);
    }
}
