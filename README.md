# SnippetVault

SnippetVault is a complete code snippet management REST API built with Rust, Axum, SQLx, Tokio and SQLite.

The project allows developers to save, search, organize, favorite and export reusable code snippets across multiple programming languages.

It is designed as a practical Rust backend portfolio project demonstrating asynchronous programming, REST API design, SQLite persistence, database migrations, filtering, analytics and automated tests.

---

## Project Overview

Developers often reuse small pieces of code such as database connections, API handlers, validation functions, SQL queries and configuration examples.

SnippetVault provides a central API for storing those snippets instead of keeping them in random text files or notes.

Each snippet contains:

- Title
- Description
- Programming language
- Source code
- Tags
- Favorite status
- Creation date
- Last update date

---

# Main Features

- Rust backend application
- Axum REST API
- Tokio asynchronous runtime
- SQLx database integration
- SQLite persistent storage
- SQL migrations
- Complete CRUD operations
- Code snippet management
- Full-text-style search
- Programming language filtering
- Favorite filtering
- Tag management
- Favorite snippets
- Language analytics
- Code line statistics
- Markdown export
- Automatic sample data
- CORS support
- HTTP request tracing
- Environment configuration
- Input validation
- JSON responses
- Unit tests
- Production release configuration

---

# Technology Stack

```text
Rust
Axum
Tokio
SQLx
SQLite
Serde
tower-http
Tracing
REST API
```

---

# Project Structure

```text
snippetvault-rust/
│
├── Cargo.toml
├── README.md
├── .gitignore
├── .env.example
│
├── migrations/
│   └── 0001_create_snippets.sql
│
└── src/
    ├── main.rs
    ├── db.rs
    ├── error.rs
    ├── handlers.rs
    ├── models.rs
    ├── state.rs
    └── utils.rs
```

---

# Requirements

Install Rust using Rustup.

Check the installation:

```bash
rustc --version
```

Check Cargo:

```bash
cargo --version
```

---

# Installation

Clone the repository:

```bash
git clone https://github.com/your-username/snippetvault-rust.git
```

Enter the project directory:

```bash
cd snippetvault-rust
```

Copy the environment file:

### macOS / Linux

```bash
cp .env.example .env
```

### Windows

```bash
copy .env.example .env
```

---

# Install Dependencies

Cargo automatically installs all required dependencies.

Run:

```bash
cargo build
```

---

# Start the API

```bash
cargo run
```

The API will run by default at:

```text
http://127.0.0.1:8080
```

---

# Health Check

```http
GET /api/health
```

Example:

```text
http://127.0.0.1:8080/api/health
```

Response:

```json
{
  "application": "SnippetVault",
  "status": "running",
  "version": "1.0.0"
}
```

---

# API Endpoints

## Get All Snippets

```http
GET /api/snippets
```

---

## Get Snippet by ID

```http
GET /api/snippets/{id}
```

Example:

```text
GET /api/snippets/1
```

---

# Create Snippet

```http
POST /api/snippets
```

Example JSON:

```json
{
  "title": "Rust JSON Response",
  "description": "Return JSON from an Axum handler.",
  "language": "Rust",
  "code": "async fn handler() -> Json<Value> {\n    Json(json!({\"status\": \"ok\"}))\n}",
  "tags": [
    "rust",
    "axum",
    "json",
    "api"
  ],
  "is_favorite": true
}
```

---

# Update Snippet

```http
PUT /api/snippets/{id}
```

Example:

```http
PUT /api/snippets/1
```

Example body:

```json
{
  "title": "Axum JSON Health Handler",
  "description": "Updated reusable Axum health handler.",
  "language": "Rust",
  "code": "async fn health() -> Json<Value> {\n    Json(json!({\"status\": \"running\"}))\n}",
  "tags": [
    "rust",
    "axum",
    "health-check"
  ],
  "is_favorite": true
}
```

---

# Update Favorite Status

```http
PATCH /api/snippets/{id}/favorite
```

Example body:

```json
{
  "is_favorite": true
}
```

---

# Delete Snippet

```http
DELETE /api/snippets/{id}
```

Example:

```text
DELETE /api/snippets/3
```

A successful deletion returns:

```text
204 No Content
```

---

# Search Snippets

Search titles, descriptions, source code and tags.

```http
GET /api/snippets?search=database
```

Example:

```text
http://127.0.0.1:8080/api/snippets?search=api
```

---

# Filter by Programming Language

```http
GET /api/snippets?language=Rust
```

Examples:

```text
/api/snippets?language=Python

/api/snippets?language=PHP

/api/snippets?language=JavaScript
```

---

# Filter Favorites

```http
GET /api/snippets?favorite=true
```

---

# Combine Search and Filters

```http
GET /api/snippets?search=api&language=Rust&favorite=true
```

---

# Get Languages

```http
GET /api/languages
```

Example response:

```json
[
  "PHP",
  "Python",
  "Rust"
]
```

---

# Analytics

```http
GET /api/analytics/summary
```

Example response:

```json
{
  "totalSnippets": 12,
  "favoriteSnippets": 5,
  "languages": 6,
  "totalCodeLines": 148,
  "averageLinesPerSnippet": 12.33,
  "languageBreakdown": [
    {
      "language": "Rust",
      "total": 4
    },
    {
      "language": "PHP",
      "total": 3
    },
    {
      "language": "Python",
      "total": 2
    }
  ]
}
```

---

# Markdown Export

Export all snippets as a Markdown file:

```http
GET /api/export/markdown
```

Example:

```text
http://127.0.0.1:8080/api/export/markdown
```

The generated file is named:

```text
snippetvault-export.md
```

The exported document organizes snippets with:

- Title
- Language
- Description
- Tags
- Syntax-highlighted Markdown code block

---

# Database

SnippetVault uses:

```text
SQLite
```

The database is automatically created as:

```text
snippetvault.db
```

No external database server is required.

---

# Database Migration

Schema changes are managed using SQLx migrations.

Migration folder:

```text
migrations/
```

Initial migration:

```text
0001_create_snippets.sql
```

The migration automatically runs when the application starts.

---

# Database Schema

Main table:

```text
snippets
```

Columns:

```text
id
title
description
language
code
tags
is_favorite
created_at
updated_at
```

---

# Seed Data

When the database contains no snippets, the application automatically adds examples including:

```text
Axum Health Check
PHP PDO Connection
Python JSON Reader
```

This allows the API to be tested immediately after installation.

---

# Example cURL Requests

## List Snippets

```bash
curl http://127.0.0.1:8080/api/snippets
```

---

## Create Snippet

```bash
curl -X POST \
http://127.0.0.1:8080/api/snippets \
-H "Content-Type: application/json" \
-d '{
  "title":"Rust Hello World",
  "description":"Basic Rust example.",
  "language":"Rust",
  "code":"fn main() { println!(\"Hello World\"); }",
  "tags":["rust","beginner"],
  "is_favorite":false
}'
```

---

## Search

```bash
curl \
"http://127.0.0.1:8080/api/snippets?search=rust"
```

---

## Filter Language

```bash
curl \
"http://127.0.0.1:8080/api/snippets?language=Rust"
```

---

## Favorites

```bash
curl \
"http://127.0.0.1:8080/api/snippets?favorite=true"
```

---

## Analytics

```bash
curl \
http://127.0.0.1:8080/api/analytics/summary
```

---

# Run Tests

Run:

```bash
cargo test
```

The project includes unit testing for:

```text
Tag normalization
Duplicate tag removal
Tag parsing
Code line calculation
```

---

# Development Check

Check the project without generating a full build:

```bash
cargo check
```

---

# Format Rust Code

```bash
cargo fmt
```

Check formatting:

```bash
cargo fmt --check
```

---

# Run Clippy

Use Rust's code-quality checker:

```bash
cargo clippy
```

For stricter checking:

```bash
cargo clippy -- -D warnings
```

---

# Production Build

Create an optimized release build:

```bash
cargo build --release
```

The compiled application will appear under:

```text
target/release/
```

---

# Architecture

SnippetVault follows a modular backend architecture:

```text
HTTP Request
      ↓
Axum Router
      ↓
Handler
      ↓
Validation
      ↓
SQLx
      ↓
SQLite Database
```

Project modules:

```text
main.rs
    Application startup and routing

handlers.rs
    REST API endpoint logic

models.rs
    Request, database and response models

db.rs
    SQLite connection, migrations and seeding

error.rs
    Central API error handling

state.rs
    Shared application state

utils.rs
    Reusable helper functions
```

---

# API Error Response

Example:

```json
{
  "success": false,
  "error": "Snippet with ID 999 was not found."
}
```

Invalid input example:

```json
{
  "success": false,
  "error": "Code cannot be empty."
}
```

---

# Project Category

```text
Rust Backend Application
REST API
Developer Tool
Code Snippet Manager
SQLite Database Project
```

---

# Repository Description

Use this as the GitHub repository description:

```text
A Rust Axum REST API for storing, searching, organizing and exporting reusable code snippets with SQLite and SQLx.
```

---

# GitHub Topics

Add these topics:

```text
rust
axum
sqlx
sqlite
tokio
rest-api
backend
developer-tools
code-snippets
snippet-manager
rust-api
async-rust
portfolio
```

---

# Suggested First Commit

```text
feat(api): add complete Rust code snippet management API
```

---

# Suggested Future Commits

```text
docs(readme): add complete SnippetVault documentation

feat(search): add snippet search and language filtering

feat(tags): add normalized snippet tags

feat(favorites): add favorite snippet management

feat(analytics): add language and code statistics

feat(export): add markdown snippet export

test(utils): add utility function tests

feat(pagination): add paginated snippet results

feat(auth): add API authentication

feat(import): add markdown and json import
```

---

# Future Improvements

Possible future additions include:

- User accounts
- JWT authentication
- API keys
- Private snippets
- Public snippets
- Snippet sharing links
- Syntax validation
- Snippet version history
- Folder collections
- Multiple tags
- Pagination
- Sorting
- PostgreSQL support
- MySQL support
- JSON export
- JSON import
- Markdown import
- CSV export
- GitHub Gist integration
- GitHub authentication
- Code execution sandbox
- Expiring share links
- Full-text search
- Docker support
- Rate limiting
- OpenAPI documentation
- CI/CD
- Integration tests
- React frontend
- Desktop client

---

# Learning Outcomes

This project demonstrates:

```text
Rust programming
Ownership and borrowing
Async Rust
Tokio
Axum
REST API development
SQLx
SQLite
Serde
JSON APIs
Database migrations
Error handling
Application state
Routing
HTTP middleware
CORS
Tracing
CRUD operations
Search and filtering
Analytics
File export
Unit testing
Cargo
Modular backend architecture
```

---

# Why This Project Is Good for a Portfolio

SnippetVault demonstrates more than basic Rust syntax.

It shows the ability to build a complete backend system with:

- Persistent database storage
- RESTful endpoints
- Async programming
- Search and filters
- Data transformation
- Analytics
- Export functionality
- Error handling
- Database migrations
- Testing
- Modular project architecture

That makes it suitable as a practical Rust backend project for a GitHub portfolio.

---

# Author

Muhammad Danish

Web Developer  
Computer Science Background

---

# License

This project is open-source and available for educational, portfolio and personal development purposes.
