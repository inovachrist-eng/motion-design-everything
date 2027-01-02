use crate::Database;
use ms_core::{CoreError, OptimizationRecommendation};
use sqlx::Row;

impl Database {
    pub async fn save_recommendation(
        &self,
        rec: &OptimizationRecommendation,
    ) -> Result<(), CoreError> {
        sqlx::query(
            "INSERT INTO optimization_recommendations
             (id, project_id, video_id, severity, problem, evidence_json, probable_cause, proposed_solution, estimated_gain, regression_risk, status, created_at)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(&rec.id)
        .bind(&rec.project_id)
        .bind(&rec.video_id)
        .bind(&rec.severity)
        .bind(&rec.problem)
        .bind(&rec.evidence_json)
        .bind(&rec.probable_cause)
        .bind(&rec.proposed_solution)
        .bind(&rec.estimated_gain)
        .bind(&rec.regression_risk)
        .bind(&rec.status)
        .bind(&rec.created_at)
        .execute(&self.pool)
        .await
        .map_err(|e| CoreError::Internal(e.to_string()))?;
        Ok(())
    }

    pub async fn list_recommendations(
        &self,
        project_id: Option<&str>,
    ) -> Result<Vec<OptimizationRecommendation>, CoreError> {
        let rows = match project_id {
            Some(pid) => {
                sqlx::query(
                    "SELECT id, project_id, video_id, severity, problem, evidence_json, probable_cause, proposed_solution, estimated_gain, regression_risk, status, created_at
                     FROM optimization_recommendations WHERE project_id = ? ORDER BY created_at DESC LIMIT 50",
                )
                .bind(pid)
                .fetch_all(&self.pool)
                .await
            }
            None => {
                sqlx::query(
                    "SELECT id, project_id, video_id, severity, problem, evidence_json, probable_cause, proposed_solution, estimated_gain, regression_risk, status, created_at
                     FROM optimization_recommendations ORDER BY created_at DESC LIMIT 50",
                )
                .fetch_all(&self.pool)
                .await
            }
        }
        .map_err(|e| CoreError::Internal(e.to_string()))?;

        Ok(rows
            .into_iter()
            .map(|r| OptimizationRecommendation {
                id: r.get("id"),
                project_id: r.get("project_id"),
                video_id: r.get("video_id"),
                severity: r.get("severity"),
                problem: r.get("problem"),
                evidence_json: r.get("evidence_json"),
                probable_cause: r.get("probable_cause"),
                proposed_solution: r.get("proposed_solution"),
                estimated_gain: r.get("estimated_gain"),
                regression_risk: r.get("regression_risk"),
                status: r.get("status"),
                created_at: r.get("created_at"),
            })
            .collect())
    }

    pub async fn prune_old_metrics(&self, keep_last: i64) -> Result<u64, CoreError> {
        let res = sqlx::query(
            "DELETE FROM metric_samples WHERE id NOT IN (
                SELECT id FROM metric_samples ORDER BY ts DESC LIMIT ?
            )",
        )
        .bind(keep_last.max(10))
        .execute(&self.pool)
        .await
        .map_err(|e| CoreError::Internal(e.to_string()))?;
        Ok(res.rows_affected())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ms_core::{new_id, now_utc_iso};

    #[tokio::test]
    async fn saves_and_lists_optimization_recommendations() {
        let db = Database::connect_in_memory().await.unwrap();
        let rec = OptimizationRecommendation {
            id: new_id(),
            project_id: "p1".into(),
            video_id: "v1".into(),
            severity: "high".into(),
            problem: "RAM +35%".into(),
            evidence_json: "{}".into(),
            probable_cause: "Images chargées plusieurs fois".into(),
            proposed_solution: "Cache partagé SHA-256".into(),
            estimated_gain: "-30% RAM".into(),
            regression_risk: "Faible".into(),
            status: "open".into(),
            created_at: now_utc_iso(),
        };
        db.save_recommendation(&rec).await.unwrap();
        let all = db.list_recommendations(Some("p1")).await.unwrap();
        assert_eq!(all.len(), 1);
        assert_eq!(all[0].problem, "RAM +35%");
    }
}
