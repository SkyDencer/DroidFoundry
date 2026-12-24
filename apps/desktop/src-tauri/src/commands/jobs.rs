use droidfoundry_domain::job::JobDetail;
use droidfoundry_jobs::{new_job_store, JobStore};
use std::sync::OnceLock;

fn job_store() -> &'static JobStore {
    static STORE: OnceLock<JobStore> = OnceLock::new();
    STORE.get_or_init(new_job_store)
}

#[tauri::command]
pub async fn job_list() -> Result<Vec<droidfoundry_domain::job::JobSummary>, String> {
    let store = job_store();
    let guard = store.read().await;
    Ok(guard.list_summaries(Some(50)))
}

#[tauri::command]
pub async fn job_get(job_id: String) -> Result<JobDetail, String> {
    let store = job_store();
    let guard = store.read().await;
    guard.get(&job_id).cloned().ok_or_else(|| format!("job not found: {job_id}"))
}
