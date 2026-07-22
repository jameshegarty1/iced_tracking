use chrono::NaiveDateTime;
use iced_habits::models::{CompletionRecord, Habit, HabitRow, NewHabit, UserRow};
use sqlx::migrate::MigrateDatabase;
use sqlx::{Row, SqlitePool};

#[derive(Clone)]
pub struct HabitDb {
    pool: SqlitePool,
}

impl HabitDb {
    pub async fn new(db_url: &str) -> Result<Self, sqlx::Error> {
        if !sqlx::Sqlite::database_exists(db_url).await? {
            sqlx::Sqlite::create_database(db_url).await?;
        }
        let pool = SqlitePool::connect(db_url).await?;
        sqlx::migrate!("./migrations").run(&pool).await?;
        Ok(Self { pool })
    }

    pub async fn create_user(
        &self,
        email: &str,
        password_hash: &str,
    ) -> Result<UserRow, sqlx::Error> {
        sqlx::query_as::<_, UserRow>(
            "INSERT INTO users (email, password_hash) VALUES (?, ?) RETURNING *",
        )
        .bind(email)
        .bind(password_hash)
        .fetch_one(&self.pool)
        .await
    }

    pub async fn get_user_by_email(&self, email: &str) -> Result<Option<UserRow>, sqlx::Error> {
        sqlx::query_as::<_, UserRow>("SELECT * FROM users WHERE email = ?")
            .bind(email)
            .fetch_optional(&self.pool)
            .await
    }

    pub async fn list_habits(&self, user_id: i64) -> Result<Vec<Habit>, sqlx::Error> {
        let rows = sqlx::query_as::<_, HabitRow>(
            "SELECT * FROM habits WHERE user_id = ? ORDER BY created_at",
        )
        .bind(user_id)
        .fetch_all(&self.pool)
        .await?;

        let mut habits = Vec::with_capacity(rows.len());
        for row in rows {
            let completions = self.get_completions(row.id).await?;
            habits.push(Habit::from_row(row, completions));
        }
        Ok(habits)
    }

    pub async fn create_habit(&self, user_id: i64, habit: NewHabit) -> Result<Habit, sqlx::Error> {
        let row = sqlx::query_as::<_, HabitRow>(
            "INSERT INTO habits (user_id, name, frequency, frequency_kind)
             VALUES (?, ?, ?, ?) RETURNING *",
        )
        .bind(user_id)
        .bind(&habit.name)
        .bind(habit.frequency)
        .bind(&habit.frequency_kind)
        .fetch_one(&self.pool)
        .await?;

        Ok(Habit::from_row(row, vec![]))
    }

    pub async fn get_habit(
        &self,
        habit_id: i64,
        user_id: i64,
    ) -> Result<Option<Habit>, sqlx::Error> {
        let row =
            sqlx::query_as::<_, HabitRow>("SELECT * FROM habits WHERE id = ? AND user_id = ?")
                .bind(habit_id)
                .bind(user_id)
                .fetch_optional(&self.pool)
                .await?;

        match row {
            Some(r) => {
                let completions = self.get_completions(r.id).await?;
                Ok(Some(Habit::from_row(r, completions)))
            }
            None => Ok(None),
        }
    }

    pub async fn delete_habit(&self, habit_id: i64, user_id: i64) -> Result<bool, sqlx::Error> {
        let result = sqlx::query("DELETE FROM habits WHERE id = ? AND user_id = ?")
            .bind(habit_id)
            .bind(user_id)
            .execute(&self.pool)
            .await?;

        Ok(result.rows_affected() > 0)
    }

    pub async fn get_completions(
        &self,
        habit_id: i64,
    ) -> Result<Vec<CompletionRecord>, sqlx::Error> {
        let rows = sqlx::query(
            "SELECT id, habit_id, completed_at FROM completions WHERE habit_id = ? ORDER BY completed_at DESC",
        )
        .bind(habit_id)
        .fetch_all(&self.pool)
        .await?;

        let mut completions = Vec::with_capacity(rows.len());
        for row in rows {
            let completed_at_str: String = row.get("completed_at");
            let completed_at =
                NaiveDateTime::parse_from_str(&completed_at_str, "%Y-%m-%d %H:%M:%S")
                    .unwrap_or_else(|_| chrono::Local::now().naive_local());

            completions.push(CompletionRecord {
                id: row.get("id"),
                habit_id: row.get("habit_id"),
                completed_at,
            });
        }
        Ok(completions)
    }

    pub async fn add_completion(
        &self,
        habit_id: i64,
        user_id: i64,
    ) -> Result<CompletionRecord, sqlx::Error> {
        let habit_exists = sqlx::query_scalar::<_, i64>(
            "SELECT COUNT(*) FROM habits WHERE id = ? AND user_id = ?",
        )
        .bind(habit_id)
        .bind(user_id)
        .fetch_one(&self.pool)
        .await?;

        if habit_exists == 0 {
            return Err(sqlx::Error::RowNotFound);
        }

        let row = sqlx::query(
            "INSERT INTO completions (habit_id) VALUES (?) RETURNING id, habit_id, completed_at",
        )
        .bind(habit_id)
        .fetch_one(&self.pool)
        .await?;

        let completed_at_str: String = row.get("completed_at");
        let completed_at = NaiveDateTime::parse_from_str(&completed_at_str, "%Y-%m-%d %H:%M:%S")
            .unwrap_or_else(|_| chrono::Local::now().naive_local());

        Ok(CompletionRecord {
            id: row.get("id"),
            habit_id: row.get("habit_id"),
            completed_at,
        })
    }
}
