use crate::Database;
use ms_core::{
    new_id, now_utc_iso, ComponentAdapterRecord, CoreError, ExternalProjectScan,
    RegisterSharedComponentInput, SharedComponentRecord,
};
use sqlx::Row;

impl Database {
    pub async fn save_external_scan(
        &self,
        project_id: &str,
        scan: &ExternalProjectScan,
    ) -> Result<(), CoreError> {
        let _ = self.get_project(project_id).await?;
        let now = now_utc_iso();
        let conn_id = new_id();
        let colors_json =
            serde_json::to_string(&scan.brand_tokens.colors).unwrap_or_else(|_| "[]".into());
        let typography_json =
            serde_json::to_string(&scan.brand_tokens.fonts).unwrap_or_else(|_| "[]".into());
        let radii_json =
            serde_json::to_string(&scan.brand_tokens.radii).unwrap_or_else(|_| "[]".into());
        let summary = format!(
            "External {} project ({} components, {} colors)",
            scan.framework,
            scan.component_count,
            scan.brand_tokens.colors.len()
        );

        let mut tx = self
            .pool
            .begin()
            .await
            .map_err(|e| CoreError::Internal(e.to_string()))?;

        sqlx::query("DELETE FROM external_project_connections WHERE project_id = ?")
            .bind(project_id)
            .execute(&mut *tx)
            .await
            .map_err(|e| CoreError::Internal(e.to_string()))?;

        sqlx::query(
            "INSERT INTO external_project_connections (id, project_id, local_path, framework, last_scan_at, tree_fingerprint)
             VALUES (?, ?, ?, ?, ?, ?)",
        )
        .bind(&conn_id)
        .bind(project_id)
        .bind(&scan.local_path)
        .bind(&scan.framework)
        .bind(&scan.scanned_at)
        .bind(&scan.tree_fingerprint)
        .execute(&mut *tx)
        .await
        .map_err(|e| CoreError::Internal(e.to_string()))?;

        sqlx::query(
            "UPDATE brand_kits SET colors_json = ?, typography_json = ?, radii_json = ?, updated_at = ?
             WHERE project_id = ?",
        )
        .bind(&colors_json)
        .bind(&typography_json)
        .bind(&radii_json)
        .bind(&now)
        .bind(project_id)
        .execute(&mut *tx)
        .await
        .map_err(|e| CoreError::Internal(e.to_string()))?;

        sqlx::query("UPDATE projects SET compact_summary = ?, updated_at = ? WHERE id = ?")
            .bind(&summary)
            .bind(&now)
            .bind(project_id)
            .execute(&mut *tx)
            .await
            .map_err(|e| CoreError::Internal(e.to_string()))?;

        tx.commit()
            .await
            .map_err(|e| CoreError::Internal(e.to_string()))?;
        Ok(())
    }

    pub async fn register_shared_component(
        &self,
        input: RegisterSharedComponentInput,
    ) -> Result<SharedComponentRecord, CoreError> {
        let name = input.name.trim();
        if name.is_empty() {
            return Err(CoreError::Validation(
                "component name cannot be empty".into(),
            ));
        }
        let id = new_id();
        let now = now_utc_iso();
        let props_json = serde_json::to_string(&input.props).unwrap_or_else(|_| "[]".into());
        let deps_json = serde_json::to_string(&input.dependencies).unwrap_or_else(|_| "[]".into());
        let sources_json =
            serde_json::to_string(&input.source_projects).unwrap_or_else(|_| "[]".into());
        let score = input.confidence_score.clamp(0, 100);

        sqlx::query(
            "INSERT INTO shared_components (id, name, version, category, props_schema_json, dependencies_json, confidence_score, source_projects_json, created_at)
             VALUES (?, ?, '1.0.0', ?, ?, ?, ?, ?, ?)",
        )
        .bind(&id)
        .bind(name)
        .bind(&input.category)
        .bind(&props_json)
        .bind(&deps_json)
        .bind(score)
        .bind(&sources_json)
        .bind(&now)
        .execute(&self.pool)
        .await
        .map_err(crate::map_db_err)?;

        Ok(SharedComponentRecord {
            id,
            name: name.to_string(),
            version: "1.0.0".into(),
            category: input.category,
            props_schema_json: props_json,
            dependencies_json: deps_json,
            confidence_score: score,
            source_projects_json: sources_json,
            created_at: now,
        })
    }

    pub async fn search_shared_components(
        &self,
        query: Option<&str>,
        category: Option<&str>,
    ) -> Result<Vec<SharedComponentRecord>, CoreError> {
        let rows = sqlx::query(
            "SELECT id, name, version, category, props_schema_json, dependencies_json, confidence_score, source_projects_json, created_at
             FROM shared_components ORDER BY confidence_score DESC, created_at DESC",
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|e| CoreError::Internal(e.to_string()))?;

        let q = query.map(|s| s.trim().to_ascii_lowercase());
        let cat = category.map(|s| s.trim().to_ascii_lowercase());

        Ok(rows
            .into_iter()
            .map(|r| SharedComponentRecord {
                id: r.get("id"),
                name: r.get("name"),
                version: r.get("version"),
                category: r.get("category"),
                props_schema_json: r.get("props_schema_json"),
                dependencies_json: r.get("dependencies_json"),
                confidence_score: r.get("confidence_score"),
                source_projects_json: r.get("source_projects_json"),
                created_at: r.get("created_at"),
            })
            .filter(|item| {
                let ok_cat = cat
                    .as_deref()
                    .is_none_or(|c| c.is_empty() || item.category.to_ascii_lowercase() == c);
                let ok_q = q.as_deref().is_none_or(|needle| {
                    needle.is_empty()
                        || item.name.to_ascii_lowercase().contains(needle)
                        || item.props_schema_json.to_ascii_lowercase().contains(needle)
                });
                ok_cat && ok_q
            })
            .collect())
    }

    pub async fn create_component_adapter(
        &self,
        component_id: &str,
        project_id: &str,
        adapter_path: &str,
        token_mapping_json: &str,
    ) -> Result<ComponentAdapterRecord, CoreError> {
        let id = new_id();
        let now = now_utc_iso();
        sqlx::query(
            "INSERT INTO component_adapters (id, component_id, project_id, adapter_path, token_mapping_json, status, created_at)
             VALUES (?, ?, ?, ?, ?, 'validated', ?)",
        )
        .bind(&id)
        .bind(component_id)
        .bind(project_id)
        .bind(adapter_path)
        .bind(token_mapping_json)
        .bind(&now)
        .execute(&self.pool)
        .await
        .map_err(|e| CoreError::Internal(e.to_string()))?;

        Ok(ComponentAdapterRecord {
            id,
            component_id: component_id.to_string(),
            project_id: project_id.to_string(),
            adapter_path: adapter_path.to_string(),
            token_mapping_json: token_mapping_json.to_string(),
            status: "validated".into(),
            created_at: now,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ms_core::{CreateProjectInput, CreateWorkspaceInput};

    #[tokio::test]
    async fn registers_searches_and_adapts_shared_component_across_two_projects() {
        let db = Database::connect_in_memory().await.unwrap();
        let ws = db
            .create_workspace(CreateWorkspaceInput {
                name: "Conv WS".into(),
                root_path: None,
            })
            .await
            .unwrap();
        let p1 = db
            .create_project(CreateProjectInput {
                workspace_id: ws.id.clone(),
                name: "SaaS Dark".into(),
                description: None,
            })
            .await
            .unwrap();
        let p2 = db
            .create_project(CreateProjectInput {
                workspace_id: ws.id.clone(),
                name: "Ecom Light".into(),
                description: None,
            })
            .await
            .unwrap();

        let comp = db
            .register_shared_component(RegisterSharedComponentInput {
                name: "SharedButton".into(),
                category: "button".into(),
                props: vec!["label".into(), "onClick".into()],
                dependencies: vec!["lucide-react".into()],
                confidence_score: 92,
                source_projects: vec![p1.id.clone(), p2.id.clone()],
            })
            .await
            .unwrap();

        let found = db
            .search_shared_components(Some("button"), Some("button"))
            .await
            .unwrap();
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].id, comp.id);

        let a1 = db
            .create_component_adapter(
                &comp.id,
                &p1.id,
                "adapters/saas-button.ts",
                r##"{"accent":"#3B82F6"}"##,
            )
            .await
            .unwrap();
        let a2 = db
            .create_component_adapter(
                &comp.id,
                &p2.id,
                "adapters/ecom-button.ts",
                r##"{"accent":"#10B981"}"##,
            )
            .await
            .unwrap();
        assert_ne!(a1.token_mapping_json, a2.token_mapping_json);
    }
}
