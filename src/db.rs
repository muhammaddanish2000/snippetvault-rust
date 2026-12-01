use std::str::FromStr;

use sqlx::{
    SqlitePool,
    sqlite::{
        SqliteConnectOptions,
        SqlitePoolOptions,
    },
};

pub async fn connect(
    database_url: &str,
) -> Result<SqlitePool, sqlx::Error> {
    let options =
        SqliteConnectOptions::from_str(
            database_url
        )?
        .create_if_missing(true)
        .foreign_keys(true);

    SqlitePoolOptions::new()
        .max_connections(5)
        .connect_with(options)
        .await
}

pub async fn migrate(
    pool: &SqlitePool,
) -> Result<(), sqlx::Error> {
    sqlx::migrate!("./migrations")
        .run(pool)
        .await?;

    Ok(())
}

pub async fn seed(
    pool: &SqlitePool,
) -> Result<(), sqlx::Error> {
    let total: i64 =
        sqlx::query_scalar(
            "SELECT COUNT(*) FROM snippets"
        )
        .fetch_one(pool)
        .await?;

    if total > 0 {
        return Ok(());
    }

    sqlx::query(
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
        "#,
    )
    .bind("Axum Health Check")
    .bind(
        "Simple Axum health-check handler."
    )
    .bind("Rust")
    .bind(
        r#"async fn health() -> &'static str {
    "API is running"
}"#
    )
    .bind("axum,api,rust")
    .bind(true)
    .execute(pool)
    .await?;

    sqlx::query(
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
        "#,
    )
    .bind("PHP PDO Connection")
    .bind(
        "Reusable secure PDO connection example."
    )
    .bind("PHP")
    .bind(
        r#"$pdo = new PDO(
    'mysql:host=localhost;dbname=app',
    $username,
    $password,
    [
        PDO::ATTR_ERRMODE =>
            PDO::ERRMODE_EXCEPTION
    ]
);"#
    )
    .bind("database,pdo,php")
    .bind(false)
    .execute(pool)
    .await?;

    sqlx::query(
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
        "#,
    )
    .bind("Python JSON Reader")
    .bind(
        "Read JSON data from a local file."
    )
    .bind("Python")
    .bind(
        r#"import json

with open("data.json") as file:
    data = json.load(file)

print(data)"#
    )
    .bind("json,python,file")
    .bind(false)
    .execute(pool)
    .await?;

    Ok(())
}
