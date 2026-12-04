use crate::{Internal, PgPool};

pub async fn check(pool: &PgPool) -> Result<(), Internal> {
    Ok(db::health::ping(pool).await?)
}
