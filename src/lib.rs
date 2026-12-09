use anyhow::{Context, Result, bail};
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Block {
    pub kind: String,
    pub text: String,
    #[serde(default)]
    pub checked: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Note {
    pub id: String,
    pub title: String,
    pub blocks: Vec<Block>,
    pub revision: i64,
    pub updated: i64,
    pub folder: String,
}

pub fn database_path() -> Result<PathBuf> {
    if let Some(path) = std::env::var_os("NOTEBOOK_DB") {
        return Ok(path.into());
    }
    let dirs = directories::ProjectDirs::from("", "", "Notebook")
        .context("Could not determine a local data directory; set NOTEBOOK_DB")?;
    Ok(dirs.data_local_dir().join("notes.db"))
}

pub struct Store(Connection);

impl Store {
    pub fn open(path: &Path) -> Result<Self> {
        if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
            std::fs::create_dir_all(parent)?;
        }
        let conn = Connection::open(path)?;
        conn.busy_timeout(std::time::Duration::from_secs(3))?;
        conn.execute_batch(
            "PRAGMA journal_mode=WAL;
             CREATE TABLE IF NOT EXISTS notes (
               id TEXT PRIMARY KEY, title TEXT NOT NULL, blocks TEXT NOT NULL,
               revision INTEGER NOT NULL DEFAULT 1, updated INTEGER NOT NULL,
               folder TEXT NOT NULL DEFAULT ''
             );",
        )?;
        Ok(Self(conn))
    }

    pub fn list(&self, query: &str) -> Result<Vec<Note>> {
        let mut stmt = self.0.prepare("SELECT id,title,blocks,revision,updated,folder FROM notes ORDER BY updated DESC, rowid DESC")?;
        let notes = stmt
            .query_map([], |row| {
                let json: String = row.get(2)?;
                let blocks = serde_json::from_str(&json).map_err(|e| {
                    rusqlite::Error::FromSqlConversionFailure(
                        2,
                        rusqlite::types::Type::Text,
                        Box::new(e),
                    )
                })?;
                Ok(Note {
                    id: row.get(0)?,
                    title: row.get(1)?,
                    blocks,
                    revision: row.get(3)?,
                    updated: row.get(4)?,
                    folder: row.get(5)?,
                })
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        let q = query.to_lowercase();
        Ok(notes
            .into_iter()
            .filter(|n| {
                n.title.to_lowercase().contains(&q)
                    || n.blocks.iter().any(|b| b.text.to_lowercase().contains(&q))
            })
            .collect())
    }

    pub fn get(&self, id: &str) -> Result<Option<Note>> {
        Ok(self.list("")?.into_iter().find(|n| n.id == id))
    }

    pub fn create(&self, title: &str, text: &str) -> Result<Note> {
        let id = uuid::Uuid::new_v4().to_string();
        let blocks = vec![Block {
            kind: "paragraph".into(),
            text: text.into(),
            checked: false,
        }];
        self.0.execute("INSERT INTO notes(id,title,blocks,revision,updated,folder) VALUES (?1,?2,?3,1,unixepoch(),'')", params![id, title, serde_json::to_string(&blocks)?])?;
        self.get(&id)?.context("Created note not found")
    }

    pub fn save(&self, note: &Note) -> Result<Note> {
        let changed = self.0.execute("UPDATE notes SET title=?1, blocks=?2, folder=?3, revision=revision+1, updated=unixepoch() WHERE id=?4 AND revision=?5",
            params![note.title, serde_json::to_string(&note.blocks)?, note.folder, note.id, note.revision])?;
        if changed == 0 {
            bail!(
                "Note changed or was deleted. Reload before saving; your edits were not written."
            );
        }
        self.get(&note.id)?.context("Saved note not found")
    }

    pub fn delete(&self, id: &str, revision: i64) -> Result<()> {
        if self.0.execute(
            "DELETE FROM notes WHERE id=?1 AND revision=?2",
            params![id, revision],
        )? == 0
        {
            bail!("Note changed or was deleted. Reload before deleting.");
        }
        Ok(())
    }

    pub fn exists(&self, id: &str) -> Result<bool> {
        Ok(self
            .0
            .query_row("SELECT 1 FROM notes WHERE id=?1", [id], |_| Ok(()))
            .optional()?
            .is_some())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn store() -> Store {
        Store::open(Path::new(":memory:")).unwrap()
    }

    #[test]
    fn search_finds_title_and_content_case_insensitively() {
        let db = store();
        db.create("Plans", "Buy Milk").unwrap();
        assert_eq!(db.list("MILK").unwrap().len(), 1);
        assert_eq!(db.list("plans").unwrap().len(), 1);
        assert!(db.list("missing").unwrap().is_empty());
    }

    #[test]
    fn stale_edits_cannot_overwrite_newer_changes() {
        let db = store();
        let old = db.create("Title", "Original").unwrap();
        let mut newer = old.clone();
        newer.blocks[0].text = "Newer".into();
        db.save(&newer).unwrap();
        assert!(db.save(&old).is_err());
        assert_eq!(db.get(&old.id).unwrap().unwrap().blocks[0].text, "Newer");
        assert!(db.delete(&old.id, old.revision).is_err());
    }
}
