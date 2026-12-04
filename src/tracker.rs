use crate::db::DbPool;
use crate::models::Vehicle;
use crate::schema::vehicles::dsl::*;
use diesel::prelude::*;
use rand::Rng;
use std::time::Duration;
use tokio::sync::broadcast;
use tokio::time;

pub async fn start_tracking_simulation(pool: DbPool, tx: broadcast::Sender<String>) {
    let mut interval = time::interval(Duration::from_secs(5));
    loop {
        interval.tick().await;
        let mut conn = match pool.get() {
            Ok(c) => c,
            Err(_) => continue,
        };

        if let Ok(mut all_vehicles) = vehicles.load::<Vehicle>(&mut conn) {
            let mut rng = rand::thread_rng();
            for v in all_vehicles.iter_mut() {
                v.lat += rng.gen_range(-0.001..0.001);
                v.lng += rng.gen_range(-0.001..0.001);

                let _ = diesel::update(vehicles.find(v.id))
                    .set((lat.eq(v.lat), lng.eq(v.lng)))
                    .execute(&mut conn);
            }

            if tx.receiver_count() > 0 {
                if let Ok(json_payload) = serde_json::to_string(&all_vehicles) {
                    let _ = tx.send(json_payload);
                }
            }
        }
    }
}
