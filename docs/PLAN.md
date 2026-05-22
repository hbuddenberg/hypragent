# Implementation Plan — hyprAgent (v2)

> **Actualizado: Mayo 2026**
> Este plan parte del estado real del código. Las fases 0-1 del plan original están implementadas
> (daemon, IPC, GUI layout, config, waybar, tests). Este plan cubre la brecha hacia MVP funcional
> y mantiene las fases avanzadas ajustadas al nuevo punto de partida.

---

## Estado Actual (Baseline — Mayo 2026)

| Componente | Estado | Archivo(s) |
|-----------|--------|------------|
| Daemon + Unix socket IPC | ✅ Funcional | `daemon/mod.rs`, `daemon/server.rs` |
| State + IPC dispatch completo | ✅ Funcional | `state.rs` — folders, chats, agentes, modelos, sidebar |
| GUI layout (1052 líneas) | ✅ Funcional | `gui/mod.rs` — sidebar, chat view, burbujas, input, agent selector |
| Config YAML + XDG paths | ✅ Funcional | `storage/mod.rs`, `utils/paths.rs` |
| Waybar módulo + Keybinds | ✅ Funcional | `waybar/mod.rs`, `waybar/keybinds.rs` |
| Tests | ✅ 34 passing | `tests/state_tests.rs`, `tests/config_tests.rs` |
| Agente real (LLM) | ❌ Mock hardcoded | `SendMessage` devuelve string fake, no llama ninguna API |
| Persistencia de mensajes | ❌ Solo en memoria | No hay JSONL; los mensajes se pierden al reiniciar el daemon |
| GUI reactiva tras respuesta | ❌ No se rebuild | La GUI no se actualiza después de `SendMessage` |
| Waybar dinámico | ❌ Solo idle estático | `state.working` existe pero no dispara cambios en `waybar.json` |
| `agents/mod.rs` | ❌ Stub vacío | 0 líneas de código real |
| `rag/mod.rs` | ❌ Stub vacío | 0 líneas de código real |
| `commands/mod.rs` | ❌ Stub vacío | 0 líneas de código real |

**Las tres brechas críticas hacia MVP:**
1. Agente OpenAI-compatible con streaming SSE real
2. GUI que se actualiza en tiempo real mientras llegan tokens
3. Persistencia de mensajes a JSONL (sobreviven reinicios)

---

## Timeline Actualizado

| Fase | Duración | Entregable |
|------|----------|------------|
| **Fase A** — Persistencia de mensajes | 2 días | Mensajes en JSONL, state carga de disco al arrancar |
| **Fase B** — OpenAI Streaming + GUI reactiva | 3 días | LLM real, tokens en tiempo real, GUI se actualiza |
| **Fase C** — Waybar dinámico | 1 día | idle → processing → ready, clases CSS cambian |
| **Fase D** — Slash commands básicos | 2 días | `/run`, `/read`, `/help` funcionales |
| **Fase E** — RAG por carpeta | 4 días | LanceDB + embeddings + contexto inyectado en system prompt |
| **Fase 5** — ACP + Multi-Agente | 5 días | Claude Code, OpenCode, Gemini CLI via ACP |
| **Fase 6** — Hermes + OpenClaw | 3 días | Conectores remotos HTTP/SSH |
| **Fase 7** — Modos YOLO/Supervisado | 3 días | Sistema de permisos, confirmaciones en GUI |
| **Fase 8** — Polish + Packaging | 4 días | AUR, Catppuccin, virtual scroll, docs finales |
| **Total restante** | **~27 días** | |

---

## Fase A — Persistencia Real de Mensajes (2 días)

### Objetivo
Los mensajes sobreviven reinicios del daemon. Al arrancar, `State` carga carpetas y mensajes
desde `~/.local/share/hypr-agent/data/`. Los tests existentes no se rompen.

### Gap exacto
`State::new()` hardcodea datos mock en memoria. No hay código que toque el sistema de archivos.
`Folder` y `Chat` no tienen `id` (UUID), que es necesario para las rutas de disco.

### Estructura de disco

```
~/.local/share/hypr-agent/data/
└── folders/
    └── {folder_uuid}/
        ├── metadata.json          ← {id, name, icon, git_branch, workdir}
        └── chats/
            └── {chat_uuid}/
                ├── metadata.json  ← {id, title, agent, model, created_at}
                └── messages.jsonl ← append-only, una línea JSON por mensaje
```

### Archivos a crear

**`src/storage/messages.rs`**
```rust
use crate::state::Message;
use crate::utils::paths::data_dir;
use std::fs::{self, File, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;

pub fn chat_messages_path(folder_id: &str, chat_id: &str) -> PathBuf {
    data_dir().join("folders").join(folder_id).join("chats").join(chat_id).join("messages.jsonl")
}

pub fn append_message(folder_id: &str, chat_id: &str, msg: &Message) -> anyhow::Result<()>
pub fn load_messages(folder_id: &str, chat_id: &str) -> anyhow::Result<Vec<Message>>
```

**`src/storage/folders.rs`**
```rust
use crate::state::{Chat, Folder};
use crate::utils::paths::data_dir;

pub fn save_folder_metadata(folder: &Folder) -> anyhow::Result<()>
pub fn save_chat_metadata(folder_id: &str, chat: &Chat) -> anyhow::Result<()>
pub fn load_all_folders() -> anyhow::Result<Vec<Folder>>
// Carga metadata JSON de cada carpeta/chat; los mensajes los carga el caller
```

### Archivos a modificar

**`src/state.rs`** — Añadir `id: String` (UUID) a `Folder` y `Chat`:
```rust
pub struct Folder {
    pub id: String,   // UUID v4 — base de la ruta de disco
    // ...campos existentes sin cambio...
}

pub struct Chat {
    pub id: String,   // UUID v4
    // ...campos existentes sin cambio...
}

impl State {
    // Existente — sigue funcionando (datos mock, para tests)
    pub fn new() -> Self { ... }

    // NUEVO — carga de disco; si no existe data dir, devuelve State::new()
    pub fn load() -> anyhow::Result<Self>

    // NUEVO — guarda carpetas/chats a disco (no mensajes, esos son append-only)
    pub fn persist_metadata(&self) -> anyhow::Result<()>
}
```

**`src/daemon/server.rs`** — Cambiar inicialización:
```rust
// Antes:
let state = Arc::new(Mutex::new(State::new()));

// Después:
let state = Arc::new(Mutex::new(
    State::load().unwrap_or_else(|_| State::new())
));
```

En el handler de `SendMessage`, después de mutar el state, llamar:
```rust
storage::messages::append_message(&folder_id, &chat_id, &user_msg)?;
// ...después de respuesta del LLM:
storage::messages::append_message(&folder_id, &chat_id, &assistant_msg)?;
```

**`src/storage/mod.rs`** — Re-exportar submódulos:
```rust
pub mod messages;
pub mod folders;
// Config existente se queda — no modificar
```

### Impacto en tests existentes
Los 34 tests actuales usan `State::new()` directamente — no se rompen. Los tests nuevos
usarán un directorio temporal:

```rust
// tests/state_tests.rs — nuevos tests a añadir:
#[test]
fn test_message_append_and_load() {
    let tmp = tempfile::tempdir().unwrap();
    std::env::set_var("XDG_DATA_HOME", tmp.path());
    let msg = Message { role: "user".into(), content: "test".into(), ... };
    storage::messages::append_message("f1", "c1", &msg).unwrap();
    let loaded = storage::messages::load_messages("f1", "c1").unwrap();
    assert_eq!(loaded.len(), 1);
    assert_eq!(loaded[0].content, "test");
}
```

Añadir a `Cargo.toml`:
```toml
[dev-dependencies]
tempfile = "3"
```

### Criterio de aceptación
```bash
# Daemon arranca (carga disco vacío → State::new() como fallback)
./target/debug/hypragent daemon start

# GUI: enviar un mensaje
# → ~/.local/share/hypr-agent/data/folders/{uuid}/chats/{uuid}/messages.jsonl creado

# Reiniciar daemon
./target/debug/hypragent daemon stop && ./target/debug/hypragent daemon start

# GUI: abrir → los mensajes anteriores siguen ahí
# cargo test → 34+2 passing (sin regresión)
```

---

## Fase B — Agente OpenAI Streaming + GUI Reactiva (3 días)

### Objetivo
Chat real con un LLM. Los tokens aparecen uno a uno en el bubble mientras llegan.
La GUI no requiere restart para mostrar respuestas.

### Cambio arquitectural: streaming IPC

El servidor actualmente envía **una** línea JSON por request. Para streaming, enviará
**múltiples líneas** hasta un marcador de fin. El cliente lee hasta `Complete` o `Error`.

```
Client  →  {"type":"SendMessage","content":"Hola"}
Server  ←  {"type":"Token","content":"Ho"}
Server  ←  {"type":"Token","content":"la, "}
Server  ←  {"type":"Token","content":"¿cómo estás?"}
Server  ←  {"type":"Complete","full_text":"Hola, ¿cómo estás?","tokens_used":12}
```

### Archivos a crear

**`src/agents/mod.rs`**
```rust
use async_trait::async_trait;
use tokio::sync::mpsc;

pub struct ChatMessage {
    pub role: String,    // "user" | "assistant" | "system"
    pub content: String,
}

pub enum AgentEvent {
    Token(String),
    Done { full_text: String, tokens_in: u64, tokens_out: u64 },
    Error(String),
}

#[async_trait]
pub trait AgentConnector: Send + Sync {
    fn name(&self) -> &str;
    fn is_available(&self) -> bool;

    /// Send full message history, receive streaming events via channel
    async fn send(
        &self,
        messages: Vec<ChatMessage>,
        tx: mpsc::Sender<AgentEvent>,
    ) -> anyhow::Result<()>;
}

pub mod openai;
```

**`src/agents/openai.rs`**
```rust
use reqwest::Client;

pub struct OpenAiConnector {
    pub name: String,
    pub base_url: String,
    pub api_key: String,
    pub model: String,
    client: Client,
}

impl OpenAiConnector {
    pub fn new(name: &str, base_url: &str, api_key: &str, model: &str) -> Self

    // SSE parser: lee "data: {...}" del body de reqwest
    // Caso especial: "data: [DONE]" → AgentEvent::Done
    async fn stream_sse(
        body: reqwest::Response,
        tx: mpsc::Sender<AgentEvent>,
    ) -> anyhow::Result<()>
}

// Payload que se envía a la API
#[derive(Serialize)]
struct CompletionRequest {
    model: String,
    messages: Vec<ApiMessage>,
    stream: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    max_tokens: Option<u32>,
}
```

**`src/daemon/agent_registry.rs`**
```rust
use crate::agents::AgentConnector;
use crate::storage::Config;
use std::collections::HashMap;
use std::sync::Arc;

pub struct AgentRegistry {
    agents: HashMap<String, Arc<dyn AgentConnector>>,
}

impl AgentRegistry {
    pub fn from_config(config: &Config) -> Self
    // Por cada AgentConfig en config.agents, instancia el conector correcto
    
    pub fn get(&self, name: &str) -> Option<Arc<dyn AgentConnector>>
    pub fn names(&self) -> Vec<String>
}
```

### Archivos a modificar

**`src/ipc.rs`** — Añadir variantes de respuesta streaming:
```rust
pub enum Response {
    State { data: StateSnapshot },
    Ack { msg: String },
    Error { msg: String },
    Pong,
    Token { content: String },                              // NUEVO
    Complete { full_text: String, tokens_used: u64 },      // NUEVO
}
```

**`src/daemon/server.rs`** — Ruta especial para `SendMessage`:
```rust
// El loop actual despacha todo por State::handle()
// Para SendMessage, bypass State::handle() y maneja streaming directo:

match decode_request(&line) {
    Some(Request::SendMessage { content }) => {
        handle_send_message(content, &state, &registry, &mut writer).await?;
    }
    Some(other_req) => {
        // resto de requests siguen por State::handle()
        let resp = { let mut s = state.lock().unwrap(); s.handle(other_req) };
        writer.write_all(encode(&resp).as_bytes()).await?;
    }
}
```

```rust
async fn handle_send_message(
    content: String,
    state: &Arc<Mutex<State>>,
    registry: &AgentRegistry,
    writer: &mut WriteHalf,
) -> anyhow::Result<()> {
    // 1. Obtener folder_id, chat_id, agent_name, historial (lock breve)
    let (folder_id, chat_id, agent_name, history) = {
        let mut s = state.lock().unwrap();
        let now = now_secs();
        // append user message to in-memory state
        if let Some(chat) = s.active_chat_mut() {
            chat.messages.push(Message { role: "user".into(), content: content.clone(), ... });
        }
        // set working = true, trigger waybar update
        s.working = true;
        waybar::publish_from_state(&s)?;
        // return snapshot data needed for LLM call
        (s.active_folder_id(), s.active_chat_id(), s.active_agent_name(), s.build_history())
    };

    // 2. Persistir mensaje de usuario
    storage::messages::append_message(&folder_id, &chat_id, &user_msg)?;

    // 3. Llamar al conector con streaming
    let connector = registry.get(&agent_name).ok_or(anyhow!("Agent not found"))?;
    let (tx, mut rx) = tokio::sync::mpsc::channel(64);
    tokio::spawn(async move { connector.send(history, tx).await });

    // 4. Reenviar tokens al socket del cliente GUI
    let mut full_text = String::new();
    while let Some(event) = rx.recv().await {
        match event {
            AgentEvent::Token(tok) => {
                full_text.push_str(&tok);
                writer.write_all(encode(&Response::Token { content: tok }).as_bytes()).await?;
            }
            AgentEvent::Done { full_text: text, tokens_in, tokens_out } => {
                // 5. Persistir respuesta del asistente
                let assistant_msg = Message { role: "assistant".into(), content: text.clone(), ... };
                storage::messages::append_message(&folder_id, &chat_id, &assistant_msg)?;

                // 6. Actualizar state en memoria (lock breve)
                {
                    let mut s = state.lock().unwrap();
                    if let Some(chat) = s.active_chat_mut() {
                        chat.messages.push(assistant_msg);
                    }
                    s.working = false;
                    waybar::publish_from_state(&s)?;
                }
                writer.write_all(encode(&Response::Complete { full_text: text, tokens_used: tokens_out }).as_bytes()).await?;
                break;
            }
            AgentEvent::Error(e) => {
                let mut s = state.lock().unwrap();
                s.working = false;
                waybar::publish_from_state(&s)?;
                writer.write_all(encode(&Response::Error { msg: e }).as_bytes()).await?;
                break;
            }
        }
    }
    Ok(())
}
```

**`src/gui/mod.rs`** — Reemplazar la llamada sync con streaming real:

La GUI usa `std::thread` (GTK corre en el main thread). El patrón para actualizar GTK
desde un hilo background es `glib::MainContext::channel`:

```rust
enum UiMsg {
    AppendToken(String),
    StreamDone,
    StreamError(String),
}

fn send_streaming(content: String, assistant_label: gtk::Label, input: gtk::Entry) {
    input.set_sensitive(false);  // deshabilitar input mientras procesa

    let (tx, rx) = glib::MainContext::channel::<UiMsg>(glib::Priority::DEFAULT);

    std::thread::spawn(move || {
        let sock = socket_path();
        let mut stream = match UnixStream::connect(&sock) {
            Ok(s) => s,
            Err(e) => { tx.send(UiMsg::StreamError(e.to_string())).ok(); return; }
        };
        let req_json = encode(&Request::SendMessage { content }) ;
        stream.write_all(req_json.as_bytes()).ok();

        let mut reader = BufReader::new(stream);
        loop {
            let mut line = String::new();
            match reader.read_line(&mut line) {
                Ok(0) | Err(_) => break,
                Ok(_) => match decode_response(&line) {
                    Some(Response::Token { content: tok }) => {
                        tx.send(UiMsg::AppendToken(tok)).ok();
                    }
                    Some(Response::Complete { .. }) => {
                        tx.send(UiMsg::StreamDone).ok();
                        break;
                    }
                    Some(Response::Error { msg }) => {
                        tx.send(UiMsg::StreamError(msg)).ok();
                        break;
                    }
                    _ => {}
                }
            }
        }
    });

    // Receptor en el hilo GTK
    rx.attach(None, move |msg| {
        match msg {
            UiMsg::AppendToken(tok) => {
                let curr = assistant_label.text().to_string();
                assistant_label.set_text(&(curr + &tok));
                glib::ControlFlow::Continue
            }
            UiMsg::StreamDone | UiMsg::StreamError(_) => {
                input.set_sensitive(true);
                glib::ControlFlow::Break
            }
        }
    });
}
```

El bubble del asistente se crea con texto vacío antes de enviar, y se va llenando
a medida que llegan los tokens.

### Cargo.toml — Añadir

```toml
async-trait = "0.1"    # para AgentConnector trait
futures = "0.3"        # para stream utilities
```

`reqwest` ya tiene `features = ["json", "stream"]` — suficiente para SSE.

### Criterio de aceptación
```bash
# config.yaml con agente openai configurado:
# agents:
#   - name: "local-llm"
#     agent_type: "openai"
#     base_url: "http://localhost:11434/v1"
#     model: "llama3"

./target/debug/hypragent daemon start
./target/debug/hypragent gui show

# En GUI: escribir "Hola" y Enter
# → Input bar se deshabilita
# → Tokens aparecen uno a uno en el bubble del asistente
# → Input bar se rehabilita al terminar
# → Reiniciar daemon → mensaje persiste

# cargo test → 34+ tests passing
```

---

## Fase C — Waybar Dinámico (1 día)

### Objetivo
El botón de Waybar refleja el estado real: idle cuando el daemon está quieto, spinner
visual cuando está procesando, tono diferente cuando hay una respuesta nueva.

### Gap exacto
`state.working` ya existe y ya se muta en `State::handle`. Pero `waybar/mod.rs` nunca
lee ese campo — solo escribe el estado inicial al instalar el módulo.

### Archivos a modificar

**`src/waybar/mod.rs`** — Añadir función `publish_from_state`:
```rust
#[derive(Serialize)]
struct WaybarJson {
    text: String,
    alt: String,
    class: String,
    tooltip: String,
}

pub fn publish_from_state(state: &State) -> anyhow::Result<()> {
    let (text, alt, class) = if state.working {
        ("⏳".into(), "processing".into(), "processing".into())
    } else {
        ("\u{f1ae}  hyprAgent".into(), "idle".into(), "idle".into())
    };

    let tooltip = match state.active_chat() {
        Some(c) => format!("hyprAgent — {} • {}", c.title, state.active_agent_name()),
        None => "hyprAgent — no active chat".into(),
    };

    let json = WaybarJson { text, alt, class, tooltip };
    let path = crate::utils::paths::waybar_status_path();
    fs::create_dir_all(path.parent().unwrap())?;
    fs::write(&path, serde_json::to_string(&json)?)?;
    Ok(())
}
```

`publish_from_state` se llama desde `daemon/server.rs`:
- Al iniciar `handle_send_message`: `state.working = true; waybar::publish_from_state(&s)?`
- Al completar o al error: `state.working = false; waybar::publish_from_state(&s)?`
- Al arrancar el daemon (estado inicial idle)

### Criterio de aceptación
```bash
# Daemon arrancado, GUI abierta
cat ~/.cache/hypr-agent/waybar.json
# → {"text":"  hyprAgent","alt":"idle","class":"idle","tooltip":"..."}

# Enviar mensaje en GUI → durante generación:
cat ~/.cache/hypr-agent/waybar.json
# → {"text":"⏳","alt":"processing","class":"processing","tooltip":"..."}

# Respuesta completa:
cat ~/.cache/hypr-agent/waybar.json
# → {"text":"  hyprAgent","alt":"idle","class":"idle","tooltip":"..."}
```

---

## Fase D — Slash Commands Básicos (2 días)

### Objetivo
`/run`, `/read`, `/help` interceptados en el daemon antes de llamar al LLM.
Sin modo supervisado todavía — todos ejecutan directo (no hay acciones peligrosas por defecto).

### Archivos a crear

**`src/commands/mod.rs`**
```rust
pub enum SlashCommand {
    Help,
    Run { command: String },
    Read { path: String, lines: Option<(usize, usize)> },
    Clear,      // placeholder — limpia RAG en Fase E
    Unknown { raw: String },
}

/// Returns None si el input no empieza con "/"
pub fn parse(input: &str) -> Option<SlashCommand>

/// Ejecuta el comando; devuelve texto para mostrar en el chat como mensaje del sistema
pub async fn execute(cmd: SlashCommand) -> String
```

**Implementación de `/run`** — usar `tokio::process::Command`:
```rust
SlashCommand::Run { command } => {
    let output = tokio::process::Command::new("sh")
        .arg("-c")
        .arg(&command)
        .output()
        .await;
    match output {
        Ok(o) => format!(
            "```\n$ {}\n{}\n```",
            command,
            String::from_utf8_lossy(&o.stdout)
        ),
        Err(e) => format!("Error: {}", e),
    }
}
```

**Integración en `daemon/server.rs`** — antes de llamar al LLM en `handle_send_message`:
```rust
if let Some(cmd) = commands::parse(&content) {
    let output = commands::execute(cmd).await;
    // Guardar el output como mensaje assistant (no pasa por el LLM)
    let assistant_msg = Message { role: "assistant".into(), content: output.clone(), ... };
    storage::messages::append_message(&folder_id, &chat_id, &assistant_msg)?;
    // Enviar Complete directamente al cliente GUI
    writer.write_all(encode(&Response::Complete { full_text: output, tokens_used: 0 }).as_bytes()).await?;
    return Ok(());
}
// Si no es slash command, continuar con llamada al LLM...
```

**`src/gui/mod.rs`** — Autocomplete dropdown al escribir "/":
- Cuando el primer carácter del input es "/", mostrar un `gtk::Popover` con las opciones
- Opciones: `/run`, `/read`, `/help`, `/clear`
- Tab o click selecciona el comando y lo inserta en el input

### Criterio de aceptación
```bash
# En GUI:
/help
# → Bubble con lista de comandos disponibles

/run ls -la ~/.config/hypr-agent
# → Bubble con output del comando ls

/read ~/.config/hypr-agent/config.yaml
# → Bubble con contenido del archivo

/run invalid-command-xyz
# → Bubble con mensaje de error
```

---

## Fase E — RAG por Carpeta (4 días)

### Objetivo
Cada carpeta tiene un índice vectorial (LanceDB). Al enviar un mensaje, el daemon busca
el contexto más relevante de esa carpeta y lo inyecta en el system prompt del LLM.

### Dependencias nuevas en `Cargo.toml`
```toml
lancedb = "0.8"        # Vector store embebido (sin servidor)
arrow-array = "52"     # Requerido por lancedb
tokenizers = "0.19"    # Tokenizer para chunking correcto
```

**Nota sobre compilación:** LanceDB tiene bindings en C++ que hacen el primer `cargo build`
más lento (~3 min). Añadir solo cuando se llegue a esta fase.

### Archivos a crear

**`src/rag/chunker.rs`**
```rust
pub struct Chunk {
    pub text: String,
    pub index: u32,
}

/// Divide texto en chunks de ~chunk_size tokens con overlap.
/// Respeta bloques de código (no divide dentro de ```) y headers markdown.
pub fn chunk(text: &str, chunk_size: usize, overlap: usize) -> Vec<Chunk>
```

**`src/rag/embedder.rs`**
```rust
pub struct Embedder {
    client: reqwest::Client,
    base_url: String,
    api_key: String,
    model: String,   // "text-embedding-3-small" por defecto
}

impl Embedder {
    pub async fn embed_one(&self, text: &str) -> anyhow::Result<Vec<f32>>
    pub async fn embed_batch(&self, texts: &[&str]) -> anyhow::Result<Vec<Vec<f32>>>
}
```

**`src/rag/index.rs`**
```rust
pub struct FolderIndex {
    connection: lancedb::Connection,
    folder_id: String,
}

// Schema de la tabla LanceDB
struct RagEntry {
    id: String,
    chat_id: String,
    chunk_index: u32,
    text: String,
    message_id: String,
    created_at: i64,
    vector: Vec<f32>,    // dim=1536 (text-embedding-3-small)
}

impl FolderIndex {
    pub async fn open(folder_id: &str) -> anyhow::Result<Self>
    // Abre o crea el índice en ~/.local/share/hypr-agent/data/folders/{id}/rag/index.lance

    pub async fn insert(&self, entry: RagEntry) -> anyhow::Result<()>

    pub async fn search(&self, query_vec: Vec<f32>, top_k: usize) -> anyhow::Result<Vec<SearchResult>>

    pub async fn clear(&self) -> anyhow::Result<()>
    // Borra la tabla y la recrea vacía
}

pub struct SearchResult {
    pub text: String,
    pub score: f32,
    pub chat_id: String,
}
```

**`src/rag/mod.rs`**
```rust
pub mod chunker;
pub mod embedder;
pub mod index;

/// Indexar un mensaje: chunkearlo, embeddingarlo, insertarlo en el índice de la carpeta
pub async fn index_message(
    folder_id: &str,
    chat_id: &str,
    msg: &Message,
    embedder: &Embedder,
    config: &RagConfig,
) -> anyhow::Result<()>

/// Buscar contexto relevante para un query; devuelve texto formateado para el system prompt
pub async fn search_context(
    folder_id: &str,
    query: &str,
    embedder: &Embedder,
    top_k: usize,
) -> anyhow::Result<String>
// Devuelve: "Contexto relevante de conversaciones anteriores:\n- ...\n- ..."
// Si no hay resultados relevantes (score < 0.7), devuelve ""
```

### Integración en `daemon/server.rs` — función `handle_send_message`

```rust
// Antes de llamar al LLM:
let rag_context = rag::search_context(&folder_id, &content, &embedder, config.rag.top_k).await?;
let system_prompt = if rag_context.is_empty() {
    "Eres un asistente útil.".into()
} else {
    format!("Eres un asistente útil.\n\n{}", rag_context)
};

// Pasar system_prompt al conector junto con el historial...

// Después de recibir la respuesta completa del LLM:
rag::index_message(&folder_id, &chat_id, &assistant_msg, &embedder, &config.rag).await?;
```

### Criterio de aceptación
```bash
# Carpeta "Dev" con 2 chats:
# Chat 1: "El bug estaba en línea 42 de server.rs — faltaba validación de null"
# Chat 2 (nuevo): "¿Sabes de algún bug reciente en server.rs?"
# → El LLM menciona "línea 42" y "validación de null" aunque solo está en chat 1

/clear
# → "RAG index cleared. 0 chunks remaining."
# Chat 2 de nuevo: "¿Sabes de algún bug reciente en server.rs?"
# → El LLM no tiene contexto del bug (RAG vacío)
```

---

## Fase 5 — ACP + Multi-Agente (5 días)

> Alcance idéntico al PLAN.v1. Timeline: empieza después de Fase E.

### Objetivo
Soportar Claude Code, OpenCode y Gemini CLI como backends via ACP (JSON-RPC 2.0 sobre stdin/stdout).

### Archivos a crear

**`src/agents/acp.rs`** — Cliente ACP genérico:
```rust
pub struct AcpConnector {
    pub name: String,
    pub command: String,
    pub args: Vec<String>,
    pub workdir: Option<PathBuf>,
}

// spawn tokio::process::Command, leer stdout con tokio::io::BufReader,
// parsear JSON-RPC 2.0, reenviar como AgentEvent::Token
#[async_trait]
impl AgentConnector for AcpConnector { ... }
```

**`src/agents/claude_code.rs`** — Wrapper sobre AcpConnector:
```rust
pub fn claude_code_connector() -> anyhow::Result<AcpConnector>
// Detecta `claude` en PATH; falla si no está
// Configura: command="claude", args=["--acp"] (o lo que use el protocolo real)
```

**`src/agents/opencode.rs`** — Similar para opencode.

**`src/agents/gemini_cli.rs`** — Similar para gemini.

### Criterio de aceptación
```bash
# config.yaml:
# agents:
#   - name: "claude-code"
#     agent_type: "acp"
#     command: "claude"

# Seleccionar "claude-code" en el AgentSelector de la GUI
# Enviar mensaje → tokens del proceso claude llegan al bubble
# Si claude no está en PATH → AgentSelector muestra "⚠️ No disponible"
# cargo test → sin regresión
```

---

## Fase 6 — Hermes + OpenClaw (3 días)

> Alcance idéntico al PLAN.v1. Timeline: después de Fase 5.

**`src/agents/hermes.rs`** — HTTP/SSE a gateway Hermes configurable.
**`src/agents/openclaw.rs`** — HTTP o SSH a servidor OpenClaw.
**`src/daemon/agent_registry.rs`** — `ConnectionManager` con reconnect y backoff.

### Criterio de aceptación
```bash
hyprAgent agent add "hermes" --type hermes --base-url "http://localhost:8080"
# → Chat funcional vía Hermes desde la GUI
```

---

## Fase 7 — Modos YOLO/Supervisado (3 días)

> Alcance idéntico al PLAN.v1. Timeline: puede solaparse con Fase 5-6.

### Archivos a crear

**`src/daemon/action_executor.rs`**
```rust
pub enum AgentMode { Supervised, YOLO, Sandbox, Plan }

pub struct ActionExecutor {
    pub mode: AgentMode,
    whitelist: YoloWhitelist,
}

impl ActionExecutor {
    pub async fn execute(&self, action: Action) -> ActionResult
    // Supervised: emite ActionRequest al GUI, espera UserApproval IPC
    // YOLO: ejecuta si está en whitelist
    // Sandbox: devuelve output simulado
}
```

**Modificar `src/ipc.rs`** — Añadir variantes para confirmaciones:
```rust
Request::ApproveAction { action_id: String }
Request::DenyAction { action_id: String }
Response::ActionRequest { id: String, action: Action, description: String }
```

**Modificar `src/gui/mod.rs`** — Dialog de confirmación:
- Al recibir `Response::ActionRequest`, mostrar `gtk::AlertDialog`
- Botones: "Permitir", "Denegar", "Permitir siempre"
- Enviar `Request::ApproveAction` o `Request::DenyAction`

### Criterio de aceptación
```bash
# Modo Supervisado: LLM quiere ejecutar rm ~/temp.txt
# → GUI muestra diálogo: "El agente quiere: rm ~/temp.txt" [Permitir] [Denegar]
# → Si Denegar: el LLM recibe "Acción denegada por el usuario"

# Modo YOLO: ejecuta automático si está en whitelist
# Modo Sandbox: muestra dry-run sin ejecutar
```

---

## Fase 8 — Polish + Packaging (4 días)

> Alcance idéntico al PLAN.v1. Añadir sobre el original:

- **Virtual scroll** en `GtkListView` para chats con 10k+ mensajes (usar `GtkSignalListItemFactory` con modelo paginado)
- **Reconnect graceful** — si el daemon muere, la GUI muestra banner "Daemon disconnected" en lugar de crash
- **AUR PKGBUILD** con `optdepends: claude-code, opencode, gemini-cli`

### Criterio de aceptación
```bash
# Install desde AUR
yay -S hypr-agent

# Chat con 10k mensajes → scroll fluido sin degradación
# RAM en idle: < 50MB RSS
# Tiempo de apertura: < 500ms
```

---

## Dependencias entre Fases

```
A (Persistencia)
    │
    ▼
B (OpenAI Streaming + GUI reactiva)
    │                    │
    ▼                    ▼
C (Waybar dinámico)   D (Slash Commands)
                         │
                         ▼
                      E (RAG)
                         │
                         ▼
                      5 (ACP Multi-Agente)
                         │
                    ┌────┴────┐
                    ▼         ▼
                 6 (Hermes) 7 (YOLO/Supervisado)
                    └────┬────┘
                         ▼
                      8 (Polish)
```

**C puede empezar en paralelo con B** (solo necesita que `state.working` exista — ya existe).

---

## Riesgos en las Fases Inmediatas

| Riesgo | Fase | Mitigación |
|--------|------|-----------|
| UUID migration — tests actuales usan `State::new()` con datos mock sin `id` | A | Añadir `id: String` a `Folder`/`Chat` y generar UUID al construir en `State::new()`; los tests siguen pasando |
| SSE parsing: OpenAI envía `data: [DONE]` al final — debe manejarse sin panic | B | Detectar `[DONE]` explícitamente antes de parsear JSON |
| GTK main thread: `glib::MainContext::channel` requiere que el receptor esté en el hilo GTK | B | Llamar `rx.attach(None, cb)` desde el callback de `app.connect_activate`, no desde un hilo |
| `reqwest` + `tokio` en el daemon, pero la GUI usa `std::thread` (GTK no es async) | B | La GUI nunca usa tokio directamente — solo `std::thread::spawn` + sync `UnixStream` |
| LanceDB: bindings C++ aumentan tiempo de compilación ~3 min | E | Añadir lancedb solo al llegar a Fase E; mantener separado del resto de código |
| ACP: el protocolo real de Claude Code no está documentado públicamente | 5 | Capturar I/O real de una sesión de Claude Code para ingeniería inversa; implementar adapter versionado |

---

## Primer PR — Detalles de Implementación

**Alcance:** Fase A completa — persistencia de mensajes.

**Objetivo del PR:** Mensajes sobreviven reinicios del daemon. Sin cambios en GUI. Sin regresión en los 34 tests.

### Archivos a crear

```
src/storage/messages.rs
src/storage/folders.rs
```

### Archivos a modificar

```
src/state.rs              — añadir id:String a Folder y Chat; añadir State::load()
src/storage/mod.rs        — añadir pub mod messages; pub mod folders;
src/daemon/server.rs      — cambiar State::new() a State::load(); persistir en SendMessage
Cargo.toml                — añadir [dev-dependencies] tempfile = "3"
tests/state_tests.rs      — añadir test_message_persistence
```

### Implementación completa de `src/storage/messages.rs`

```rust
use crate::state::Message;
use crate::utils::paths::data_dir;
use std::fs::{self, File, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;

pub fn chat_dir(folder_id: &str, chat_id: &str) -> PathBuf {
    data_dir().join("folders").join(folder_id).join("chats").join(chat_id)
}

pub fn messages_path(folder_id: &str, chat_id: &str) -> PathBuf {
    chat_dir(folder_id, chat_id).join("messages.jsonl")
}

pub fn append_message(folder_id: &str, chat_id: &str, msg: &Message) -> anyhow::Result<()> {
    let path = messages_path(folder_id, chat_id);
    fs::create_dir_all(path.parent().unwrap())?;
    let mut file = OpenOptions::new().create(true).append(true).open(&path)?;
    let line = serde_json::to_string(msg)? + "\n";
    file.write_all(line.as_bytes())?;
    Ok(())
}

pub fn load_messages(folder_id: &str, chat_id: &str) -> anyhow::Result<Vec<Message>> {
    let path = messages_path(folder_id, chat_id);
    if !path.exists() {
        return Ok(vec![]);
    }
    let file = File::open(&path)?;
    let reader = BufReader::new(file);
    let msgs = reader.lines()
        .filter_map(|l| l.ok())
        .filter(|l| !l.is_empty())
        .filter_map(|l| serde_json::from_str::<Message>(&l).ok())
        .collect();
    Ok(msgs)
}
```

### Modificación clave a `State` — añadir `id` y `State::load()`

```rust
use uuid::Uuid;

pub struct Folder {
    pub id: String,    // NUEVO — UUID v4; base de la ruta de disco
    pub name: String,
    // ...resto sin cambio...
}

pub struct Chat {
    pub id: String,    // NUEVO — UUID v4
    pub title: String,
    // ...resto sin cambio...
}

impl State {
    pub fn new() -> Self {
        // Igual que antes, pero ahora los mock data tienen UUIDs generados:
        // Folder { id: Uuid::new_v4().to_string(), name: "Uncategorized".into(), ... }
    }

    pub fn load() -> anyhow::Result<Self> {
        let folders = crate::storage::folders::load_all_folders()?;
        let folders_with_msgs = folders.into_iter().map(|mut folder| {
            folder.chats = folder.chats.into_iter().map(|mut chat| {
                chat.messages = crate::storage::messages::load_messages(&folder.id, &chat.id)
                    .unwrap_or_default();
                chat
            }).collect();
            folder
        }).collect::<Vec<_>>();

        if folders_with_msgs.is_empty() {
            return Err(anyhow::anyhow!("No data on disk"));
        }

        Ok(Self {
            folders: folders_with_msgs,
            active_folder_idx: Some(0),
            active_chat_idx: Some(0),
            // ...resto de defaults
            ..Self::new()  // o construir explícitamente
        })
    }
}
```

### Flujo de datos en el PR 1

```
daemon start
  → State::load() → storage::folders::load_all_folders()
    → Si OK: usa datos de disco
    → Si Err (primer run): State::new() (datos mock hardcoded)

SendMessage (en daemon/server.rs)
  → state.active_folder_id() + state.active_chat_id()
  → storage::messages::append_message(folder_id, chat_id, &user_msg)
  → [LLM call — todavía mock en PR1]
  → storage::messages::append_message(folder_id, chat_id, &assistant_msg)
```

### Tests a añadir en `tests/state_tests.rs`

```rust
#[test]
fn test_message_append_load_roundtrip() {
    // Usa tempfile para no tocar ~/.local
    let tmp = tempfile::tempdir().unwrap();
    // Override XDG_DATA_HOME
    std::env::set_var("XDG_DATA_HOME", tmp.path().to_str().unwrap());

    let msg = crate::state::Message {
        role: "user".into(),
        content: "hello world".into(),
        timestamp: 1234567890,
        tokens: 5,
    };

    hypragent::storage::messages::append_message("f1", "c1", &msg).unwrap();
    hypragent::storage::messages::append_message("f1", "c1", &msg).unwrap();

    let loaded = hypragent::storage::messages::load_messages("f1", "c1").unwrap();
    assert_eq!(loaded.len(), 2);
    assert_eq!(loaded[0].content, "hello world");
    assert_eq!(loaded[1].role, "user");
}

#[test]
fn test_empty_chat_returns_empty_vec() {
    let tmp = tempfile::tempdir().unwrap();
    std::env::set_var("XDG_DATA_HOME", tmp.path().to_str().unwrap());

    let result = hypragent::storage::messages::load_messages("nonexistent", "chat");
    assert!(result.unwrap().is_empty());
}
```

---

### Preview PR 2: OpenAI Streaming (Fase B)

Una vez el PR 1 esté merged, el PR 2 atacará estos 5 archivos en este orden:

1. **`src/ipc.rs`** — Añadir `Response::Token` y `Response::Complete`
2. **`src/agents/mod.rs`** — `AgentConnector` trait + `AgentEvent` enum (5 líneas de trait)
3. **`src/agents/openai.rs`** — SSE streaming con reqwest (el más complejo — ~150 líneas)
4. **`src/daemon/server.rs`** — Ruta especial para `SendMessage` con streaming + tokio channel
5. **`src/gui/mod.rs`** — `glib::MainContext::channel` para updates en tiempo real desde hilo background

El único gotcha técnico de este PR es el threading: GTK corre en el main thread y los sockets
son bloqueantes. La solución (`glib::MainContext::channel` + `std::thread::spawn`) ya está
documentada en la Fase B de este plan.
