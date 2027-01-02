//! SQLite persistence for project media assets (imported clips, captures, audio, images).

use crate::Database;
use ms_core::{new_id, now_utc_iso, CoreError};
use sqlx::Row;

/// A persisted row in `media_assets`.
#[derive(Debug, Clone, PartialEq)]
pub struct MediaAsset {
    pub id: String,
    pub project_id: String,
    pub kind: String,
    pub filename: String,
    pub rel_path: String,
    pub sha256: String,
    pub size_bytes: i64,
    pub duration_sec: Option<f64>,
    pub width: Option<i64>,
    pub height: Option<i64>,
    pub has_video: bool,
    pub has_audio: bool,
    pub source_kind: String,
    pub created_at: String,
}

/// Input used by [`Database::upsert_media_asset`].
#[derive(Debug, Clone)]
pub struct UpsertMediaAsset {
    pub id: Option<String>,
    pub project_id: String,
    pub kind: String,
    pub filename: String,
    pub rel_path: String,
    pub sha256: String,
    pub size_bytes: i64,
    pub duration_sec: Option<f64>,
    pub width: Option<i64>,
    pub height: Option<i64>,
    pub has_video: bool,
    pub has_audio: bool,
    pub source_kind: String,
}

impl Database {
    /// Insert or update a media asset record. Deduplicates by `(project_id, sha256)` when `id` is omitted.
    pub async fn upsert_media_asset(
        &self,
        input: UpsertMediaAsset,
    ) -> Result<MediaAsset, CoreError> {
        let project_id = input.project_id.trim();
        let sha256 = input.sha256.trim();
        if project_id.is_empty() || sha256.is_empty() {
            return Err(CoreError::Validation(
                "project_id and sha256 are required".into(),
            ));
        }

        let existing = self.find_media_by_sha256(project_id, sha256).await?;
        let id = input
            .id
            .filter(|s| !s.trim().is_empty())
            .or_else(|| existing.as_ref().map(|a| a.id.clone()))
            .unwrap_or_else(new_id);
        let created_at = existing
            .as_ref()
            .map(|a| a.created_at.clone())
            .unwrap_or_else(now_utc_iso);

        sqlx::query(
            "INSERT INTO media_assets (
                id, project_id, kind, filename, rel_path, sha256,
                size_bytes, duration_sec, width, height, has_video, has_audio,
                source_kind, created_at
             ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
             ON CONFLICT(id) DO UPDATE SET
                kind = excluded.kind,
                filename = excluded.filename,
                rel_path = excluded.rel_path,
                sha256 = excluded.sha256,
                size_bytes = excluded.size_bytes,
                duration_sec = excluded.duration_sec,
                width = excluded.width,
                height = excluded.height,
                has_video = excluded.has_video,
                has_audio = excluded.has_audio,
                source_kind = excluded.source_kind",
        )
        .bind(&id)
        .bind(project_id)
        .bind(&input.kind)
        .bind(&input.filename)
        .bind(&input.rel_path)
        .bind(sha256)
        .bind(input.size_bytes.max(0))
        .bind(input.duration_sec)
        .bind(input.width)
        .bind(input.height)
        .bind(i64::from(input.has_video))
        .bind(i64::from(input.has_audio))
        .bind(&input.source_kind)
        .bind(&created_at)
        .execute(&self.pool)
        .await
        .map_err(|e| CoreError::Internal(format!("upsert media_asset: {e}")))?;

        Ok(MediaAsset {
            id,
            project_id: project_id.to_string(),
            kind: input.kind,
            filename: input.filename,
            rel_path: input.rel_path,
            sha256: sha256.to_string(),
            size_bytes: input.size_bytes.max(0),
            duration_sec: input.duration_sec,
            width: input.width,
            height: input.height,
            has_video: input.has_video,
            has_audio: input.has_audio,
            source_kind: input.source_kind,
            created_at,
        })
    }

    /// List all media assets belonging to `project_id`, newest first.
    pub async fn list_media_assets(&self, project_id: &str) -> Result<Vec<MediaAsset>, CoreError> {
        let rows = sqlx::query(
            "SELECT id, project_id, kind, filename, rel_path, sha256,
                    size_bytes, duration_sec, width, height, has_video, has_audio,
                    source_kind, created_at
             FROM media_assets
             WHERE project_id = ?
             ORDER BY created_at DESC, id DESC",
        )
        .bind(project_id)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| CoreError::Internal(format!("list media_assets: {e}")))?;

        Ok(rows.into_iter().map(row_to_media_asset).collect())
    }

    /// Find a media asset in `project_id` matching `sha256`.
    pub async fn find_media_by_sha256(
        &self,
        project_id: &str,
        sha256: &str,
    ) -> Result<Option<MediaAsset>, CoreError> {
        let row = sqlx::query(
            "SELECT id, project_id, kind, filename, rel_path, sha256,
                    size_bytes, duration_sec, width, height, has_video, has_audio,
                    source_kind, created_at
             FROM media_assets
             WHERE project_id = ? AND sha256 = ?
             LIMIT 1",
        )
        .bind(project_id)
        .bind(sha256)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| CoreError::Internal(format!("find media_asset by sha256: {e}")))?;

        Ok(row.map(row_to_media_asset))
    }

    /// Delete a media asset by ID. Returns `true` if a row was removed.
    pub async fn delete_media_asset(&self, id: &str) -> Result<bool, CoreError> {
        let res = sqlx::query("DELETE FROM media_assets WHERE id = ?")
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(|e| CoreError::Internal(format!("delete media_asset: {e}")))?;
        Ok(res.rows_affected() > 0)
    }
}

fn row_to_media_asset(r: sqlx::sqlite::SqliteRow) -> MediaAsset {
    MediaAsset {
        id: r.get("id"),
        project_id: r.get("project_id"),
        kind: r.get("kind"),
        filename: r.get("filename"),
        rel_path: r.get("rel_path"),
        sha256: r.get("sha256"),
        size_bytes: r.get("size_bytes"),
        duration_sec: r.get("duration_sec"),
        width: r.get("width"),
        height: r.get("height"),
        has_video: r.get::<i64, _>("has_video") != 0,
        has_audio: r.get::<i64, _>("has_audio") != 0,
        source_kind: r.get("source_kind"),
        created_at: r.get("created_at"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn media_assets_crud_and_dedup_by_sha256() {
        let db = Database::connect_in_memory().await.unwrap();
        let a = db
            .upsert_media_asset(UpsertMediaAsset {
                id: None,
                project_id: "proj-1".into(),
                kind: "video".into(),
                filename: "clip.mp4".into(),
                rel_path: "medias/clip.mp4".into(),
                sha256: "deadbeef".into(),
                size_bytes: 1024,
                duration_sec: Some(12.5),
                width: Some(1920),
                height: Some(1080),
                has_video: true,
                has_audio: true,
                source_kind: "import".into(),
            })
            .await
            .unwrap();

        // Upserting same (project_id, sha256) reuses ID and updates metadata.
        let b = db
            .upsert_media_asset(UpsertMediaAsset {
                id: None,
                project_id: "proj-1".into(),
                kind: "video".into(),
                filename: "clip-renamed.mp4".into(),
                rel_path: "medias/clip-renamed.mp4".into(),
                sha256: "deadbeef".into(),
                size_bytes: 2048,
                duration_sec: Some(12.5),
                width: Some(1920),
                height: Some(1080),
                has_video: true,
                has_audio: true,
                source_kind: "capture".into(),
            })
            .await
            .unwrap();
        assert_eq!(a.id, b.id);
        assert_eq!(b.filename, "clip-renamed.mp4");

        let found = db
            .find_media_by_sha256("proj-1", "deadbeef")
            .await
            .unwrap()
            .unwrap();
        assert_eq!(found.size_bytes, 2048);

        let list = db.list_media_assets("proj-1").await.unwrap();
        assert_eq!(list.len(), 1);

        assert!(db.delete_media_asset(&a.id).await.unwrap());
        assert!(!db.delete_media_asset(&a.id).await.unwrap());
        assert!(db.list_media_assets("proj-1").await.unwrap().is_empty());
    }
}
