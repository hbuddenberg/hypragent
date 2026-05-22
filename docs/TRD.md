# TRD — hyprAgent Technical Requirements Document

> **Technical Requirements Document**
> Arquitectura, stack tecnológico, interfaces y especificaciones técnicas detalladas.

---

## 1. Stack Tecnológico

### 1.1 Lenguaje y Frameworks

| Componente | Tecnología | Razón |
|------------|-----------|-------|
| **Lenguaje principal** | **Rust** | Rendimiento nativo, seguridad de memoria, ecosistema GTK4, control de procesos IPC |
| **GUI** | **GTK4** + **gtk4-rs** | Nativo en Hyprland/Wayland, soporte layer-shell, themes GTK consistentes |
| **Layer Shell** | **gtk4-layer-shell** | Para overlays tipo panel/configuración |
| **Vector Store (RAG)** | **LanceDB** (incrustado en Rust) | Embeddings locales, sin servidor, queries en <50ms |
| **HTTP Client** | **reqwest** (Rust) | Para API OpenAI-compatible |
| **Procesos** | **tokio** + **Command** | Async I/O, manejo de subprocesos (ACP) |
| **Serialización** | **serde** + **serde_json** | Config, state, messages |
| **Logging** | **tracing** | Log estructurado, niveles, archivos rotativos |
| **IPC** | **Unix sockets** (envío de señales al daemon) | Comunicación entre GUI y backend |

### 1.2 Frontend (GUI)

```
┌──────────────────────────────────────────────┐
│              GTK4 Application                  │
│                                                │
│  ┌─────────────────┐ ┌──────────────────────┐ │
│  │  GtkStack /      │ │  GtkScrolledWindow   │ │
│  │  Sidebar         │ │  ┌────────────────┐ │ │
│  │  ┌───────────┐   │ │  │ GtkListView    │ │ │
│  │  │ TreeView  │   │ │  │ (messages)     │ │ │
│  │  │ (folders) │   │ │  │ ┌──────────┐   │ │ │
│  │  ├───────────┤   │ │  │ │UserBubble│   │ │ │
│  │  │ TreeView  │   │ │  │ ├──────────┤   │ │ │
│  │  │ (chats)   │   │ │  │ │AIBubble  │   │ │ │
│  │  └───────────┘   │ │  │ ├──────────┤   │ │ │
│  │                   │ │  │ │SpinnerWgt│   │ │ │
│  └─────────────────┘ │  │ └──────────┘   │ │ │
│                       │  └────────────────┘ │ │
│                       └──────────────────────┘ │
│                                                │
│  ┌──────────────────────────────────────────┐ │
│  │ GtkEntry (input)   [🤖 Agent] [🔓 YOLO] │ │
│  └──────────────────────────────────────────┘ │
│                                                │
│  ┌──────────────────────────────────────────┐ │
│  │ StatusBar: 🤖 Claude Code • 📁 3 chats   │ │
│  └──────────────────────────────────────────┘ │
└──────────────────────────────────────────────┘
```

**Widgets personalizados:**
- `SpinnerWidget` — GActor personalizado que dibuja 9 puntos en cuadrícula 3×3 animados
- `MessageBubble` — GtkBox con CSS personalizado, avatar, markdown renderizado
- `FolderTreeView` — Tree expandible con drag-and-drop de chats
- `AgentSelector` — Dropdown con iconos de cada agente configurado

### 1.3 Backend (Daemon)

```
┌─────────────────────────────────────────────────┐
│              hyprAgent Daemon (Rust)              │
│                                                   │
│  ┌──────────┐  ┌──────────────┐  ┌────────────┐ │
│  │ ACP       │  │ OpenAI-      │  │ Hermes     │ │
│  │ Connector │  │ Compatible   │  │ Connector  │ │
│  │ (stdin/   │  │ HTTP Client  │  │ HTTP WS    │ │
│  │ stdout)   │  │ (reqwest)    │  │ (reqwest)  │ │
│  └─────┬─────┘  └──────┬───────┘  └─────┬──────┘ │
│        │               │                │        │
│        └───────┬───────┴──────┬─────────┘        │
│                │              │                    │
│         ┌──────▼──────┐  ┌───▼────────────┐       │
│         │ Message     │  │ Session/State  │       │
│         │ Router      │  │ Manager        │       │
│         └──────┬──────┘  └───────┬────────┘       │
│                │                 │                  │
│         ┌──────▼──────┐  ┌───────▼────────┐       │
│         │ RAG Engine  │  │ Command        │       │
│         │ (LanceDB)   │  │ Parser (Slash) │       │
│         └─────────────┘  └────────────────┘       │
│                                                   │
│  ┌─────────────────────────────────────────────┐  │
│  │  Action Executor (bash/scripts con control)  │  │
│  │  ┌──────┐ ┌──────┐ ┌──────┐ ┌───────────┐  │  │
│  │  │Allow  │ │Deny  │ │Queue │ │Dry-Run   │  │  │
│  │  │List   │ │List  │ │      │ │(sandbox)  │  │  │
│  │  └──────┘ └──────┘ └──────┘ └───────────┘  │  │
│  └─────────────────────────────────────────────┘  │
│                                                   │
│  ┌─────────────────────────────────────────────┐  │
│  │  Waybar State Publisher (Unix socket → file) │  │
│  └─────────────────────────────────────────────┘  │
└─────────────────────────────────────────────────┘
```

**Arquitectura de procesos:**

```
┌──────────────┐     Unix Socket      ┌──────────────┐
│  hyprAgent    │ ◀───────────────────▶ │  hyprAgent    │
│  gui (GTK4)   │     (JSON-RPC)        │  daemon       │
│              │                        │  (background) │
│  Solo UI      │                        │  Procesa msgs │
│              │                        │  Ejecuta cmds │
└──────────────┘                        │  Maneja RAG   │
                                        │  ACP/stdout   │
       ▲                                └──────┬───────┘
       │ Waybar JSON file                       │
       ▼                                        │ spawn
┌──────────────┐                        ┌───────▼───────┐
│  Waybar       │                        │ Claude Code   │
│  (CSS anim)   │                        │ OpenCode      │
└──────────────┘                        │ Gemini CLI    │
                                         └───────────────┘
```

---

## 2. APIs e Interfaces

### 2.1 IPC Protocol (GUI ↔ Daemon)

Unix socket en `$XDG_RUNTIME_DIR/hyprAgent/hyprAgent.sock`

**Requests:**
```json
// Enviar mensaje
{
  "id": "msg_001",
  "method": "chat.send",
  "params": {
    "folder_id": "dev",
    "chat_id": "fix-api-bug",
    "message": "Puedes revisar el log de errores?",
    "agent": "claude-code",
    "mode": "supervised"
  }
}

// Crear carpeta
{
  "method": "folder.create",
  "params": { "name": "System", "description": "Config de Linux" }
}

// Buscar RAG
{
  "method": "rag.search",
  "params": { "folder_id": "dev", "query": "error 500 endpoint" }
}

// Limpiar RAG
{
  "method": "rag.clear",
  "params": { "folder_id": "dev" }
}

// Obtener estado
{
  "method": "state.get",
  "params": {}
}
```

**Responses (streaming):**
```json
// Token streaming
{
  "id": "msg_001",
  "type": "token",
  "data": "Revisando"
}
// ... (múltiples tokens)

// Action request (modo supervisado)
{
  "id": "msg_001",
  "type": "action_request",
  "data": {
    "action": "bash",
    "command": "tail -100 /var/log/nginx/error.log",
    "description": "Revisar últimas líneas del log de nginx"
  }
}

// Complete
{
  "id": "msg_001",
  "type": "complete",
  "data": {
    "message": "Encontrado: error 500 en línea 42...",
    "tokens_used": 1234,
    "duration_ms": 4567
  }
}

// Error
{
  "id": "msg_001",
  "type": "error",
  "data": "Error de conexión con Claude Code"
}
```

### 2.4 Context7 Integration (Documentation Lookup)

**Context7** es un servicio de [Upstash](https://upstash.com) que proporciona documentación actualizada de librerías open-source en formato `llms.txt` para LLMs y agentes AI. Se integra como **tool del agente** para que hyprAgent pueda consultar documentación en tiempo real.

**CLI:** `c7 <projectIdentifier> [query...]` (npm install -g context7, binario: `c7`)

**API REST:**
```http
GET https://context7.com/{org}/{repo}/llms.{format}?topic={query}
Format: txt (default) o json
```

**Integración en hyprAgent:**

```rust
/// Conector para Context7 — permite al agente buscar documentación de librerías
struct Context7Connector {
    client: reqwest::Client,
    cache: HashMap<String, CachedDocs>,
}

impl Context7Connector {
    /// Resuelve nombre de librería a project identifier de Context7
    async fn resolve_library(&self, name: &str) -> Result<Vec<Project>>;
    
    /// Obtiene documentación para un project identifier y query
    async fn get_docs(&self, project: &str, query: &str) -> Result<String>;
}
```

**Slash command:**
| Comando | Descripción | Ejemplo |
|---------|-------------|---------|
| `/docs` | Busca documentación de una librería | `/docs gtk4-rs listview` |
| `/docs list` | Lista librerías disponibles del contexto | `/docs list` |

**Flujo de integración:**
1. Usuario escribe `/docs gtk4-rs getting started`
2. hyprAgent resuelve `gtk4-rs` → busca en Context7
3. Context7 devuelve documentación en `llms.txt`
4. hyprAgent inyecta la documentación en el contexto del agente
5. El agente puede responder con código usando la documentación fresca

**Flujo automático (sin comando explícito):**
- El agente detecta que el usuario pregunta sobre una librería
- Automáticamente hace `c7 resolve_library_id` + `c7 get_library_docs`
- Inyecta la documentación en el prompt del sistema
- El usuario ni siquiera necesita pedirlo

**Librerías que Context7 indexa (relevantes para hyprAgent):**
- `gtk4-rs` (gtk4-rs/gtk4-rs) — Documentación de GTK4 para Rust
- `tauri-apps/tauri` — Tauri framework
- `lancedb/lancedb` — Vector database
- `tokio-rs/tokio` — Async runtime
- `serde-rs/serde` — Serialización
|- Cualquier proyecto en GitHub registrado en Context7

### 2.2 Waybar Protocol

Archivo: `~/.cache/hyprAgent/waybar.json` (escrito por el daemon)

```json
{
  "text": "🤖 hyprAgent",
  "alt": "processing",
  "class": "processing",
  "tooltip": "hyprAgent working on 'Fix API bug' • Claude Code • 3s elapsed",
  "spinner": true,
  "percentage": 100
}
```

**States y classes:**
| State | Class | CSS | Icon |
|-------|-------|-----|------|
| Idle | `idle` | normal | 🤖 |
| Processing | `processing` | spinner animation | ⏳ |
| Response ready | `ready` | subtle pulse | 🤖💬 |
| Error | `error` | red tint | ⚠️ |
| Disconnected | `offline` | dim/gray | ❌ |

### 2.3 ACP Connector (Agent Communication Protocol)

Basado en el protocolo que usa Zed para comunicarse con Claude Code, OpenCode, etc.

**Formato:** JSON-RPC 2.0 sobre stdin/stdout

**Métodos implementados:**
```json
// Tool call request (daemon → agent CLI)
{
  "jsonrpc": "2.0",
  "id": "1",
  "method": "tools/call",
  "params": {
    "name": "bash",
    "arguments": { "cmd": "ls -la" }
  }
}

// Tool call response (agent CLI → daemon)
{
  "jsonrpc": "2.0",
  "id": "1",
  "result": {
    "content": [
      { "type": "text", "text": "total 42\ndrwxr-xr-x ..." }
    ]
  }
}
```

**Adapter pattern:**
```rust
trait AgentConnector {
    async fn send_message(&self, msg: &Message) -> Result<Stream<Response>>;
    async fn execute_tool(&self, tool: &ToolCall) -> Result<ToolResult>;
    fn capabilities(&self) -> Vec<Capability>;
}
```

| Backend | Connector | Protocol |
|---------|-----------|----------|
| Claude Code | `ClaudeCodeConnector` | ACP (stdin/stdout) |
| OpenCode | `OpenCodeConnector` | ACP (stdin/stdout) |
| Gemini CLI | `GeminiCliConnector` | ACP (stdin/stdout) |
| OpenAI-compatible | `OpenAiConnector` | HTTP REST + SSE |
| Hermes Agent | `HermesConnector` | HTTP + WebSocket |
| OpenClaw | `OpenClawConnector` | SSH/HTTP |

---

## 3. RAG Engine

### 3.1 Arquitectura

```
Mensaje nuevo
    │
    ▼
┌──────────────┐    ┌──────────────────┐
│  Tokenizer     │───▶  Chunker         │
│  (tiktoken-rs) │    │  (500 tokens,   │
└──────────────┘    │   50 overlap)    │
                    └────────┬─────────┘
                             ▼
                    ┌──────────────────┐
                    │  Embedder         │
                    │  (remote API:     │
                    │   text-embedding- │
                    │   3-small o local)│
                    └────────┬─────────┘
                             ▼
                    ┌──────────────────┐
                    │  LanceDB          │
                    │  (folder index)   │
                    │  search(top_k=5)  │
                    └────────┬─────────┘
                             ▼
                    ┌──────────────────┐
                    │  RAG Context      │
                    │  (injected into   │
                    │   system prompt)  │
                    └──────────────────┘
```

### 3.2 Chunking Strategy

```rust
struct ChunkConfig {
    chunk_size: usize = 500,     // tokens
    chunk_overlap: usize = 50,   // tokens
    separator: String = "\n".to_string(),
}

// Markdown-aware chunking:
// - Respeta los bloques de código (no dividir dentro de ```)
// - Respeta headers (no dividir justo después de un #)
// - Respeta listas numeradas
```

### 3.3 Índice LanceDB

```rust
// Schema de la tabla de vectores
struct RagEntry {
    id: String,                    // UUID
    chat_id: String,               // ID del chat origen
    folder_id: String,             // ID de la carpeta
    chunk_index: u32,              // Orden dentro del mensaje
    text: String,                  // Texto del chunk
    message_id: String,            // ID del mensaje original
    created_at: i64,              // Timestamp
    vector: Vec<f32>,              // Embedding (dim=1536 para ada-002)
    metadata: HashMap<String, String>,
}
```

---

## 4. Almacenamiento

### 4.1 Estructura de Carpetas

```
~/.local/share/hyprAgent/           ← Data directory (XDG_DATA_HOME)
├── data/
│   ├── folders/
│   │   ├── {folder_uuid}/
│   │   │   ├── metadata.json       ← {name, description, created_at, icon, agent_config}
│   │   │   ├── rag/
│   │   │   │   ├── index.lance     ← LanceDB index
│   │   │   │   └── config.json     ← Embedder config
│   │   │   └── chats/
│   │   │       └── {chat_uuid}/
│   │   │           ├── metadata.json  ← {title, created_at, updated_at, agent, mode}
│   │   │           └── messages.jsonl ← Messages en JSON Lines
│   ├── settings.json               ← Global settings
│   └── templates/                  ← Guardar templates de prompts
├── logs/
│   ├── hyprAgent-daemon.log
│   ├── hyprAgent-gui.log
│   └── {agent}-{session}.log
└── cache/
    ├── waybar.json                 ← Waybar state
    └── thumbnails/                 ← Cache de avatares
```

### 4.2 Formato de Messages

```jsonl
{"id":"msg_001","chat_id":"abc123","role":"user","content":"Hola, puedes revisar el log?","timestamp":1747526400,"attachments":[],"rag_results":null}
{"id":"msg_002","chat_id":"abc123","role":"assistant","content":"[{'type':'reasoning','text':'Revisando...'},{'type':'text','text':'Encontrado error...'}]\n","timestamp":1747526405,"agent":"claude-code","tokens_in":450,"tokens_out":120,"duration_ms":5000,"actions":[{"type":"bash","command":"tail -100 /var/log/nginx/error.log","result":"...","approved":true}]}
```

**Message schema:**
```rust
struct Message {
    id: String,
    chat_id: String,
    role: Role,             // user | assistant | system | tool
    content: Vec<ContentBlock>,
    timestamp: i64,
    attachments: Vec<Attachment>,
    agent: Option<String>,
    usage: Option<TokenUsage>,
    actions: Vec<Action>,
}

enum ContentBlock {
    Text { text: String },
    Reasoning { text: String },
    Code { language: String, code: String },
    ToolCall { id: String, name: String, arguments: serde_json::Value },
    ToolResult { id: String, content: String },
}

struct Action {
    action_type: ActionType,  // bash | read | edit | write | confirm
    command: String,
    description: String,
    approved: bool,
    result: Option<String>,
}
```

---

## 5. Comandos Slash

### 5.1 Implementación

```rust
#[derive(Debug)]
enum SlashCommand {
    Help,
    Run { command: String },
    Read { path: String, lines: Option<(usize, usize)> },
    Edit { path: String, content: String },
    Write { path: String, content: String },
    Search { query: String, scope: SearchScope },
    Clear { target: ClearTarget },
    Agent { name: String },
    Mode { mode: AgentMode },
    Memory { action: MemoryAction },
    Export { format: ExportFormat },
    New { folder: Option<String> },
}

impl SlashCommand {
    fn parse(input: &str) -> Result<Self> {
        // /run pacman -Syu  → SlashCommand::Run { command: "pacman -Syu" }
        // /read ~/file.txt  → SlashCommand::Read { path: "~/file.txt", lines: None }
        // /read ~/file.txt:10-30 → with line range
        // /edit @path:pattern:replacement → sed-like edit
        // /write @path:content → write file
        // /clear → SlashCommand::Clear { target: "rag" }
        // /clear rag → explicit
        // /clear all → clear everything
        // /memory list → show RAG entries
        // /agent claude-code → switch agent
    }
}
```

---

## 6. Seguridad y Control

### 6.1 Modos de Operación

```rust
enum AgentMode {
    /// Preguntar antes de cada acción
    Supervised,
    /// Ejecución directa sin preguntar
    YOLO,
    /// Solo mostrar qué se haría (dry-run)
    Sandbox,
    /// Mostrar plan completo, pedir aprobación batch
    Plan,
}

/// Whitelist para modo YOLO
struct YoloWhitelist {
    allowed_commands: Vec<String>,        // ["ls", "cat", "head", "tail", ...]
    allowed_paths: Vec<String>,           // ["/tmp/*", "~/developments/*"]
    max_danger_level: DangerLevel,        // Safe commands only
}
```

### 6.2 Action Executor

```rust
struct ActionExecutor {
    mode: AgentMode,
    whitelist: Vec<CommandRule>,
    backup_manager: BackupManager,  // Auto-backup antes de writes
}

impl ActionExecutor {
    async fn execute(&self, action: Action) -> Result<ActionResult> {
        match self.mode {
            AgentMode::Supervised => {
                // Enviar ActionRequest al GUI
                // Esperar confirmación del usuario
                // Si confirmado, ejecutar
            }
            AgentMode::YOLO => {
                if self.is_whitelisted(&action) {
                    self.run(action).await
                } else {
                    Err(DangerousActionError)
                }
            }
            AgentMode::Sandbox => {
                // Return simulacion del resultado
                self.dry_run(action).await
            }
        }
    }
}
```

---

## 7. Gestión de Errores y Logging

### 7.1 Logging

```rust
// tracing events estructurados
// Niveles: error, warn, info, debug, trace

tracing::info!(
    event = "chat.send",
    chat_id = %chat_id,
    agent = %agent_name,
    mode = ?mode,
    "Mensaje enviado al agente"
);

// Rotación de logs: 10MB por archivo, 5 archivos máximo
```

**Archivos de log:**
- `logs/hyprAgent-daemon.log` — Eventos del backend
- `logs/hyprAgent-gui.log` — Eventos de UI
- `logs/{agent}-{session}.log` — Logs específicos por agente/sesión

### 7.2 Estrategia de Errores

```rust
enum AgentError {
    Connection(String),          // No se puede conectar al agente
    Timeout,                      // Timeout de respuesta
    ToolExecution(String),       // Error ejecutando tool
    PermissionDenied(Action),    // Acción bloqueada por modo
    ParseError(String),          // Error parseando respuesta
    RagError(String),            // Error en RAG
    AgentDisconnected,           // Proceso agente terminado
}
```

---

## 8. Performance Targets

| Operación | Target | Medición |
|-----------|--------|----------|
| Carga de GUI | < 500ms | cold start con 100 chats |
| RAG search | < 100ms | índice con 10k chunks |
| Switcheo de carpetas | < 50ms | Sin recarga de RAG |
| Cambio de agente | < 200ms | Sin reiniciar proceso |
| Escritura de waybar.json | < 5ms | File write |
| Spinner rendering | 60fps | GTK frame clock |
| Mensajes por chat | 10k+ | Sin paginación lazy |
| Logging overhead | < 1ms por evento | tracing async |
| Memoria idle | < 50MB | RSS |
| Memoria activa | < 200MB | Con RAG index loaded |

---

## 9. Integraciones Externas

### 9.1 Waybar

- El daemon escribe `~/.cache/hyprAgent/waybar.json` en cada cambio de estado
- El módulo custom de waybar (`custom/hyprAgent`) lee este archivo
- `on-click` → `hyprctl dispatch exec hyprAgent` o `hyprAgent gui toggle`
- Spinner CSS = animation dots en cuadrícula 3×3

### 9.2 Walker

- Opcional: Walker como menú rápido para acciones predefinidas (no es la GUI principal)
- Comando: `/agent menu` → abre Walker con opciones rápidas
- Similar al menú de HyprCaffeine

### 9.3 AUR Packaging

- PKGBUILD en GitHub releases
- Dependencias: gtk4, gtk4-layer-shell, hyprland (opcional, solo para features Hyprland)
- Post-install: config templates, waybar module setup (heredar de HyprCaffeine)

---

## 10. Desarrollo y Testing

### 10.1 Toolchain

```bash
# Rust
rustup target add x86_64-unknown-linux-gnu
cargo install cargo-watch  # Desarrollo
cargo install cargo-tarpaulin  # Code coverage

# Dependencias del sistema (Arch)
sudo pacman -S gtk4 gtk4-layer-shell glib2
```

### 10.2 Testing Strategy

| Tipo | Framework | Objetivo |
|------|-----------|----------|
| Unit tests | `#[test]` en Rust | Funciones puras, parsers, serialización |
| Integration | `#[cfg(test)]` + `tokio::test` | IPC, agents connectors |
| E2E | Bash script + hyprctl | GUI + Waybar + interacción real |
| UI | GTK test utilities | Widget rendering, signals |

### 10.3 CI/CD

```yaml
# .github/workflows/ci.yml
- cargo check
- cargo test
- cargo clippy -- -D warnings
- cargo build --release
```

---

## 11. Estructura de Directorios del Proyecto

```
hyprAgent/
├── Cargo.toml
├── Cargo.lock
├── src/
│   ├── main.rs                 ← Entry point (GUI o daemon según flag)
│   ├── daemon/
│   │   ├── mod.rs
│   │   ├── server.rs           ← Unix socket IPC server
│   │   ├── message_router.rs   ← Enrutamiento de mensajes a agentes
│   │   ├── action_executor.rs  ← Ejecución de acciones (bash, etc.)
│   │   └── state_manager.rs    ← Estado, persistencia
│   ├── agents/
│   │   ├── mod.rs
│   │   ├── connector.rs        ← Trait AgentConnector
│   │   ├── claude_code.rs      ← ACP connector para Claude Code
│   │   ├── open_code.rs        ← ACP connector para OpenCode
│   │   ├── gemini_cli.rs       ← ACP connector para Gemini CLI
│   │   ├── openai_compat.rs    ← HTTP connector para OpenAI-compatible
│   │   ├── hermes.rs           ← Connector para Hermes Agent
│   │   └── openclaw.rs         ← Connector para OpenClaw
│   ├── rag/
│   │   ├── mod.rs
│   │   ├── embedder.rs         ← Embedding API client
│   │   ├── chunker.rs          ← Text chunking
│   │   ├── index.rs            ← LanceDB wrapper
│   │   └── searcher.rs         ← Búsqueda y ranking
│   ├── gui/
│   │   ├── mod.rs
│   │   ├── app.rs              ← GTK4 Application
│   │   ├── window.rs           ← Main window
│   │   ├── sidebar.rs          ← Folder + Chat tree
│   │   ├── chat_view.rs        ← Message list view
│   │   ├── input_bar.rs        ← Entry + commands
│   │   ├── message_bubble.rs   ← Custom message widget
│   │   ├── spinner_widget.rs   ← 3×3 animated dots
│   │   └── agent_selector.rs   ← Agent dropdown
│   ├── commands/
│   │   ├── mod.rs
│   │   ├── parser.rs           ← Slash command parser
│   │   ├── executor.rs         ← Command execution
│   │   └── builtins.rs         ← Built-in commands
│   ├── storage/
│   │   ├── mod.rs
│   │   ├── messages.rs         ← Messages DB (JSONL)
│   │   ├── folders.rs          ← Folder CRUD
│   │   ├── settings.rs         ← Settings persistence
│   │   └── logs.rs             ← Log rotation
│   ├── waybar/
│   │   ├── mod.rs
│   │   └── publisher.rs        ← Escribe waybar.json
│   └── utils/
│       ├── mod.rs
│       ├── markdown.rs         ← Markdown renderer
│       └── config.rs           ← Config parser
├── resources/
│   ├── icons/                  ← App icons
│   ├── themes/                 ← GTK CSS themes
│   │   └── catppuccin.css
│   └── waybar/
│       ├── module.json         ← Waybar module template
│       └── waybar-css.css      ← CSS con spinner
├── tests/
│   ├── integration/
│   │   ├── ipc_test.rs
│   │   └── rag_test.rs
│   └── fixtures/
│       └── sample_data.jsonl
├── PKGBUILD
├── .SRCINFO
├── hyprAgent.install           ← Post-install script
├── install.sh                  ← Manual install
└── docs/
    ├── PRD.md
    ├── TRD.md
    ├── PLAN.md
    └── AGENTS.md               ← Para agentes de IA como yo
```
