use bcrypt::{hash, DEFAULT_COST};
use diesel::prelude::*;
use diesel::r2d2::{ConnectionManager, Pool};
use std::env;

use backend::schema::{seed_users, users};

#[derive(Insertable)]
#[diesel(table_name = users)]
struct NewUser {
    email: String,
    password_hash: String,
}

#[derive(Insertable)]
#[diesel(table_name = seed_users)]
struct NewSeedUser {
    email: String,
    password_hash: String,
}

fn main() {
    dotenvy::dotenv().ok();

    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let manager = ConnectionManager::<PgConnection>::new(database_url);
    let pool = Pool::builder()
        .build(manager)
        .expect("Failed to create pool");

    let mut conn = pool.get().expect("Failed to get connection");

    let test_users = vec![
        ("alice@example.com", "password123"),
        ("bob@example.com", "password123"),
        ("charlie@example.com", "password123"),
    ];

    // Seed the users table
    println!("Seeding {} users to 'users' table...", test_users.len());
    for (email, password) in &test_users {
        let password_hash = hash(*password, DEFAULT_COST).expect("Failed to hash password");

        let new_user = NewUser {
            email: email.to_string(),
            password_hash,
        };

        match diesel::insert_into(users::table)
            .values(&new_user)
            .execute(&mut conn)
        {
            Ok(_) => println!("  Created user: {}", email),
            Err(e) => println!("  Skipped {} (already exists or error: {})", email, e),
        }
    }

    // Seed the seed_users table
    println!("\nSeeding {} users to 'seed_users' table...", test_users.len());
    for (email, password) in &test_users {
        let password_hash = hash(*password, DEFAULT_COST).expect("Failed to hash password");

        let new_seed_user = NewSeedUser {
            email: email.to_string(),
            password_hash,
        };

        match diesel::insert_into(seed_users::table)
            .values(&new_seed_user)
            .execute(&mut conn)
        {
            Ok(_) => println!("  Created seed_user: {}", email),
            Err(e) => println!("  Skipped {} (already exists or error: {})", email, e),
        }
    }

    println!("\nSeeding complete!");
}
