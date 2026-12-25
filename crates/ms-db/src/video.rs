use crate::Database;
use ms_core::{
    new_id, now_utc_iso, CoreError, CreateSceneInput, CreateVideoInput, RenderArtifact, RenderJob,
    RenderProfile, Scene, UpdateSceneInput, Video, VideoVersion,
};
use sha2::{Digest, Sha256};
use sqlx::Row;

fn sha256_hex(input: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(input.as_bytes());
    hex::encode(hasher.finalize())
}

impl Database {
    pub async fn list_videos(&self, project_id: &str) -> Result<Vec<Video>, CoreError> {
        let rows = sqlx::query(
            "SELECT id, project_id, title, fps, width, height, compact_summary, created_at, updated_at
             FROM videos WHERE project_id = ? ORDER BY created_at DESC",
        )
        .bind(project_id)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| CoreError::Internal(e.to_string()))?;

        Ok(rows.into_iter().map(row_to_video).collect())
    }

    pub async fn get_video(&self, id: &str) -> Result<Video, CoreError> {
        let row = sqlx::query(
            "SELECT id, project_id, title, fps, width, height, compact_summary, created_at, updated_at
             FROM videos WHERE id = ?",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| CoreError::Internal(e.to_string()))?
        .ok_or_else(|| CoreError::NotFound(format!("video {id}")))?;

        Ok(row_to_video(row))
    }

    pub async fn create_video(
        &self,
        project_id: &str,
        input: CreateVideoInput,
    ) -> Result<Video, CoreError> {
        let title = input.title.trim();
        if title.is_empty() {
            return Err(CoreError::Validation("video title cannot be empty".into()));
        }
        let _ = self.get_project(project_id).await?;

        let id = new_id();
        let fps = input.fps.unwrap_or(30).clamp(15, 60);
        let width = input.width.unwrap_or(1920).clamp(320, 3840);
        let height = input.height.unwrap_or(1080).clamp(240, 2160);
        let compact_summary = format!("Video {title} ({width}x{height} @ {fps}fps)");
        let now = now_utc_iso();

        sqlx::query(
            "INSERT INTO videos (id, project_id, title, fps, width, height, compact_summary, created_at, updated_at)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(&id)
        .bind(project_id)
        .bind(title)
        .bind(fps)
        .bind(width)
        .bind(height)
        .bind(&compact_summary)
        .bind(&now)
        .bind(&now)
        .execute(&self.pool)
        .await
        .map_err(|e| CoreError::Internal(e.to_string()))?;

        Ok(Video {
            id,
            project_id: project_id.to_string(),
            title: title.to_string(),
            fps,
            width,
            height,
            compact_summary,
            created_at: now.clone(),
            updated_at: now,
        })
    }

    pub async fn delete_video(&self, id: &str) -> Result<(), CoreError> {
        let res = sqlx::query("DELETE FROM videos WHERE id = ?")
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(|e| CoreError::Internal(e.to_string()))?;
        if res.rows_affected() == 0 {
            return Err(CoreError::NotFound(format!("video {id}")));
        }
        Ok(())
    }

    pub async fn list_scenes(&self, video_id: &str) -> Result<Vec<Scene>, CoreError> {
        let rows = sqlx::query(
            "SELECT id, video_id, order_index, name, template_id, duration_frames, config_json, content_hash, updated_at
             FROM scenes WHERE video_id = ? ORDER BY order_index ASC, id ASC",
        )
        .bind(video_id)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| CoreError::Internal(e.to_string()))?;

        Ok(rows.into_iter().map(row_to_scene).collect())
    }

    pub async fn create_scene(
        &self,
        video_id: &str,
        input: CreateSceneInput,
    ) -> Result<Scene, CoreError> {
        let name = input.name.trim();
        if name.is_empty() {
            return Err(CoreError::Validation("scene name cannot be empty".into()));
        }
        let _ = self.get_video(video_id).await?;

        let existing = self.list_scenes(video_id).await?;
        let order_index = existing.len() as i64;
        let duration_frames = input.duration_frames.unwrap_or(60).clamp(15, 3600);
        let config_str = input
            .config_json
            .unwrap_or_else(|| serde_json::json!({}))
            .to_string();
        let content_hash = sha256_hex(&format!(
            "{}:{}:{}",
            input.template_id, duration_frames, config_str
        ));
        let id = new_id();
        let now = now_utc_iso();

        sqlx::query(
            "INSERT INTO scenes (id, video_id, order_index, name, template_id, duration_frames, config_json, content_hash, updated_at)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(&id)
        .bind(video_id)
        .bind(order_index)
        .bind(name)
        .bind(&input.template_id)
        .bind(duration_frames)
        .bind(&config_str)
        .bind(&content_hash)
        .bind(&now)
        .execute(&self.pool)
        .await
        .map_err(|e| CoreError::Internal(e.to_string()))?;

        Ok(Scene {
            id,
            video_id: video_id.to_string(),
            order_index,
            name: name.to_string(),
            template_id: input.template_id,
            duration_frames,
            config_json: config_str,
            content_hash,
            updated_at: now,
        })
    }

    pub async fn update_scene(
        &self,
        id: &str,
        input: UpdateSceneInput,
    ) -> Result<Scene, CoreError> {
        let row = sqlx::query(
            "SELECT id, video_id, order_index, name, template_id, duration_frames, config_json, content_hash, updated_at
             FROM scenes WHERE id = ?",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| CoreError::Internal(e.to_string()))?
        .ok_or_else(|| CoreError::NotFound(format!("scene {id}")))?;

        let mut scene = row_to_scene(row);
        if let Some(name) = input.name {
            let trimmed = name.trim();
            if trimmed.is_empty() {
                return Err(CoreError::Validation("scene name cannot be empty".into()));
            }
            scene.name = trimmed.to_string();
        }
        if let Some(dur) = input.duration_frames {
            scene.duration_frames = dur.clamp(15, 3600);
        }
        if let Some(order) = input.order_index {
            scene.order_index = order.max(0);
        }
        if let Some(cfg) = input.config_json {
            scene.config_json = cfg.to_string();
        }
        scene.content_hash = sha256_hex(&format!(
            "{}:{}:{}",
            scene.template_id, scene.duration_frames, scene.config_json
        ));
        scene.updated_at = now_utc_iso();

        sqlx::query(
            "UPDATE scenes SET name = ?, duration_frames = ?, order_index = ?, config_json = ?, content_hash = ?, updated_at = ?
             WHERE id = ?",
        )
        .bind(&scene.name)
        .bind(scene.duration_frames)
        .bind(scene.order_index)
        .bind(&scene.config_json)
        .bind(&scene.content_hash)
        .bind(&scene.updated_at)
        .bind(&scene.id)
        .execute(&self.pool)
        .await
        .map_err(|e| CoreError::Internal(e.to_string()))?;

        Ok(scene)
    }

    pub async fn delete_scene(&self, id: &str) -> Result<(), CoreError> {
        let res = sqlx::query("DELETE FROM scenes WHERE id = ?")
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(|e| CoreError::Internal(e.to_string()))?;
        if res.rows_affected() == 0 {
            return Err(CoreError::NotFound(format!("scene {id}")));
        }
        Ok(())
    }

    /// Creates an immutable numbered snapshot of the video and its current scenes.
    pub async fn create_video_version(
        &self,
        video_id: &str,
        created_by: &str,
    ) -> Result<VideoVersion, CoreError> {
        let video = self.get_video(video_id).await?;
        let scenes = self.list_scenes(video_id).await?;

        let max_row = sqlx::query(
            "SELECT COALESCE(MAX(version_number), 0) AS max_ver FROM video_versions WHERE video_id = ?",
        )
        .bind(video_id)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| CoreError::Internal(e.to_string()))?;

        let next_ver: i64 = max_row.get::<i64, _>("max_ver") + 1;
        let snapshot_json = serde_json::json!({
            "video": video,
            "scenes": scenes,
        })
        .to_string();
        let snapshot_hash = sha256_hex(&snapshot_json);
        let id = new_id();
        let now = now_utc_iso();

        sqlx::query(
            "INSERT INTO video_versions (id, video_id, version_number, snapshot_json, snapshot_hash, created_by, created_at)
             VALUES (?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(&id)
        .bind(video_id)
        .bind(next_ver)
        .bind(&snapshot_json)
        .bind(&snapshot_hash)
        .bind(created_by)
        .bind(&now)
        .execute(&self.pool)
        .await
        .map_err(|e| CoreError::Internal(e.to_string()))?;

        Ok(VideoVersion {
            id,
            video_id: video_id.to_string(),
            version_number: next_ver,
            snapshot_json,
            snapshot_hash,
            created_by: created_by.to_string(),
            created_at: now,
        })
    }

    pub async fn list_video_versions(
        &self,
        video_id: &str,
    ) -> Result<Vec<VideoVersion>, CoreError> {
        let rows = sqlx::query(
            "SELECT id, video_id, version_number, snapshot_json, snapshot_hash, created_by, created_at
             FROM video_versions WHERE video_id = ? ORDER BY version_number DESC",
        )
        .bind(video_id)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| CoreError::Internal(e.to_string()))?;

        Ok(rows
            .into_iter()
            .map(|r| VideoVersion {
                id: r.get("id"),
                video_id: r.get("video_id"),
                version_number: r.get("version_number"),
                snapshot_json: r.get("snapshot_json"),
                snapshot_hash: r.get("snapshot_hash"),
                created_by: r.get("created_by"),
                created_at: r.get("created_at"),
            })
            .collect())
    }

    pub async fn create_render_job(
        &self,
        workspace_id: &str,
        project_id: &str,
        video_id: &str,
        version_id: &str,
        profile: RenderProfile,
    ) -> Result<RenderJob, CoreError> {
        let id = new_id();
        let now = now_utc_iso();
        let profile_str = profile.as_str().to_string();

        sqlx::query(
            "INSERT INTO jobs (id, workspace_id, project_id, video_id, version_id, kind, profile, status, progress_pct, started_at)
             VALUES (?, ?, ?, ?, ?, 'render', ?, 'queued', 0, ?)",
        )
        .bind(&id)
        .bind(workspace_id)
        .bind(project_id)
        .bind(video_id)
        .bind(version_id)
        .bind(&profile_str)
        .bind(&now)
        .execute(&self.pool)
        .await
        .map_err(|e| CoreError::Internal(e.to_string()))?;

        Ok(RenderJob {
            id,
            workspace_id: workspace_id.to_string(),
            project_id: project_id.to_string(),
            video_id: video_id.to_string(),
            version_id: version_id.to_string(),
            kind: "render".into(),
            profile: profile_str,
            status: "queued".into(),
            progress_pct: 0,
            error_text: None,
            started_at: now,
            finished_at: None,
        })
    }

    pub async fn update_job_status(
        &self,
        job_id: &str,
        status: &str,
        progress_pct: i64,
        error_text: Option<&str>,
    ) -> Result<(), CoreError> {
        let finished_at = matches!(status, "completed" | "failed" | "cancelled").then(now_utc_iso);
        sqlx::query(
            "UPDATE jobs SET status = ?, progress_pct = ?, error_text = COALESCE(?, error_text), finished_at = COALESCE(?, finished_at)
             WHERE id = ?",
        )
        .bind(status)
        .bind(progress_pct.clamp(0, 100))
        .bind(error_text)
        .bind(finished_at)
        .bind(job_id)
        .execute(&self.pool)
        .await
        .map_err(|e| CoreError::Internal(e.to_string()))?;
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    pub async fn complete_render_job(
        &self,
        job_id: &str,
        version_id: &str,
        profile: &str,
        output_path: &str,
        size_bytes: i64,
        duration_ms: i64,
        avg_fps: f64,
        peak_ram_mb: i64,
        sha256: &str,
    ) -> Result<RenderArtifact, CoreError> {
        let render_id = new_id();
        let now = now_utc_iso();

        let mut tx = self
            .pool
            .begin()
            .await
            .map_err(|e| CoreError::Internal(e.to_string()))?;

        sqlx::query(
            "INSERT INTO renders (id, job_id, version_id, profile, output_path, size_bytes, duration_ms, avg_fps, peak_ram_mb, sha256, created_at)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(&render_id)
        .bind(job_id)
        .bind(version_id)
        .bind(profile)
        .bind(output_path)
        .bind(size_bytes)
        .bind(duration_ms)
        .bind(avg_fps)
        .bind(peak_ram_mb)
        .bind(sha256)
        .bind(&now)
        .execute(&mut *tx)
        .await
        .map_err(|e| CoreError::Internal(e.to_string()))?;

        sqlx::query(
            "UPDATE jobs SET status = 'completed', progress_pct = 100, finished_at = ? WHERE id = ?",
        )
        .bind(&now)
        .bind(job_id)
        .execute(&mut *tx)
        .await
        .map_err(|e| CoreError::Internal(e.to_string()))?;

        tx.commit()
            .await
            .map_err(|e| CoreError::Internal(e.to_string()))?;

        Ok(RenderArtifact {
            id: render_id,
            job_id: job_id.to_string(),
            version_id: version_id.to_string(),
            profile: profile.to_string(),
            output_path: output_path.to_string(),
            size_bytes,
            duration_ms,
            avg_fps,
            peak_ram_mb,
            sha256: sha256.to_string(),
            created_at: now,
        })
    }

    pub async fn get_job(&self, id: &str) -> Result<RenderJob, CoreError> {
        let r = sqlx::query(
            "SELECT id, workspace_id, project_id, video_id, version_id, kind, profile, status, progress_pct, error_text, started_at, finished_at
             FROM jobs WHERE id = ?",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| CoreError::Internal(e.to_string()))?
        .ok_or_else(|| CoreError::NotFound(format!("job {id}")))?;

        Ok(RenderJob {
            id: r.get("id"),
            workspace_id: r.get("workspace_id"),
            project_id: r.get("project_id"),
            video_id: r.get("video_id"),
            version_id: r.get("version_id"),
            kind: r.get("kind"),
            profile: r.get("profile"),
            status: r.get("status"),
            progress_pct: r.get("progress_pct"),
            error_text: r.get("error_text"),
            started_at: r.get("started_at"),
            finished_at: r.get("finished_at"),
        })
    }

    pub async fn list_renders(&self, video_id: &str) -> Result<Vec<RenderArtifact>, CoreError> {
        let rows = sqlx::query(
            "SELECT r.id, r.job_id, r.version_id, r.profile, r.output_path, r.size_bytes, r.duration_ms, r.avg_fps, r.peak_ram_mb, r.sha256, r.created_at
             FROM renders r
             JOIN video_versions v ON v.id = r.version_id
             WHERE v.video_id = ?
             ORDER BY r.created_at DESC",
        )
        .bind(video_id)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| CoreError::Internal(e.to_string()))?;

        Ok(rows
            .into_iter()
            .map(|r| RenderArtifact {
                id: r.get("id"),
                job_id: r.get("job_id"),
                version_id: r.get("version_id"),
                profile: r.get("profile"),
                output_path: r.get("output_path"),
                size_bytes: r.get("size_bytes"),
                duration_ms: r.get("duration_ms"),
                avg_fps: r.get("avg_fps"),
                peak_ram_mb: r.get("peak_ram_mb"),
                sha256: r.get("sha256"),
                created_at: r.get("created_at"),
            })
            .collect())
    }
}

fn row_to_video(r: sqlx::sqlite::SqliteRow) -> Video {
    Video {
        id: r.get("id"),
        project_id: r.get("project_id"),
        title: r.get("title"),
        fps: r.get("fps"),
        width: r.get("width"),
        height: r.get("height"),
        compact_summary: r.get("compact_summary"),
        created_at: r.get("created_at"),
        updated_at: r.get("updated_at"),
    }
}

fn row_to_scene(r: sqlx::sqlite::SqliteRow) -> Scene {
    Scene {
        id: r.get("id"),
        video_id: r.get("video_id"),
        order_index: r.get("order_index"),
        name: r.get("name"),
        template_id: r.get("template_id"),
        duration_frames: r.get("duration_frames"),
        config_json: r.get("config_json"),
        content_hash: r.get("content_hash"),
        updated_at: r.get("updated_at"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ms_core::{CreateProjectInput, CreateWorkspaceInput};

    #[tokio::test]
    async fn immutable_versions_and_renders_never_overwrite() {
        let db = Database::connect_in_memory().await.unwrap();
        let ws = db
            .create_workspace(CreateWorkspaceInput {
                name: "Video WS".into(),
                root_path: None,
            })
            .await
            .unwrap();
        let proj = db
            .create_project(CreateProjectInput {
                workspace_id: ws.id.clone(),
                name: "Promo".into(),
                description: None,
            })
            .await
            .unwrap();
        let video = db
            .create_video(
                &proj.id,
                CreateVideoInput {
                    title: "Hero Ad".into(),
                    fps: Some(30),
                    width: Some(1280),
                    height: Some(720),
                },
            )
            .await
            .unwrap();
        let _scene = db
            .create_scene(
                &video.id,
                CreateSceneInput {
                    name: "Intro".into(),
                    template_id: "hero-title".into(),
                    duration_frames: Some(60),
                    config_json: Some(serde_json::json!({"headline":"Hello"})),
                },
            )
            .await
            .unwrap();

        let v1 = db.create_video_version(&video.id, "user").await.unwrap();
        let v2 = db.create_video_version(&video.id, "user").await.unwrap();
        assert_eq!(v1.version_number, 1);
        assert_eq!(v2.version_number, 2);

        let j1 = db
            .create_render_job(&ws.id, &proj.id, &video.id, &v1.id, RenderProfile::Draft)
            .await
            .unwrap();
        db.complete_render_job(
            &j1.id,
            &v1.id,
            "draft",
            "renders/v1.mp4",
            1024,
            500,
            30.0,
            40,
            "abc123",
        )
        .await
        .unwrap();

        let renders = db.list_renders(&video.id).await.unwrap();
        assert_eq!(renders.len(), 1);
        assert_eq!(renders[0].output_path, "renders/v1.mp4");
    }
}
