use crate::models::{Habit, NewHabit};
use sqlx::migrate::MigrateDatabase;
use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode};
use sqlx::{Sqlite, SqliteConnection, SqliteExecutor, SqlitePool, SqliteTransaction};
use std::str::FromStr;

pub struct HabitDb {
    pool: SqlitePool,
}

impl HabitDb {
    pub async fn new(db_url: &str) -> Result<Self, sqlx::Error> {
        if !sqlx::Sqlite::database_exists(&db_url).await? {
            sqlx::Sqlite::create_database(&db_url).await?;
        }
        let pool = SqlitePool::connect(&db_url).await?;
        sqlx::migrate!("./migrations").run(&pool).await?;
        Ok(Self { pool })
    }

    pub async fn list_habits(&self) -> Result<Vec<Habit>, sqlx::Error> {
        sqlx::query_as!(Habit, "SELECT * FROM habits ORDER BY created_at")
            .fetch_all(&self.pool)
            .await
    }

    pub async fn create_habit(&self, habit: NewHabit) -> Result<Habit, sqlx::Error> {
        sqlx::query_as!(
            Habit,
            "INSERT INTO habits (name, frequency, frequency_kind, created_at)
             VALUES (?, ?, ?, datetime('now')) RETURNING *",
            habit.name,
            habit.frequency,
            habit.frequency_kind,
        )
        .fetch_one(&self.pool)
        .await
    }
}

/*
async fn run_migrations(pool: &SqlitePool) -> Result<(), sqlx::Error> {
    sqlx::query(
        "CREATE TABLE IF NOT EXISTS schema_version (
            version INTEGER NOT NULL
        )",
    )
    .execute(pool)
    .await?;

    let current: i64 = sqlx::query_scalar("SELECT COALESCE(MAX(version), 0) FROM schema_version")
        .fetch_one(pool)
        .await?;

    let migrations: &[(&str, i64)] = &[(include_str!("migrations/001.sql"), 1)];

    for (sql, version) in migrations {
        if *version > current {
            sqlx::query(sql).execute(pool).await?;
            sqlx::query("INSERT INTO schema_version (version) VALUES (?)")
                .bind(version)
                .execute(pool)
                .await?;
            println!("Applied migration v{version}");
        }
    }
    Ok(())
}
*/
