//! Shared fixture helpers for the per-group integration tests: the
//! `DATABASE_URL` connection and the once-per-process fixture-table
//! initialization (PostGIS extension + the per-file table DDL/seed), so
//! the connection and init boilerplate exists exactly once instead of
//! being duplicated across `tests/geom_*_test.rs`.

use std::env;
use std::sync::Once;

use diesel::pg::PgConnection;
use diesel::Connection;
use diesel::RunQueryDsl;
use dotenvy::dotenv;

static INIT: Once = Once::new();

/// Loads `.env` when present and connects through `DATABASE_URL`.
pub fn establish_connection() -> PgConnection {
    dotenv().ok();
    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL not set");

    PgConnection::establish(&database_url)
        .unwrap_or_else(|_| panic!("Error connecting to {}", database_url))
}

/// Returns a connection with the PostGIS extension and the fixture table
/// ready. `setup` drops/creates/seeds the calling file's fixture table; it
/// runs exactly once per test process (together with the extension
/// creation). The returned connection is freshly established, so tests can
/// run in parallel.
pub fn initialize(setup: impl FnOnce(&mut PgConnection)) -> PgConnection {
    let mut conn = establish_connection();
    INIT.call_once(|| {
        let _ = diesel::sql_query("CREATE EXTENSION IF NOT EXISTS postgis").execute(&mut conn);
        setup(&mut conn);
    });
    conn
}
