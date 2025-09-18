use clap::Parser;
use std::env;
use std::fs::{create_dir_all, read_dir, OpenOptions, File};
use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::process::Command;

#[derive(Parser)]
#[command(name = "nb")]
#[command(about = "A simple note-taking tool")]
struct Cli {
    #[arg(short, long)]
    edit: bool,
    
    filename: Option<String>,
    
    #[arg(trailing_var_arg = true)]
    note_content: Vec<String>,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();
    
    let jot_dir = get_jot_directory()?;
    create_dir_all(&jot_dir)?;
    
    if cli.edit {
        open_editor(&jot_dir)?;
    } else if let Some(filename) = cli.filename {
        if cli.note_content.is_empty() {
            // No content provided, open the file in editor
            open_file_in_editor(&jot_dir, &filename)?;
        } else {
            append_note(&jot_dir, &filename, &cli.note_content)?;
        }
    } else {
        // No arguments provided, show usage or list entries
        show_entries_or_usage(&jot_dir)?;
    }
    
    Ok(())
}

fn get_jot_directory() -> Result<PathBuf, Box<dyn std::error::Error>> {
    let home = env::var("HOME")?;
    Ok(PathBuf::from(home).join("nb"))
}

fn append_note(jot_dir: &PathBuf, filename: &str, note_words: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    let note_content = note_words.join(" ");
    let file_path = jot_dir.join(filename);
    
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(&file_path)?;
    
    writeln!(file, "{}", note_content)?;
    
    Ok(())
}

fn open_editor(jot_dir: &PathBuf) -> Result<(), Box<dyn std::error::Error>> {
    let editor = env::var("EDITOR").unwrap_or_else(|_| "vim".to_string());
    
    let status = Command::new(&editor)
        .arg(jot_dir)
        .status()?;
    
    if !status.success() {
        eprintln!("Editor exited with non-zero status");
        std::process::exit(1);
    }
    
    Ok(())
}

fn open_file_in_editor(jot_dir: &PathBuf, filename: &str) -> Result<(), Box<dyn std::error::Error>> {
    let editor = env::var("EDITOR").unwrap_or_else(|_| "vim".to_string());
    let file_path = jot_dir.join(filename);
    
    let status = Command::new(&editor)
        .arg(&file_path)
        .status()?;
    
    if !status.success() {
        eprintln!("Editor exited with non-zero status");
        std::process::exit(1);
    }
    
    Ok(())
}

fn show_entries_or_usage(jot_dir: &PathBuf) -> Result<(), Box<dyn std::error::Error>> {
    match read_dir(jot_dir) {
        Ok(entries) => {
            let mut files = Vec::new();
            for entry in entries {
                if let Ok(entry) = entry {
                    if let Some(filename) = entry.file_name().to_str() {
                        if !filename.starts_with('.') {  // Skip hidden files
                            files.push(filename.to_string());
                        }
                    }
                }
            }
            
            if files.is_empty() {
                show_usage();
            } else {
                files.sort();
                for filename in files {
                    let file_path = jot_dir.join(&filename);
                    let line_count = count_lines(&file_path)?;
                    println!("[{}] {}", line_count, filename);
                }
            }
        },
        Err(_) => {
            show_usage();
        }
    }
    Ok(())
}

fn count_lines(file_path: &PathBuf) -> Result<usize, Box<dyn std::error::Error>> {
    let file = File::open(file_path)?;
    let reader = BufReader::new(file);
    Ok(reader.lines().count())
}

fn show_usage() {
    println!("nb - A simple note-taking tool");
    println!("");
    println!("Usage:");
    println!("  nb                       # List existing notes");
    println!("  nb <key>                 # Open note in editor");
    println!("  nb <key> <content...>    # Append content to note");
    println!("");
    println!("Notes are stored in ~/nb/");
}
