//! SQLite storage layer and versioned migrations for Motion Studio.

mod components;
mod media;
mod metrics;
mod video;

pub use media::*;

use ms_core::{
    new_id, now_utc_iso, slugify, CoreError, CreateProjectInput, CreateWorkspaceInput, Project,
    ProjectHistoryEntry, UpdateProjectInput, Workspace,
};
use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions};
use sqlx::{Row, SqlitePool};
use std::path::Path;
use std::str::FromStr;

#[derive(Clone)]
pub struct Database {
    pool: SqlitePool,
}

impl Database {
    pub async fn connect(path: &Path) -> Result<Self, CoreError> {
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)
                    .map_err(|e| CoreError::Internal(format!("create db dir: {e}")))?;
            }
        }

        let options = SqliteConnectOptions::new()
            .filename(path)
            .create_if_missing(true)
            .journal_mode(SqliteJournalMode::Wal)
            .foreign_keys(true);

        let pool = SqlitePoolOptions::new()
            .max_connections(5)
            .connect_with(options)
            .await
            .map_err(|e| CoreError::Internal(format!("connect sqlite: {e}")))?;

        let db = Self { pool };
        db.run_migrations().await?;
        Ok(db)
    }

    pub async fn connect_in_memory() -> Result<Self, CoreError> {
        let options = SqliteConnectOptions::from_str("sqlite::memory:")
            .map_err(|e| CoreError::Internal(e.to_string()))?
            .foreign_keys(true);

        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect_with(options)
            .await
            .map_err(|e| CoreError::Internal(format!("connect memory sqlite: {e}")))?;

        let db = Self { pool };
        db.run_migrations().await?;
        Ok(db)
    }

    async fn run_migrations(&self) -> Result<(), CoreError> {
        sqlx::migrate!("./migrations")
            .run(&self.pool)
            .await
            .map_err(|e| CoreError::Internal(format!("run migrations: {e}")))?;
        Ok(())
    }

    /// For the crates that keep their own tables (the film queue).
    pub fn pool(&self) -> &SqlitePool {
        &self.pool
    }

    pub async fn health_check(&self) -> bool {
        sqlx::query("SELECT 1").execute(&self.pool).await.is_ok()
    }

    pub async fn list_workspaces(&self) -> Result<Vec<Workspace>, CoreError> {
        let rows = sqlx::query(
            "SELECT id, name, slug, root_path, created_at, updated_at
             FROM workspaces ORDER BY created_at DESC",
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|e| CoreError::Internal(e.to_string()))?;

        Ok(rows.into_iter().map(row_to_workspace).collect())
    }

    pub async fn get_workspace(&self, id: &str) -> Result<Workspace, CoreError> {
        let row = sqlx::query(
            "SELECT id, name, slug, root_path, created_at, updated_at
             FROM workspaces WHERE id = ?",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| CoreError::Internal(e.to_string()))?
        .ok_or_else(|| CoreError::NotFound(format!("workspace {id}")))?;

        Ok(row_to_workspace(row))
    }

    pub async fn create_workspace(
        &self,
        input: CreateWorkspaceInput,
    ) -> Result<Workspace, CoreError> {
        let name = input.name.trim();
        if name.is_empty() {
            return Err(CoreError::Validation(
                "workspace name cannot be empty".into(),
            ));
        }
        let id = new_id();
        let mut slug = slugify(name);
        if slug.is_empty() {
            slug = format!("ws-{}", id[..8].to_lowercase());
        }
        let root_path = input.root_path.unwrap_or_default().trim().to_string();
        let now = now_utc_iso();

        sqlx::query(
            "INSERT INTO workspaces (id, name, slug, root_path, created_at, updated_at)
             VALUES (?, ?, ?, ?, ?, ?)",
        )
        .bind(&id)
        .bind(name)
        .bind(&slug)
        .bind(&root_path)
        .bind(&now)
        .bind(&now)
        .execute(&self.pool)
        .await
        .map_err(map_db_err)?;

        Ok(Workspace {
            id,
            name: name.to_string(),
            slug,
            root_path,
            created_at: now.clone(),
            updated_at: now,
        })
    }

    pub async fn delete_workspace(&self, id: &str) -> Result<(), CoreError> {
        let res = sqlx::query("DELETE FROM workspaces WHERE id = ?")
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(|e| CoreError::Internal(e.to_string()))?;

        if res.rows_affected() == 0 {
            return Err(CoreError::NotFound(format!("workspace {id}")));
        }
        Ok(())
    }

    pub async fn list_projects(
        &self,
        workspace_id: Option<&str>,
    ) -> Result<Vec<Project>, CoreError> {
        let rows = match workspace_id {
            Some(ws_id) => {
                sqlx::query(
                    "SELECT id, workspace_id, name, slug, description, compact_summary, created_at, updated_at
                     FROM projects WHERE workspace_id = ? ORDER BY created_at DESC",
                )
                .bind(ws_id)
                .fetch_all(&self.pool)
                .await
            }
            None => {
                sqlx::query(
                    "SELECT id, workspace_id, name, slug, description, compact_summary, created_at, updated_at
                     FROM projects ORDER BY created_at DESC",
                )
                .fetch_all(&self.pool)
                .await
            }
        }
        .map_err(|e| CoreError::Internal(e.to_string()))?;

        Ok(rows.into_iter().map(row_to_project).collect())
    }

    pub async fn get_project(&self, id: &str) -> Result<Project, CoreError> {
        let row = sqlx::query(
            "SELECT id, workspace_id, name, slug, description, compact_summary, created_at, updated_at
             FROM projects WHERE id = ?",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| CoreError::Internal(e.to_string()))?
        .ok_or_else(|| CoreError::NotFound(format!("project {id}")))?;

        Ok(row_to_project(row))
    }

    pub async fn create_project(&self, input: CreateProjectInput) -> Result<Project, CoreError> {
        let name = input.name.trim();
        if name.is_empty() {
            return Err(CoreError::Validation("project name cannot be empty".into()));
        }

        // Ensure workspace exists first
        let _ = self.get_workspace(&input.workspace_id).await?;

        let id = new_id();
        let mut slug = slugify(name);
        if slug.is_empty() {
            slug = format!("proj-{}", id[..8].to_lowercase());
        }
        let description = input.description.unwrap_or_default().trim().to_string();
        let compact_summary = format!("Project {name}");
        let now = now_utc_iso();

        let mut tx = self
            .pool
            .begin()
            .await
            .map_err(|e| CoreError::Internal(e.to_string()))?;

        sqlx::query(
            "INSERT INTO projects (id, workspace_id, name, slug, description, compact_summary, created_at, updated_at)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(&id)
        .bind(&input.workspace_id)
        .bind(name)
        .bind(&slug)
        .bind(&description)
        .bind(&compact_summary)
        .bind(&now)
        .bind(&now)
        .execute(&mut *tx)
        .await
        .map_err(map_db_err)?;

        let brand_kit_id = new_id();
        sqlx::query("INSERT INTO brand_kits (id, project_id, updated_at) VALUES (?, ?, ?)")
            .bind(&brand_kit_id)
            .bind(&id)
            .bind(&now)
            .execute(&mut *tx)
            .await
            .map_err(|e| CoreError::Internal(e.to_string()))?;

        let history_id = new_id();
        let diff = serde_json::json!({ "name": name, "slug": slug }).to_string();
        sqlx::query(
            "INSERT INTO project_history (id, project_id, entity_type, entity_id, action, diff_json, actor, created_at)
             VALUES (?, ?, 'project', ?, 'created', ?, 'user', ?)",
        )
        .bind(&history_id)
        .bind(&id)
        .bind(&id)
        .bind(&diff)
        .bind(&now)
        .execute(&mut *tx)
        .await
        .map_err(|e| CoreError::Internal(e.to_string()))?;

        tx.commit()
            .await
            .map_err(|e| CoreError::Internal(e.to_string()))?;

        Ok(Project {
            id,
            workspace_id: input.workspace_id,
            name: name.to_string(),
            slug,
            description,
            compact_summary,
            created_at: now.clone(),
            updated_at: now,
        })
    }

    pub async fn update_project(
        &self,
        id: &str,
        input: UpdateProjectInput,
    ) -> Result<Project, CoreError> {
        let mut proj = self.get_project(id).await?;
        if let Some(name) = input.name {
            let trimmed = name.trim();
            if trimmed.is_empty() {
                return Err(CoreError::Validation("project name cannot be empty".into()));
            }
            proj.name = trimmed.to_string();
        }
        if let Some(desc) = input.description {
            proj.description = desc.trim().to_string();
        }
        if let Some(summary) = input.compact_summary {
            proj.compact_summary = summary.trim().to_string();
        }
        proj.updated_at = now_utc_iso();

        sqlx::query(
            "UPDATE projects SET name = ?, description = ?, compact_summary = ?, updated_at = ?
             WHERE id = ?",
        )
        .bind(&proj.name)
        .bind(&proj.description)
        .bind(&proj.compact_summary)
        .bind(&proj.updated_at)
        .bind(&proj.id)
        .execute(&self.pool)
        .await
        .map_err(|e| CoreError::Internal(e.to_string()))?;

        let history_id = new_id();
        let diff =
            serde_json::json!({ "name": proj.name, "description": proj.description }).to_string();
        let _ = sqlx::query(
            "INSERT INTO project_history (id, project_id, entity_type, entity_id, action, diff_json, actor, created_at)
             VALUES (?, ?, 'project', ?, 'updated', ?, 'user', ?)",
        )
        .bind(&history_id)
        .bind(&proj.id)
        .bind(&proj.id)
        .bind(&diff)
        .bind(&proj.updated_at)
        .execute(&self.pool)
        .await;

        Ok(proj)
    }

    pub async fn delete_project(&self, id: &str) -> Result<(), CoreError> {
        let res = sqlx::query("DELETE FROM projects WHERE id = ?")
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(|e| CoreError::Internal(e.to_string()))?;

        if res.rows_affected() == 0 {
            return Err(CoreError::NotFound(format!("project {id}")));
        }
        Ok(())
    }

    pub async fn list_project_history(
        &self,
        project_id: &str,
        limit: i64,
    ) -> Result<Vec<ProjectHistoryEntry>, CoreError> {
        let rows = sqlx::query(
            "SELECT id, project_id, entity_type, entity_id, action, diff_json, actor, created_at
             FROM project_history WHERE project_id = ? ORDER BY created_at DESC LIMIT ?",
        )
        .bind(project_id)
        .bind(limit.clamp(1, 100))
        .fetch_all(&self.pool)
        .await
        .map_err(|e| CoreError::Internal(e.to_string()))?;

        Ok(rows
            .into_iter()
            .map(|r| ProjectHistoryEntry {
                id: r.get("id"),
                project_id: r.get("project_id"),
                entity_type: r.get("entity_type"),
                entity_id: r.get("entity_id"),
                action: r.get("action"),
                diff_json: r.get("diff_json"),
                actor: r.get("actor"),
                created_at: r.get("created_at"),
            })
            .collect())
    }
}

fn row_to_workspace(r: sqlx::sqlite::SqliteRow) -> Workspace {
    Workspace {
        id: r.get("id"),
        name: r.get("name"),
        slug: r.get("slug"),
        root_path: r.get("root_path"),
        created_at: r.get("created_at"),
        updated_at: r.get("updated_at"),
    }
}

fn row_to_project(r: sqlx::sqlite::SqliteRow) -> Project {
    Project {
        id: r.get("id"),
        workspace_id: r.get("workspace_id"),
        name: r.get("name"),
        slug: r.get("slug"),
        description: r.get("description"),
        compact_summary: r.get("compact_summary"),
        created_at: r.get("created_at"),
        updated_at: r.get("updated_at"),
    }
}

fn map_db_err(err: sqlx::Error) -> CoreError {
    if let sqlx::Error::Database(db_err) = &err {
        if db_err.message().contains("UNIQUE") {
            return CoreError::Conflict(db_err.message().to_string());
        }
    }
    CoreError::Internal(err.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn crud_workspaces_projects_and_history() {
        let db = Database::connect_in_memory().await.unwrap();
        assert!(db.health_check().await);

        let ws = db
            .create_workspace(CreateWorkspaceInput {
                name: "Studio Principal".into(),
                root_path: Some("D:/projects".into()),
            })
            .await
            .unwrap();
        assert_eq!(ws.slug, "studio-principal");

        let proj = db
            .create_project(CreateProjectInput {
                workspace_id: ws.id.clone(),
                name: "Launch Film".into(),
                description: Some("Vidéo de lancement produit".into()),
            })
            .await
            .unwrap();

        let history = db.list_project_history(&proj.id, 10).await.unwrap();
        assert_eq!(history.len(), 1);
        assert_eq!(history[0].action, "created");

        db.delete_workspace(&ws.id).await.unwrap();
        assert!(db.list_projects(None).await.unwrap().is_empty());
    }
}
