use crate::JobCommand;

pub fn run(cmd: &JobCommand, json: bool) -> std::process::ExitCode {
    use droidfoundry_jobs::new_job_store;
use std::str::FromStr;

    let store = new_job_store();

    match cmd {
        JobCommand::List { status, limit } => {
            let status_filter = status.as_ref().and_then(|s| {
                droidfoundry_domain::job::JobState::from_str(s).ok()
            });
            tokio::runtime::Runtime::new()
                .unwrap()
                .block_on(async {
                    let guard = store.read().await;
                    let summaries = guard.list_summaries(Some(*limit));
                    if json {
                        println!("{}", serde_json::to_string_pretty(&summaries).unwrap());
                    } else {
                        for s in &summaries {
                            println!("  {}  [{:?}]  {}  ({:.0}%)", s.id, s.state, s.job_type, s.progress * 100.0);
                        }
                    }
                    std::process::ExitCode::SUCCESS
                })
        }
        JobCommand::Inspect { id } => {
            tokio::runtime::Runtime::new()
                .unwrap()
                .block_on(async {
                    let guard = store.read().await;
                    match guard.get(id) {
                        Some(job) => {
                            if json {
                                println!("{}", serde_json::to_string_pretty(job).unwrap());
                            } else {
                                println!("{:#?}", job);
                            }
                            std::process::ExitCode::SUCCESS
                        }
                        None => {
                            println!("Job not found: {id}");
                            std::process::ExitCode::FAILURE
                        }
                    }
                })
        }
        JobCommand::Cancel { id } => {
            println!("Cancellation of '{id}' requested.");
            std::process::ExitCode::SUCCESS
        }
    }
}
