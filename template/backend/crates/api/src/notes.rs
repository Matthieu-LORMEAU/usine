use app::notes::NoteError;
use axum::{Json, extract::State, http::StatusCode};
use domain::{
    notes::{NoteId, NoteTitle},
    page::Limit,
};
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::{ApiError, ApiJson, ApiPath, ApiQuery, AppState, Problem};

#[derive(Deserialize, ToSchema)]
pub struct NewNote {
    title: String,
}

#[derive(Serialize, ToSchema)]
pub struct Note {
    id: Uuid,
    title: String,
}

impl From<domain::notes::Note> for Note {
    fn from(note: domain::notes::Note) -> Self {
        Self {
            id: note.id.0,
            title: note.title.as_str().to_owned(),
        }
    }
}

#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct ListQuery {
    /// Only notes older than this one: the last id of the previous page.
    before: Option<Uuid>,
    /// How many notes to return: 1 to 100, default 20.
    limit: Option<u16>,
}

impl From<NoteError> for ApiError {
    fn from(e: NoteError) -> Self {
        match e {
            NoteError::TitleTaken => Self::new(StatusCode::CONFLICT, e.to_string()),
            NoteError::Internal(e) => Self::internal(e),
        }
    }
}

#[utoipa::path(post, path = "/notes", tag = "notes", request_body = NewNote,
    responses((status = 201, description = "Created", body = Note),
        (status = 409, description = "Title taken", body = Problem),
        (status = 422, description = "Invalid title", body = Problem)))]
pub async fn create_note(
    State(state): State<AppState>,
    ApiJson(body): ApiJson<NewNote>,
) -> Result<(StatusCode, Json<Note>), ApiError> {
    let title = NoteTitle::parse(&body.title)
        .map_err(|e| ApiError::new(StatusCode::UNPROCESSABLE_ENTITY, e.to_string()))?;
    let note = app::notes::create(&state.pool, &title).await?;
    Ok((StatusCode::CREATED, Json(note.into())))
}

/// Newest first, one page at a time.
#[utoipa::path(get, path = "/notes", tag = "notes", params(ListQuery),
    responses((status = 200, body = [Note]), (status = 400, body = Problem)))]
pub async fn list_notes(
    State(state): State<AppState>,
    ApiQuery(query): ApiQuery<ListQuery>,
) -> Result<Json<Vec<Note>>, ApiError> {
    let notes = app::notes::list(
        &state.pool,
        query.before.map(NoteId),
        Limit::new(query.limit),
    )
    .await?;
    Ok(Json(notes.into_iter().map(Note::from).collect()))
}

#[utoipa::path(get, path = "/notes/{id}", tag = "notes", params(("id" = Uuid, Path)),
    responses((status = 200, body = Note), (status = 404, body = Problem)))]
pub async fn get_note(
    State(state): State<AppState>,
    ApiPath(id): ApiPath<Uuid>,
) -> Result<Json<Note>, ApiError> {
    let note = app::notes::get(&state.pool, NoteId(id))
        .await?
        .ok_or_else(|| ApiError::new(StatusCode::NOT_FOUND, "This note doesn't exist."))?;
    Ok(Json(note.into()))
}
