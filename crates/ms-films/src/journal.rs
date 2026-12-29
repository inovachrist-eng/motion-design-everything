//! What the AI does, step by step, so that a person can follow it as it happens.

use crate::types::*;
use ms_core::CoreError;
use ms_db::Database;
use sqlx::Row;
use std::time::{SystemTime, UNIX_EPOCH};
use tokio::sync::broadcast;

/// Older steps are forgotten: this is a window, not an archive.
const KEPT: i64 = 2000;
const MOST: i64 = 200;

#[derive(Clone)]
pub struct Journal {
    db: Database,
    live: broadcast::Sender<LiveMessage>,
}

fn sql(e: sqlx::Error) -> CoreError {
    CoreError::Internal(format!("activity: {e}"))
}

fn cut(text: &str, most: usize) -> String {
    text.trim().chars().take(most).collect()
}

impl Journal {
    pub(crate) fn new(db: Database, live: broadcast::Sender<LiveMessage>) -> Self {
        Self { db, live }
    }

    /// `film_id` is the project the step is about, when it is one.
    pub async fn add(
        &self,
        ask: AddActivity,
        film_id: Option<String>,
    ) -> Result<Activity, CoreError> {
        let tool = cut(&ask.tool, 60);
        if tool.is_empty() {
            return Err(CoreError::Validation("an activity needs its tool".into()));
        }
        let mut done = Activity {
            id: 0,
            ms: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |d| d.as_millis() as u64),
            client: cut(&ask.client.unwrap_or_default(), 60),
            tool,
            film_id,
            words: cut(&ask.words.unwrap_or_default(), 240),
            items: ask.items.unwrap_or_default().into_iter().take(12).collect(),
            ok: ask.ok.unwrap_or(true),
        };
        done.id = sqlx::query("INSERT INTO ai_activity(ms, client, tool, film_id, words, items, ok) VALUES(?, ?, ?, ?, ?, ?, ?)")
            .bind(done.ms as i64)
            .bind(&done.client)
            .bind(&done.tool)
            .bind(&done.film_id)
            .bind(&done.words)
            .bind(serde_json::to_string(&done.items).unwrap_or_default())
            .bind(done.ok)
            .execute(self.db.pool())
            .await
            .map_err(sql)?
            .last_insert_rowid();
        if done.id % 100 == 0 {
            let _ = sqlx::query("DELETE FROM ai_activity WHERE id <= ?")
                .bind(done.id - KEPT)
                .execute(self.db.pool())
                .await;
        }
        let _ = self.live.send(LiveMessage::Activity(done.clone()));
        Ok(done)
    }

    /// Newest first; those of one project when it is given.
    pub async fn list(
        &self,
        film_id: Option<&str>,
        limit: i64,
    ) -> Result<Vec<Activity>, CoreError> {
        let rows = sqlx::query(
            "SELECT * FROM ai_activity WHERE ?1 IS NULL OR film_id = ?1 ORDER BY id DESC LIMIT ?2",
        )
        .bind(film_id)
        .bind(limit.clamp(1, MOST))
        .fetch_all(self.db.pool())
        .await
        .map_err(sql)?;
        Ok(rows
            .iter()
            .map(|r| Activity {
                id: r.get("id"),
                ms: r.get::<i64, _>("ms") as u64,
                client: r.get("client"),
                tool: r.get("tool"),
                film_id: r.get("film_id"),
                words: r.get("words"),
                items: serde_json::from_str(r.get::<&str, _>("items")).unwrap_or_default(),
                ok: r.get("ok"),
            })
            .collect())
    }

    /// Puts a project on screen, in the window that is open.
    pub fn open_on_screen(&self, film_id: &str) {
        let _ = self.live.send(LiveMessage::Open(film_id.into()));
    }

    /// The remarks of a project changed: every open page reads them again.
    pub(crate) fn remarks_changed(&self, film_id: &str) {
        let _ = self.live.send(LiveMessage::Remarks(film_id.into()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn steps_are_told_live_and_kept_by_project() {
        let live = broadcast::channel(8).0;
        let mut heard = live.subscribe();
        let journal = Journal::new(Database::connect_in_memory().await.unwrap(), live);
        let step = |words: &str| AddActivity {
            client: Some("un-editeur".into()),
            tool: "atelier_search".into(),
            project: None,
            words: Some(words.into()),
            items: Some(vec!["plans-en-profondeur".into()]),
            ok: None,
        };
        let a = Some("a".to_owned());
        journal.add(step("ville la nuit"), a).await.unwrap();
        journal.add(step("mer"), None).await.unwrap();
        let LiveMessage::Activity(first) = heard.recv().await.unwrap() else {
            panic!("an activity was expected")
        };
        assert_eq!((first.words.as_str(), first.ok), ("ville la nuit", true));
        assert_eq!(journal.list(None, 10).await.unwrap()[0].words, "mer");
        let of_a = journal.list(Some("a"), 10).await.unwrap();
        assert_eq!((of_a.len(), of_a[0].items.len()), (1, 1));
        let nothing = AddActivity {
            tool: " ".into(),
            ..step("")
        };
        assert!(journal.add(nothing, None).await.is_err());
    }
}
