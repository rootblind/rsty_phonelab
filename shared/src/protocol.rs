use rocket::tokio;
use std::time::{Duration, SystemTime};

pub async fn cleanup_tmp_dir(path: &str, max_age: Duration) {
    let mut entries = match tokio::fs::read_dir(path).await {
        Ok(e) => e,
        Err(_) => return,
    };

    while let Ok(Some(entry)) = entries.next_entry().await {
        let file_name = entry.file_name();
        if let Some(name) = file_name.to_str() {
            if name == ".gitkeep" {
                continue;
            }
        }
        let metadata = match entry.metadata().await {
            Ok(m) => m,
            Err(_) => continue,
        };

        let modified = match metadata.modified() {
            Ok(m) => m,
            Err(_) => continue,
        };

        let age = match SystemTime::now().duration_since(modified) {
            Ok(a) => a,
            Err(_) => continue,
        };

        if age > max_age {
            let _ = tokio::fs::remove_file(entry.path()).await;
        }
    }
}
