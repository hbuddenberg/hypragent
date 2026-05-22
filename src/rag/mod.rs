pub mod chunker;
pub mod embedder;
pub mod index;

use crate::state::Message;
use crate::storage::RagConfig;
use embedder::Embedder;
use index::RagEntry;

/// Index a message: chunk → embed → insert into folder index.
/// Errors are non-fatal; caller should warn but not fail the whole request.
pub async fn index_message(
    folder_id: &str,
    chat_id: &str,
    msg: &Message,
    embedder: &Embedder,
    config: &RagConfig,
) -> anyhow::Result<()> {
    let chunks = chunker::chunk(&msg.content, config.chunk_size, config.chunk_overlap);
    if chunks.is_empty() {
        return Ok(());
    }

    let texts: Vec<&str> = chunks.iter().map(|c| c.text.as_str()).collect();
    let vectors = embedder.embed_batch(&texts).await?;

    for (chunk, vector) in chunks.into_iter().zip(vectors.into_iter()) {
        let entry = RagEntry {
            id: index::entry_id(folder_id, chat_id, chunk.index),
            folder_id: folder_id.to_string(),
            chat_id: chat_id.to_string(),
            chunk_index: chunk.index,
            text: chunk.text,
            message_id: format!("{}_{}_{}", folder_id, chat_id, msg.timestamp),
            created_at: index::now_secs(),
            vector,
        };
        index::insert(folder_id, &entry)?;
    }

    Ok(())
}

/// Search for relevant context and format it for injection into the system prompt.
/// Returns empty string if nothing relevant is found (score < min_score).
pub async fn search_context(
    folder_id: &str,
    query: &str,
    embedder: &Embedder,
    top_k: usize,
) -> anyhow::Result<String> {
    let query_vec = embedder.embed_one(query).await?;
    let results = index::search(folder_id, &query_vec, top_k, 0.7)?;

    if results.is_empty() {
        return Ok(String::new());
    }

    let mut ctx = "Contexto relevante de conversaciones anteriores:\n".to_string();
    for r in &results {
        ctx.push_str(&format!("- {}\n", r.text.trim()));
    }
    Ok(ctx)
}

/// Clear the RAG index for a folder. Returns the number of chunks removed.
pub fn clear_index(folder_id: &str) -> anyhow::Result<usize> {
    index::clear(folder_id)
}
