use anyhow::{Context, Result, bail};
use clap::{Parser, Subcommand};
use notebook::{Block, Note, Store, database_path};

mod design;
mod ui;

#[derive(Parser)]
#[command(version, about = "Local notes for people and agents")]
struct Args {
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand)]
enum Command {
    /// Search notes; returns JSON.
    List {
        #[arg(default_value = "")]
        query: String,
    },
    /// Read a note by its full ID.
    Read { id: String },
    /// Create a note.
    Create {
        #[arg(long, default_value = "")]
        title: String,
        #[arg(long, default_value = "")]
        body: String,
    },
    /// Replace the body with plain text, only if its revision matches.
    Write {
        id: String,
        #[arg(long)]
        revision: i64,
        #[arg(long)]
        body: String,
    },
    /// Append a paragraph, only if its revision matches.
    Append {
        id: String,
        #[arg(long)]
        revision: i64,
        #[arg(long)]
        text: String,
    },
    /// Permanently delete a note, only if its revision matches.
    Delete {
        id: String,
        #[arg(long)]
        revision: i64,
    },
    /// Export all notes as a structured JSON backup.
    Export,
}

fn required(db: &Store, id: &str) -> Result<Note> {
    db.get(id)?.with_context(|| format!("Note not found: {id}"))
}

fn print_json(value: &impl serde::Serialize) -> Result<()> {
    println!("{}", serde_json::to_string_pretty(value)?);
    Ok(())
}

fn main() -> Result<()> {
    let args = Args::parse();
    let db = Store::open(&database_path()?)?;
    match args.command {
        None => ui::run(db),
        Some(Command::List { query }) => print_json(&db.list(&query)?),
        Some(Command::Read { id }) => print_json(&required(&db, &id)?),
        Some(Command::Create { title, body }) => print_json(&db.create(&title, &body)?),
        Some(Command::Write { id, revision, body }) => {
            let mut note = required(&db, &id)?;
            if note.revision != revision {
                bail!("Revision mismatch; read the latest note and retry.");
            }
            note.blocks = vec![Block {
                kind: "paragraph".into(),
                text: body,
                checked: false,
            }];
            print_json(&db.save(&note)?)
        }
        Some(Command::Append { id, revision, text }) => {
            let mut note = required(&db, &id)?;
            if note.revision != revision {
                bail!("Revision mismatch; read the latest note and retry.");
            }
            note.blocks.push(Block {
                kind: "paragraph".into(),
                text,
                checked: false,
            });
            print_json(&db.save(&note)?)
        }
        Some(Command::Delete { id, revision }) => db.delete(&id, revision),
        Some(Command::Export) => print_json(&db.list("")?),
    }
}
