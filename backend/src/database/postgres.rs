use sqlx::{
    postgres::PgPoolOptions,
    PgPool,
};

use std::time::Duration;

// ======================================================
// Phase 11 â€” Optimized Connection Pool
//
// Tuned for high-throughput log ingestion:
//   - max_connections: 50 (up from 20)
//   - min_connections: 5  (up from 2)
//   - acquire_timeout: 30s (up from 10s)
//   - idle_timeout: 10 min (new â€” reclaim idle connections)
//   - max_lifetime: 30 min (new â€” prevent stale connections)
// ======================================================

pub async fn create_pool(
    database_url: &str,
) -> Result<PgPool, sqlx::Error> {
    // Use env-based overrides so free-tier deploys can lower limits
    let max_conn: u32 = std::env::var("POOL_MAX_CONNECTIONS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(50);
    let min_conn: u32 = std::env::var("POOL_MIN_CONNECTIONS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(5);

    PgPoolOptions::new()
        .max_connections(max_conn)
        .min_connections(min_conn)
        .acquire_timeout(Duration::from_secs(30))
        .idle_timeout(Duration::from_secs(600))
        .max_lifetime(Duration::from_secs(1800))
        .connect(database_url)
        .await
}
