use anyhow::anyhow;
use serde::{Deserialize, Serialize};
use std::fs::{self, File, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;

use crate::utils::paths::data_dir;

use super::embedder::cosine_similarity;

#[derive(Serialize, Deserialize)]
pub struct RagEntry {
    pub id: String,
    pub folder_id: String,
    pub chat_id: String,
    pub chunk_index: u32,
    pub text: String,
    pub message_id: String,
    pub created_at: i64,
    pub vector: Vec<f32>,
}

pub struct SearchResult {
    pub text: String,
    pub score: f32,
    pub chat_id: String,
}

fn index_path(folder_id: &str) -> PathBuf {
    data_dir()
        .join("folders")
        .join(folder_id)
        .join("rag")
        .join("index.jsonl")
}

pub fn insert(folder_id: &str, entry: &RagEntry) -> anyhow::Result<()> {
    let path = index_path(folder_id);
    fs::create_dir_all(path.parent().unwrap())?;
    let mut f = OpenOptions::new().create(true).append(true).open(&path)?;
    let line = serde_json::to_string(entry)? + "\n";
    f.write_all(line.as_bytes())?;
    Ok(())
}

pub fn search(folder_id: &str, query_vec: &[f32], top_k: usize, min_score: f32) -> anyhow::Result<Vec<SearchResult>> {
    let path = index_path(folder_id);
    if !path.exists() {
        return Ok(vec![]);
    }

    let file = File::open(&path)?;
    let reader = BufReader::new(file);
    let mut scored: Vec<(f32, String, String)> = Vec::new(); // (score, text, chat_id)

    for line in reader.lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        let entry: RagEntry = match serde_json::from_str(&line) {
            Ok(e) => e,
            Err(_) => continue,
        };
        let score = cosine_similarity(query_vec, &entry.vector);
        if score >= min_score {
            scored.push((score, entry.text, entry.chat_id));
        }
    }

    scored.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
    scored.truncate(top_k);

    Ok(scored
        .into_iter()
        .map(|(score, text, chat_id)| SearchResult { text, score, chat_id })
        .collect())
}

pub fn clear(folder_id: &str) -> anyhow::Result<usize> {
    let path = index_path(folder_id);
    if !path.exists() {
        return Ok(0);
    }
    // Count before clearing
    let count = {
        let file = File::open(&path)?;
        BufReader::new(file).lines().filter(|l| l.as_ref().map(|s| !s.trim().is_empty()).unwrap_or(false)).count()
    };
    fs::write(&path, "")?;
    Ok(count)
}

pub fn entry_id(folder_id: &str, chat_id: &str, chunk_index: u32) -> String {
    format!("{}_{}_{}", folder_id, chat_id, chunk_index)
}

pub fn now_secs() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as i64
}
