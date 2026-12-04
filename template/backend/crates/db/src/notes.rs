use domain::{
    notes::{Note, NoteId, NoteTitle},
    page::Limit,
};
use sqlx::PgExecutor;

/// Rows were valid when written; one that no longer parses is a decode error, not a panic.
fn note(id: sqlx::types::Uuid, title: &str) -> Result<Note, sqlx::Error> {
    Ok(Note {
        id: NoteId(id),
        title: NoteTitle::parse(title).map_err(|e| sqlx::Error::Decode(e.into()))?,
    })
}

/// Fails with a unique violation (see `crate::is_unique_violation`) if the title is taken.
pub async fn insert(db: impl PgExecutor<'_>, title: &NoteTitle) -> Result<Note, sqlx::Error> {
    let row = sqlx::query!(
        "INSERT INTO notes (title) VALUES ($1) RETURNING id, title",
        title.as_str(),
    )
    .fetch_one(db)
    .await?;
    note(row.id, &row.title)
}

/// Newest first. Ids are UUIDv7 (time-ordered), so paging by "older than the last id seen" uses
/// the primary key index and stays fast however many notes there are (unlike OFFSET).
pub async fn list(
    db: impl PgExecutor<'_>,
    before: Option<NoteId>,
    limit: Limit,
) -> Result<Vec<Note>, sqlx::Error> {
    let rows = sqlx::query!(
        "SELECT id, title FROM notes
         WHERE $1::uuid IS NULL OR id < $1
         ORDER BY id DESC
         LIMIT $2",
        before.map(|id| id.0),
        i64::from(limit.get()),
    )
    .fetch_all(db)
    .await?;
    rows.iter().map(|r| note(r.id, &r.title)).collect()
}

pub async fn find(db: impl PgExecutor<'_>, id: NoteId) -> Result<Option<Note>, sqlx::Error> {
    let row = sqlx::query!("SELECT id, title FROM notes WHERE id = $1", id.0)
        .fetch_optional(db)
        .await?;
    row.map(|r| note(r.id, &r.title)).transpose()
}
