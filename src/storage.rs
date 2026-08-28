use anyhow::Result;
use sled::Db;
use uuid::Uuid;
use crate::models::{Snapshot, Branch};
use std::path::Path;

pub struct Storage {
    db: Db,
}

impl Storage {
    pub fn new<P: AsRef<Path>>(path: P) -> Result<Self> {
        let db = sled::open(path)?;
        Ok(Self { db })
    }

    pub fn save_snapshot(&self, snapshot: &Snapshot) -> Result<()> {
        let key = format!("snapshot:{}", snapshot.id);
        let value = serde_json::to_vec(snapshot)?;
        self.db.insert(key, value)?;
        
        // Update branch head
        self.update_branch_head(snapshot.branch_id, snapshot.id)?;
        
        self.db.flush()?;
        Ok(())
    }

    pub fn get_snapshot(&self, id: Uuid) -> Result<Option<Snapshot>> {
        let key = format!("snapshot:{}", id);
        if let Some(data) = self.db.get(key)? {
            let snapshot = serde_json::from_slice(&data)?;
            Ok(Some(snapshot))
        } else {
            Ok(None)
        }
    }

    pub fn save_branch(&self, branch: &Branch) -> Result<()> {
        let key = format!("branch:{}", branch.id);
        let value = serde_json::to_vec(branch)?;
        self.db.insert(key, value)?;
        self.db.flush()?;
        Ok(())
    }

    pub fn get_branch(&self, id: Uuid) -> Result<Option<Branch>> {
        let key = format!("branch:{}", id);
        if let Some(data) = self.db.get(key)? {
            let branch = serde_json::from_slice(&data)?;
            Ok(Some(branch))
        } else {
            Ok(None)
        }
    }

    pub fn list_branches(&self) -> Result<Vec<Branch>> {
        let mut branches = Vec::new();
        for item in self.db.scan_prefix("branch:") {
            let (_, data) = item?;
            let branch = serde_json::from_slice(&data)?;
            branches.push(branch);
        }
        Ok(branches)
    }

    fn update_branch_head(&self, branch_id: Uuid, head_id: Uuid) -> Result<()> {
        if let Some(mut branch) = self.get_branch(branch_id)? {
            branch.head_id = Some(head_id);
            self.save_branch(&branch)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::Snapshot;
    use chrono::Utc;
    use std::collections::HashMap;
    use tempfile::tempdir;

    #[test]
    fn test_save_and_get_snapshot() {
        let dir = tempdir().unwrap();
        let storage = Storage::new(dir.path()).unwrap();
        
        let branch_id = Uuid::new_v4();
        let branch = Branch {
            id: branch_id,
            name: "test".to_string(),
            head_id: None,
            created_at: Utc::now(),
        };
        storage.save_branch(&branch).unwrap();

        let snapshot = Snapshot {
            id: Uuid::new_v4(),
            parent_id: None,
            branch_id,
            timestamp: Utc::now(),
            metadata: HashMap::new(),
            data: serde_json::json!({"test": "data"}),
        };

        storage.save_snapshot(&snapshot).unwrap();
        let retrieved = storage.get_snapshot(snapshot.id).unwrap().unwrap();
        assert_eq!(retrieved.id, snapshot.id);
        
        let updated_branch = storage.get_branch(branch_id).unwrap().unwrap();
        assert_eq!(updated_branch.head_id, Some(snapshot.id));
    }
}
