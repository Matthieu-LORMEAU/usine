use domain::{
    notes::{NoteId, NoteTitle},
    page::Limit,
};
use thiserror::Error;

use crate::{Internal, PgPool};

pub use db::notes::Note;

#[derive(Debug, Error)]
pub enum NoteError {
    #[error("a note with this title already exists")]
    TitleTaken,
    #[error(transparent)]
    Internal(#[from] Internal),
}

pub async fn create(pool: &PgPool, title: &NoteTitle) -> Result<Note, NoteError> {
    db::notes::insert(pool, title).await.map_err(|e| {
        if db::is_unique_violation(&e) {
            NoteError::TitleTaken
        } else {
            NoteError::Internal(e.into())
        }
    })
}

pub async fn list(
    pool: &PgPool,
    before: Option<NoteId>,
    limit: Limit,
) -> Result<Vec<Note>, Internal> {
    Ok(db::notes::list(pool, before, limit).await?)
}

pub async fn get(pool: &PgPool, id: NoteId) -> Result<Option<Note>, Internal> {
    Ok(db::notes::find(pool, id).await?)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn title(raw: &str) -> NoteTitle {
        NoteTitle::parse(raw).unwrap()
    }

    fn titles(notes: &[Note]) -> Vec<&str> {
        notes.iter().map(|n| n.title.as_str()).collect()
    }

    #[sqlx::test(migrator = "db::MIGRATOR")]
    async fn created_note_can_be_read_back(pool: PgPool) {
        let created = create(&pool, &title("Groceries")).await.unwrap();
        let found = get(&pool, created.id).await.unwrap().unwrap();
        assert_eq!(found.title, "Groceries");
    }

    #[sqlx::test(migrator = "db::MIGRATOR")]
    async fn taken_title_is_rejected(pool: PgPool) {
        create(&pool, &title("Groceries")).await.unwrap();
        let again = create(&pool, &title("Groceries")).await;
        assert!(matches!(again, Err(NoteError::TitleTaken)));
    }

    #[sqlx::test(migrator = "db::MIGRATOR")]
    async fn list_pages_from_newest_to_oldest(pool: PgPool) {
        for name in ["first", "second", "third"] {
            create(&pool, &title(name)).await.unwrap();
        }
        let page = list(&pool, None, Limit::new(Some(2))).await.unwrap();
        assert_eq!(titles(&page), ["third", "second"]);
        let next = list(&pool, page.last().map(|n| n.id), Limit::new(Some(2)))
            .await
            .unwrap();
        assert_eq!(titles(&next), ["first"]);
    }
}
