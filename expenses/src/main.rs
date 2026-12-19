use axum::{
    Json, Router, extract::{Path, Query, State}, http::StatusCode, response::{IntoResponse, Response}, routing::get
};
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use sqlx::{
    FromRow, SqlitePool, sqlite::SqliteConnectOptions
};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, sqlx::Type)]
#[serde(rename_all = "lowercase")]
#[sqlx(rename_all = "lowercase")]
enum Category {
    Food,
    Transport,
    Housing,
    Leisure,
    Other,
}

#[derive(Deserialize)]
struct NewExpense {
    description: String,
    amount_cents: i64,
    category: Category,
    date: NaiveDate,
}

#[derive(Serialize, FromRow)]
struct Expense {
    id: i64,
    description: String,
    amount_cents: i64,
    category: Category,
    date: NaiveDate
}

enum AppError {
    NotFound,
    Invalid(&'static str),
    Database(sqlx::Error),
}

impl From<sqlx::Error> for AppError {
    fn from(err: sqlx::Error) -> Self {
        AppError::Database(err)
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        match self {
            AppError::NotFound => (StatusCode::NOT_FOUND, "Gasto não encontrado").into_response(),
            AppError::Invalid(msg) => (StatusCode::BAD_REQUEST, msg).into_response(),
            AppError::Database(err) => {
                eprintln!("database error: {err}");
                (StatusCode::INTERNAL_SERVER_ERROR, "Erro interno").into_response()
            }
        }
    }
}

async fn create_expense(
    State(pool): State<SqlitePool>,
    Json(input): Json<NewExpense>,
) -> Result<(StatusCode, Json<Expense>), AppError> {
    validate(&input)?;

    let expense = sqlx::query_as::<_, Expense>(
        "INSERT INTO expenses (description, amount_cents, category, date)
        VALUES (?, ?, ?, ?) RETURNING *",
    )
    .bind(&input.description)
    .bind(input.amount_cents)
    .bind(input.category)
    .bind(input.date)
    .fetch_one(&pool)
    .await?;

    Ok((StatusCode::CREATED, Json(expense)))
}

async fn list_expenses(
    State(pool): State<SqlitePool>,
    Query(filter): Query<Filter>,
) -> Result<Json<Vec<Expense>>, AppError> {
    let expenses = sqlx::query_as::<_, Expense>(
        "
            SELECT * FROM expenses WHERE ?1 IS NULL OR category = ?1 ORDER BY date DESC
        "
    ).bind(filter.category)
    .fetch_all(&pool)
    .await?;

    Ok(Json(expenses))
}

async fn get_expense(
    State(pool): State<SqlitePool>,
    Path(id): Path<i64>,
) -> Result<Json<Expense>, AppError> {
    let expense = sqlx::query_as::<_, Expense>(
        "
        SELECT * FROM expenses WHERE id = ?
        ",
    ).bind(id)
    .fetch_optional(&pool)
    .await?
    .ok_or(AppError::NotFound)?;

    Ok(Json(expense))
}

async fn update_expense(
    State(pool): State<SqlitePool>,
    Path(id): Path<i64>,
    Json(input): Json<NewExpense>,
) -> Result<Json<Expense>, AppError> {
    validate(&input)?;

    let expense = sqlx::query_as::<_, Expense>(
        "
            UPDATE expenses SET description = ?, amount_cents = ?, category = ?, date = ?
            WHERE id = ? RETURNING *
        ",
    ).bind(&input.description)
    .bind(input.amount_cents)
    .bind(input.category)
    .bind(input.date)
    .bind(id)
    .fetch_optional(&pool)
    .await?
    .ok_or(AppError::NotFound)?;

    Ok(Json(expense))
}

async fn delete_expense(
    State(pool): State<SqlitePool>,
    Path(id): Path<i64>,
) -> Result<StatusCode, AppError> {
    let result = sqlx::query(
        "DELETE FROM expenses WHERE id = ?"
    )
        .bind(id)
        .execute(&pool)
        .await?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound);
    }

    Ok(StatusCode::NO_CONTENT)
}

fn validate(expense: &NewExpense) -> Result<(), AppError> {
    if expense.description.trim().is_empty() {
        return Err(AppError::Invalid("A descricao nao pode ser vazia"));
    }
    if expense.amount_cents <= 0 { 
        return Err(AppError::Invalid("O valor tem que ser maior que zero"));
    }
    Ok(())
}

#[derive(Deserialize)]

struct Filter {
    category: Option<Category>,
}

#[derive(Deserialize)]
struct MonthQuery {
    month: String
}

#[derive(FromRow)]
struct CategoryTotal {
    category: Category,
    total_cents: i64,
}


#[derive(Serialize)]
struct SummaryLine {
    category: Category,
    total: String
}

#[derive(Serialize)]
struct Summary {
    month: String,
    total: String,
    by_category: Vec<SummaryLine>
}

fn format_brl(cents: i64) -> String {
    let whole = (cents / 100).to_string();
    let mut with_dots = String::new();
    for (i, c) in whole.chars().enumerate() {
        if i > 0 && (whole.len() - 1) % 3 == 0 {
            with_dots.push('.');
        }
        with_dots.push(c);
    }

    format!("R$ {with_dots},{:02}", cents % 100)
}

async fn summary(
    State(pool): State<SqlitePool>,
    Query(MonthQuery { month }): Query<MonthQuery>,
) -> Result<Json<Summary>, AppError> {
    let totals = sqlx::query_as::<_, CategoryTotal>(
        "
            SELECT category, SUM(amount_cents) AS total_cents FROM expenses
            WHERE strftime('%Y-%m', date) = ?
            GROUP BY category ORDER BY total_cents DESC
        ",
    ).bind(&month)
    .fetch_all(&pool)
    .await?;

    let total: i64 = totals.iter().map(|t| t.total_cents).sum();
    let by_category = totals
        .iter()
        .map(
            |t| SummaryLine {
                category: t.category,
                total: format_brl(t.total_cents),
            }
        ).collect();

    Ok(Json(Summary {
        month,
        total: format_brl(total),
        by_category
    }))

}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let options = SqliteConnectOptions::new()
        .filename("expenses.db")
        .create_if_missing(true);

    let pool = SqlitePool::connect_with(options).await?;

    sqlx::migrate!().run(&pool).await?;

    let app = Router::new()
        .route("/expenses", get(list_expenses).post(create_expense))
        .route("/expenses/summary", get(summary))
        .route("/expenses/{id}", get(get_expense).put(update_expense).delete(delete_expense))
        .with_state(pool);
    
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await?;
    println!("API de gastos rodando em http://localhost:3000");
    axum::serve(listener, app).await?;
    Ok(())
}