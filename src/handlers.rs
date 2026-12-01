use axum::{
    Json,
    extract::{
        Path,
        Query,
        State,
    },
    http::{
        StatusCode,
        header,
    },
    response::IntoResponse,
};

use serde_json::{
    Value,
    json,
};

use crate::{
    error::AppError,
    models::{
        CreateSnippet,
        FavoriteRequest,
        LanguageStatistic,
        SnippetQuery,
        SnippetRecord,
        SnippetResponse,
        UpdateSnippet,
    },
    state::AppState,
    utils::{
        count_code_lines,
        normalize_tags,
    },
};

const SNIPPET_COLUMNS: &str = r#"
    id,
    title,
    description,
    language,
    code,
    tags,
    is_favorite,
    created_at,
    updated_at
"#;

pub async fn health() -> Json<Value> {
    Json(json!({
        "application": "SnippetVault",
        "status": "running",
        "version": "1.0.0"
    }))
}

pub async fn create_snippet(
    State(state): State<AppState>,
    Json(payload): Json<CreateSnippet>,
) -> Result<
    (
        StatusCode,
        Json<SnippetResponse>,
    ),
    AppError,
> {
    validate_snippet(
        &payload.title,
        &payload.language,
        &payload.code,
    )?;

    let tags =
        normalize_tags(payload.tags);

    let query = format!(
        r#"
        INSERT INTO snippets
        (
            title,
            description,
            language,
            code,
            tags,
            is_favorite
        )
        VALUES
        (?, ?, ?, ?, ?, ?)

        RETURNING
        {}
        "#,
        SNIPPET_COLUMNS
    );

    let snippet =
        sqlx::query_as::<
            _,
            SnippetRecord
        >(&query)
        .bind(payload.title.trim())
        .bind(payload.description.trim())
        .bind(payload.language.trim())
        .bind(payload.code)
        .bind(tags)
        .bind(payload.is_favorite)
        .fetch_one(&state.pool)
        .await?;

    Ok((
        StatusCode::CREATED,
        Json(snippet.into()),
    ))
}

pub async fn list_snippets(
    State(state): State<AppState>,
    Query(query): Query<SnippetQuery>,
) -> Result<
    Json<Vec<SnippetResponse>>,
    AppError,
> {
    let search =
        query.search
            .as_ref()
            .map(|value|
                value.trim().to_string()
            )
            .filter(|value|
                !value.is_empty()
            );

    let search_pattern =
        search
            .as_ref()
            .map(|value|
                format!("%{}%", value)
            );

    let language =
        query.language
            .as_ref()
            .map(|value|
                value.trim().to_string()
            )
            .filter(|value|
                !value.is_empty()
            );

    let sql = format!(
        r#"
        SELECT
        {}

        FROM snippets

        WHERE
        (
            ? IS NULL
            OR title LIKE ?
            OR description LIKE ?
            OR code LIKE ?
            OR tags LIKE ?
        )

        AND
        (
            ? IS NULL
            OR LOWER(language) =
               LOWER(?)
        )

        AND
        (
            ? IS NULL
            OR is_favorite = ?
        )

        ORDER BY
            is_favorite DESC,
            updated_at DESC,
            id DESC
        "#,
        SNIPPET_COLUMNS
    );

    let rows =
        sqlx::query_as::<
            _,
            SnippetRecord
        >(&sql)
        .bind(search.as_deref())
        .bind(search_pattern.as_deref())
        .bind(search_pattern.as_deref())
        .bind(search_pattern.as_deref())
        .bind(search_pattern.as_deref())
        .bind(language.as_deref())
        .bind(language.as_deref())
        .bind(query.favorite)
        .bind(query.favorite)
        .fetch_all(&state.pool)
        .await?;

    let snippets =
        rows.into_iter()
            .map(SnippetResponse::from)
            .collect();

    Ok(Json(snippets))
}

pub async fn get_snippet(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<
    Json<SnippetResponse>,
    AppError,
> {
    let snippet =
        find_snippet(
            &state,
            id,
        )
        .await?;

    Ok(Json(snippet.into()))
}

pub async fn update_snippet(
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Json(payload): Json<UpdateSnippet>,
) -> Result<
    Json<SnippetResponse>,
    AppError,
> {
    validate_snippet(
        &payload.title,
        &payload.language,
        &payload.code,
    )?;

    find_snippet(
        &state,
        id,
    )
    .await?;

    let tags =
        normalize_tags(payload.tags);

    let query = format!(
        r#"
        UPDATE snippets

        SET
            title = ?,
            description = ?,
            language = ?,
            code = ?,
            tags = ?,
            is_favorite = ?,
            updated_at =
                CURRENT_TIMESTAMP

        WHERE id = ?

        RETURNING
        {}
        "#,
        SNIPPET_COLUMNS
    );

    let snippet =
        sqlx::query_as::<
            _,
            SnippetRecord
        >(&query)
        .bind(payload.title.trim())
        .bind(payload.description.trim())
        .bind(payload.language.trim())
        .bind(payload.code)
        .bind(tags)
        .bind(payload.is_favorite)
        .bind(id)
        .fetch_one(&state.pool)
        .await?;

    Ok(Json(snippet.into()))
}

pub async fn update_favorite(
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Json(payload): Json<FavoriteRequest>,
) -> Result<
    Json<SnippetResponse>,
    AppError,
> {
    find_snippet(
        &state,
        id,
    )
    .await?;

    let query = format!(
        r#"
        UPDATE snippets

        SET
            is_favorite = ?,
            updated_at =
                CURRENT_TIMESTAMP

        WHERE id = ?

        RETURNING
        {}
        "#,
        SNIPPET_COLUMNS
    );

    let snippet =
        sqlx::query_as::<
            _,
            SnippetRecord
        >(&query)
        .bind(payload.is_favorite)
        .bind(id)
        .fetch_one(&state.pool)
        .await?;

    Ok(Json(snippet.into()))
}

pub async fn delete_snippet(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<StatusCode, AppError> {
    find_snippet(
        &state,
        id,
    )
    .await?;

    sqlx::query(
        "DELETE FROM snippets WHERE id = ?"
    )
    .bind(id)
    .execute(&state.pool)
    .await?;

    Ok(StatusCode::NO_CONTENT)
}

pub async fn languages(
    State(state): State<AppState>,
) -> Result<Json<Vec<String>>, AppError> {
    let languages =
        sqlx::query_scalar::<_, String>(
            r#"
            SELECT DISTINCT language

            FROM snippets

            ORDER BY language ASC
            "#,
        )
        .fetch_all(&state.pool)
        .await?;

    Ok(Json(languages))
}

pub async fn analytics(
    State(state): State<AppState>,
) -> Result<Json<Value>, AppError> {
    let total: i64 =
        sqlx::query_scalar(
            "SELECT COUNT(*) FROM snippets"
        )
        .fetch_one(&state.pool)
        .await?;

    let favorites: i64 =
        sqlx::query_scalar(
            r#"
            SELECT COUNT(*)

            FROM snippets

            WHERE is_favorite = 1
            "#,
        )
        .fetch_one(&state.pool)
        .await?;

    let language_count: i64 =
        sqlx::query_scalar(
            r#"
            SELECT COUNT(
                DISTINCT language
            )

            FROM snippets
            "#,
        )
        .fetch_one(&state.pool)
        .await?;

    let breakdown =
        sqlx::query_as::<
            _,
            LanguageStatistic
        >(
            r#"
            SELECT
                language,
                COUNT(*) AS total

            FROM snippets

            GROUP BY language

            ORDER BY
                total DESC,
                language ASC
            "#,
        )
        .fetch_all(&state.pool)
        .await?;

    let codes =
        sqlx::query_scalar::<_, String>(
            "SELECT code FROM snippets"
        )
        .fetch_all(&state.pool)
        .await?;

    let total_lines: usize =
        codes.iter()
            .map(|code|
                count_code_lines(code)
            )
            .sum();

    let average_lines =
        if total == 0 {
            0.0
        } else {
            total_lines as f64 /
            total as f64
        };

    Ok(Json(json!({
        "totalSnippets":
            total,

        "favoriteSnippets":
            favorites,

        "languages":
            language_count,

        "totalCodeLines":
            total_lines,

        "averageLinesPerSnippet":
            (
                average_lines * 100.0
            ).round() / 100.0,

        "languageBreakdown":
            breakdown
    })))
}

pub async fn export_markdown(
    State(state): State<AppState>,
) -> Result<impl IntoResponse, AppError> {
    let sql = format!(
        r#"
        SELECT
        {}

        FROM snippets

        ORDER BY
            language ASC,
            title ASC
        "#,
        SNIPPET_COLUMNS
    );

    let snippets =
        sqlx::query_as::<
            _,
            SnippetRecord
        >(&sql)
        .fetch_all(&state.pool)
        .await?;

    let mut markdown =
        String::from(
            "# SnippetVault Export\n\n"
        );

    markdown.push_str(
        "Reusable code snippets exported from SnippetVault.\n\n"
    );

    if snippets.is_empty() {
        markdown.push_str(
            "No snippets available.\n"
        );
    }

    for snippet in snippets {
        markdown.push_str(
            &format!(
                "## {}\n\n",
                snippet.title
            )
        );

        markdown.push_str(
            &format!(
                "**Language:** {}\n\n",
                snippet.language
            )
        );

        if !snippet.description.is_empty() {
            markdown.push_str(
                &format!(
                    "{}\n\n",
                    snippet.description
                )
            );
        }

        if !snippet.tags.is_empty() {
            markdown.push_str(
                &format!(
                    "**Tags:** {}\n\n",
                    snippet.tags
                )
            );
        }

        markdown.push_str(
            &format!(
                "```{}\n{}\n```\n\n",
                markdown_language(
                    &snippet.language
                ),
                snippet.code
            )
        );

        markdown.push_str("---\n\n");
    }

    Ok((
        [
            (
                header::CONTENT_TYPE,
                "text/markdown; charset=utf-8",
            ),

            (
                header::CONTENT_DISPOSITION,
                "attachment; filename=\"snippetvault-export.md\"",
            ),
        ],
        markdown,
    ))
}

async fn find_snippet(
    state: &AppState,
    id: i64,
) -> Result<SnippetRecord, AppError> {
    let query = format!(
        r#"
        SELECT
        {}

        FROM snippets

        WHERE id = ?
        "#,
        SNIPPET_COLUMNS
    );

    let snippet =
        sqlx::query_as::<
            _,
            SnippetRecord
        >(&query)
        .bind(id)
        .fetch_optional(&state.pool)
        .await?;

    snippet.ok_or_else(|| {
        AppError::NotFound(
            format!(
                "Snippet with ID {} was not found.",
                id
            )
        )
    })
}

fn validate_snippet(
    title: &str,
    language: &str,
    code: &str,
) -> Result<(), AppError> {
    if title.trim().len() < 2 {
        return Err(
            AppError::BadRequest(
                "Title must contain at least 2 characters."
                    .to_string(),
            ),
        );
    }

    if title.trim().len() > 120 {
        return Err(
            AppError::BadRequest(
                "Title cannot exceed 120 characters."
                    .to_string(),
            ),
        );
    }

    if language.trim().is_empty() {
        return Err(
            AppError::BadRequest(
                "Programming language is required."
                    .to_string(),
            ),
        );
    }

    if code.trim().is_empty() {
        return Err(
            AppError::BadRequest(
                "Code cannot be empty."
                    .to_string(),
            ),
        );
    }

    Ok(())
}

fn markdown_language(
    language: &str,
) -> &str {
    match language
        .trim()
        .to_lowercase()
        .as_str()
    {
        "rust" => "rust",
        "javascript" => "javascript",
        "typescript" => "typescript",
        "python" => "python",
        "php" => "php",
        "java" => "java",
        "c#" | "csharp" => "csharp",
        "c++" | "cpp" => "cpp",
        "go" | "golang" => "go",
        "sql" => "sql",
        "html" => "html",
        "css" => "css",
        "bash" | "shell" => "bash",
        _ => "text",
    }
}
