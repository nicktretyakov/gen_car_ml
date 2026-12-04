diesel::table! {
    users (id) {
        id -> Int4,
        username -> Text,
        password_hash -> Text,
        role -> Text,
    }
}

diesel::table! {
    vehicles (id) {
        id -> Int4,
        name -> Text,
        driver_id -> Nullable<Int4>,
        lat -> Float8,
        lng -> Float8,
    }
}

diesel::table! {
    routes (id) {
        id -> Int4,
        vehicle_id -> Int4,
        waypoints -> Text,
        distance -> Float8,
        duration -> Float8,
    }
}

diesel::joinable!(vehicles -> users (driver_id));
diesel::joinable!(routes -> vehicles (vehicle_id));

diesel::allow_tables_to_appear_in_same_query!(
    users,
    vehicles,
    routes,
);
