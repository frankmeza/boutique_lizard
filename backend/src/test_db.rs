use diesel::pg::PgConnection;
use diesel::r2d2::{ConnectionManager, Pool, PooledConnection};
use diesel::Connection;
use std::env;

pub type TestDbPool = Pool<ConnectionManager<PgConnection>>;
pub type TestDbConn = PooledConnection<ConnectionManager<PgConnection>>;

/// Creates a connection pool to the test database
pub fn create_test_pool() -> TestDbPool {
    dotenvy::dotenv().ok();

    let database_url = env::var("TEST_DATABASE_URL")
        .expect("TEST_DATABASE_URL must be set");

    let manager = ConnectionManager::<PgConnection>::new(database_url);
    Pool::builder()
        .max_size(1) // Use single connection for tests to avoid conflicts
        .build(manager)
        .expect("Failed to create test database pool")
}

/// Creates a direct connection to the test database (useful for transactions)
pub fn create_test_connection() -> PgConnection {
    dotenvy::dotenv().ok();

    let database_url = env::var("TEST_DATABASE_URL")
        .expect("TEST_DATABASE_URL must be set");

    PgConnection::establish(&database_url)
        .expect("Failed to connect to test database")
}

/// Run a test within a transaction that gets rolled back
/// This ensures tests don't affect each other
pub fn run_test<T, F>(test: F) -> T
where
    F: FnOnce(&mut PgConnection) -> T,
{
    let mut conn = create_test_connection();

    conn.test_transaction::<T, diesel::result::Error, _>(|conn| {
        Ok(test(conn))
    })
}
