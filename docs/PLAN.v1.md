# Implementation Plan — hyprAgent

> **Plan de implementación por fases → hitos entregables**
> Cada fase produce algo funcional y desplegable. No hay fases "solo código".

---

## Timeline Estimado

| Fase | Duración | Entregable |
|------|----------|------------|
| **Fase 0** — Scaffold | 3 días | Proyecto Rust compila, GTK4 window vacía, daemon corre |
| **Fase 1** — Chat UI + Almacenamiento | 5 días | GUI con sidebar + chat + historial persistente |
| **Fase 2** — Agente OpenAI-compatible | 4 días | Chat funcional con backend LLM, streaming de tokens |
| **Fase 3** — Slash Commands + RAG | 5 días | Comandos básicos, RAG por folder con embeddings |
| **Fase 4** — Waybar + Spinner + Estados | 3 días | Módulo waybar, animación spinner cuadrada, estados |
| **Fase 5** — ACP + Multi-Agente | 5 días | Claude Code, OpenCode, Gemini CLI via ACP |
| **Fase 6** — Hermes + OpenClaw | 3 días | Conectores para Hermes Agent y OpenClaw |
| **Fase 7** — Modos YOLO/Supervisado | 3 días | Sistema de permisos, whitelist, confirmaciones |
| **Fase 8** — Polish + Packaging | 4 días | Temas, AUR, Waybar setup, docs finales |
| **Total** | **~35 días** | |

---

## Fase 0 — Scaffold (3 días)

### Objetivo
Tener el proyecto compilando, con la estructura de directorios, CLI básico y un daemon que se inicie/para.

### Tareas

```
🟢 Día 1 — Inicialización
  - cargo new hyprAgent --bin
  - Cargo.toml con dependencias base:
    - gtk4, gtk4-layer-shell, glib
    - tokio (async runtime)
    - serde, serde_json (serialización)
    - tracing, tracing-subscriber (logging)
    - reqwest (HTTP)
    - clap (CLI argument parser)
  - Estructura de src/ (mod.rs stub para cada módulo)
  - git init + .gitignore

🟢 Día 2 — CLI + Config
  - CLI parser con subcomandos:
    - hyprAgent daemon [start|stop|status]
    - hyprAgent gui [show|hide|toggle]
    - hyprAgent waybar [on|off|status]
  - Config loader (~/.config/hyprAgent/config.yaml)
  - Config default con placeholder de agentes

🟢 Día 3 — Daemon scaffold
  - Unix socket server (tokio + serde)
  - PID file management (evitar duplicados)
  - Systemd user service template
  - Log inicial (~/.local/share/hyprAgent/logs/)
  - Verificación: daemon inicia, socket existe, responde ping
```

### Criterio de aceptación
```bash
hyprAgent daemon start
# → "Daemon started (PID 12345)"

hyprAgent daemon status
# → "Running (PID 12345) — Socket: /run/user/1000/hyprAgent/hyprAgent.sock"

hyprAgent gui
# → Se abre ventana GTK4 vacía (sin sidebar, sin chat)
```

### Archivos creados
```
src/main.rs
src/cli.rs
src/config.rs
src/daemon/mod.rs
src/daemon/server.rs
src/gui/mod.rs
src/gui/window.rs
```

---

## Fase 1 — Chat UI + Almacenamiento (5 días)

### Objetivo
GUI funcional con sidebar de carpetas/chats, panel de conversación, y persistencia a disco.

### Tareas

```
🟢 Día 1-2 — Sidebar UI
  - FolderTreeView: GtkTreeView con modelo TreeStore
    - Nivel 1: Carpetas (📁 Dev, 📁 System)
    - Nivel 2 dentro de cada carpeta: Chats (💬 Fix API bug)
  - Context menu (right-click): New Folder, Rename, Delete
  - Double-click en folder: expand/collapse
  - Click en chat: seleccionar y cargar mensajes
  - Drag-and-drop para reorganizar chats entre carpetas
  - Botón [+] para crear nuevo chat

🟢 Día 2-3 — Chat View
  - GtkScrolledWindow con GtkListView para mensajes
  - MessageBubble widget personalizado:
    - User messages: alineación derecha, fondo azul
    - AI messages: alineación izquierda, fondo gris
    - Markdown rendering básico (código, links, listas)
  - Fecha separador entre días
  - Loading state mientras espera respuesta

🟢 Día 4 — Input Bar
  - GtkEntry con placeholder "Escribe un mensaje..."
  - Botón Send (Enter o click)
  - Command hint dropdown al escribir "/"
  - Auto-resize del input

🟢 Día 5 — Persistencia
  - Storage module completo:
    - Folders CRUD (create, read, update, delete)
    - Chats CRUD (create, read, update, delete)
    - Messages append-only (JSONL)
  - Carga de datos al iniciar GUI
  - Auto-save cada mensaje
```

### Criterio de aceptación
```bash
# Crear carpeta
hyprAgent folder create "Dev" --description "Proyectos de desarrollo"

# Crear chat dentro
hyprAgent chat create "Dev" "Fix API bug"

# Enviar mensaje (sin backend todavía — se guarda)
# → Se guarda en ~/.local/share/hyprAgent/data/.../messages.jsonl

# Cerrar y abrir GUI
# → Sidebar muestra "Dev" → "Fix API bug" con el mensaje guardado
```

### Archivos clave
```
src/gui/sidebar.rs
src/gui/chat_view.rs
src/gui/message_bubble.rs
src/gui/input_bar.rs
src/storage/folders.rs
src/storage/messages.rs
src/storage/settings.rs
```

---

## Fase 2 — Agente OpenAI-compatible (4 días)

### Objetivo
Poder chatear con un LLM vía API OpenAI-compatible y ver los tokens en streaming.

### Tareas

```
🟢 Día 1 — Conector HTTP
  - OpenAiConnector implementando AgentConnector trait
  - POST a /v1/chat/completions con messages[]
  - Soporte de streaming (SSE /server-sent-events)
  - Manejo de errores de conexión, timeouts, rate limits
  - Config: api_key, base_url, model, max_tokens, temperature

🟢 Día 2 — Integración GUI ↔ Daemon
  - IPC: GUI envía "chat.send", daemon responde con streaming tokens
  - Token streaming en tiempo real en el bubble
  - Cancel (detener generación en curso)
  - Mostrar última parte del mensaje en el chat

🟢 Día 3 — Agent Selector
  - AgentSelector dropdown en la parte inferior
  - Opciones: todos los agentes configurados
  - Persistencia: recordar último agente usado por carpeta
  - Estado visual mostrando agente activo

🟢 Día 4 — Config UI
  - Ventana de settings (GtkPreferencesWindow)
  - Add/Edit/Remove agent config
  - Campos: name, provider (openai / anthropic / custom), base_url, api_key, model
  - Test connection button
```

### Criterio de aceptación
```bash
# Configurar agente
hyprAgent agent add "mi-llm" \
  --provider openai \
  --base-url "https://api.z.ai/v1" \
  --model "glm-5.1"

# Chatear en GUI → mensaje viaja al daemon → daemon llama API → streaming
# → Texto aparece en tiempo real en el bubble
# → Mensaje se guarda en historial
```

---

## Fase 3 — Slash Commands + RAG (5 días)

### Objetivo
Poder ejecutar comandos slash y tener memoria persistente por carpeta.

### Tareas

```
🟢 Día 1 — Slash Command Parser
  - Parser de /commands
  - Autocomplete en input bar al escribir "/"
  - Help (/help → lista de comandos)
  - Comandos básicos funcionales (modo YOLO disabled aún)

🟢 Día 2 — /run / /read / /edit / /write
  - Ejecución de comandos bash con captura de output
  - Lectura de archivos (con line range)
  - Edición de archivos (find+replace puro, como `patch`)
  - Escritura de archivos (overwrite)
  - Todos under ActionExecutor (modo sandbox for now)

🟢 Día 3 — RAG Architecture
  - Embedder client (OpenAI embeddings API o configurable)
  - Chunker (500 tokens, 50 overlap, markdown-aware)
  - LanceDB index por carpeta
  - Search (top_k=5)

🟢 Día 4 — RAG Integration
  - Al enviar mensaje: search RAG → inject context into system prompt
  - Al recibir respuesta: chunk y guardar en RAG index
  - /clear rag → wipe index de la carpeta
  - /memory list → mostrar entries del RAG
  - Marcar mensajes como "importantes" (prioridad en RAG)

🟢 Día 5 — RAG Settings + Tuning
  - Configurable: chunk_size, top_k, embedder model
  - /search "query" → buscar en historial (no RAG, búsqueda textual)
  - Dry-run: "/rag test query" → muestra qué recuperaría
```

### Criterio de aceptación
```bash
# En una carpeta "Dev", crear varios chats hablando de una API
# Luego en un nuevo chat de la misma carpeta:
# "Recuerdas el error 500 del que hablamos?" → RAG recupera contexto

/clear rag
# → "RAG index cleared (0 chunks)"

/run ls -la
# → Muestra output del comando

/read Cargo.toml
# → Muestra contenido del archivo
```

---

## Fase 4 — Waybar + Spinner + Estados (3 días)

### Objetivo
Botón funcional en Waybar con el spinner cuadrado animado.

### Tareas

```
🟢 Día 1 — Waybar Publisher
  - Daemon escribe ~/.cache/hyprAgent/waybar.json
  - Estados: idle, processing, ready, error, offline
  - Tooltip: muestra agente activo + folder + tiempo transcurrido
  - On-click: hyprctl dispatch exec hyprAgent gui (o toggle)
  - Polling cada 1s desde waybar (custom module)

🟢 Día 2 — Waybar Module + Setup Script
  - waybar/module.json: {"custom/hyprAgent": {...}}
  - waybar/waybar-css.css: estilos para cada estado
  - hyprAgent waybar-setup: install script (hereda de HyprCaffeine)
  - hyprAgent waybar-setup --force: replace

🟢 Día 3 — Spinner Widget
  - SpinnerWidget: GActor personalizado en GTK4
  - 9 puntos en cuadrícula 3×3 (matriz de 3×3 CSS dots)
  - Animación CSS: fade-in/out secuencial de cada punto
    - Posiciones: (0,0)→(1,0)→(2,0)→(2,1)→(2,2)→(1,2)→(0,2)→(0,1)→(0,0)
  - 60fps, zero CPU (compositor GPU)
  - Inicia/para cuando el agente empieza/termina de procesar
```

### Criterio de aceptación
```bash
# Estado idle → waybar muestra 🤖 hyprAgent (texto normal)
# Enviar mensaje → botón cambia a spinner cuadrado animado
# Respuesta completa → 🤖 hyprAgent 💬 (pulse sutil)
# Error → ⚠️ rojo

# Click en el botón → se abre la GUI
```

### Spinner CSS (referencia)
```css
@keyframes dot-anim {
  0%, 100% { opacity: 0.15; transform: scale(0.75); }
  20% { opacity: 1; transform: scale(1); }
}
.dot:nth-child(1) { animation-delay: 0s; }
.dot:nth-child(2) { animation-delay: 0.1s; }
/* ... 9 dots con delays secuenciales (ciclo de 0.9s) */
```

---

## Fase 5 — ACP + Multi-Agente (5 días)

### Objetivo
Soportar Claude Code, OpenCode y Gemini CLI como backends via ACP.

### Tareas

```
🟢 Día 1 — ACP Client Protocol
  - Implementar ACP JSON-RPC 2.0 client
  - Spawn de proceso (tokio::process::Command)
  - stdin/stdout communication
  - Tool call routing: tools/call → execute en ActionExecutor
  - Manejo de errores: proceso crash, timeout, parse error

🟢 Día 2 — Claude Code Connector
  - Buscar claude en PATH
  - Config: comando, args, workdir, max_tokens
  - Detectar disponibilidad: "claude --version"
  - Tool discovery: qué tools expone Claude Code
  - Mapeo de tools: bash, read, edit, write, glob

🟢 Día 3 — OpenCode Connector
  - Buscar opencode en PATH
  - Config similar a Claude Code
  - Adaptar mapeo de tools
  - Probar con un comando simple

🟢 Día 4 — Gemini CLI Connector
  - Buscar gemini-cli en PATH
  - Config específica de Gemini
  - Probar integración

🟢 Día 5 — UI Multi-Agente
  - AgentSelector mejorado: iconos, descripciones cortas
  - Sidebar muestra qué agente está usando cada chat
  - Cambiar agente mid-conversación
  - Estado "agent not installed" si no está en PATH
  - Auto-detección de agentes disponibles
```

### Criterio de aceptación
```bash
# Configurar Claude Code
hyprAgent agent add "claude-code" --type acp --command "claude"

# Enviar en GUI: "Hazme un script bash"
# → Daemon spawns `claude` process
# → Claude Code ejecuta tools vía ACP
# → Output stream al bubble

# Cambiar a OpenCode
# → Igual pero con `opencode`

# Si claude no está instalado:
# → AgentSelector lo muestra como "⚠️ No disponible"
```

---

## Fase 6 — Hermes + OpenClaw (3 días)

### Objetivo
Conectarse a Hermes Agent (el agente que soy yo) y a OpenClaw.

### Tareas

```
🟢 Día 1 — Hermes Connector
  - HTTP POST al gateway de Hermes (configurable: localhost:8080, NUC, etc.)
  - Stream de respuesta (SSE o WebSocket)
  - Config: base_url, auth token (opcional)
  - Tool discovery: qué tools expone Hermes

🟢 Día 2 — OpenClaw Connector
  - SSH/HTTP a servidor OpenClaw
  - Config: host, port, auth method (key, token)
  - Mapeo de tools OpenClaw
  - Manejo de conexión SSH persistente

🟢 Día 3 — Connection Manager
  - Estado de conexión: connected, connecting, disconnected, error
  - Reconexión automática con backoff
  - Timeouts configurables
  - Notificación en GUI si se pierde conexión
```

### Criterio de aceptación
```bash
# Conectar a Hermes local
hyprAgent agent add "hermes" --type hermes --base-url "http://localhost:8080"

# Conectar a OpenClaw
hyprAgent agent add "openclaw" --type openclaw --host "192.168.1.5" --port 8080

# Chatear con Hermes desde la GUI
# → Mensajes viajan a Hermes gateway
# → Respuestas vuelven al bubble
```

---

## Fase 7 — Modos YOLO/Supervisado (3 días)

### Objetivo
Control granular de lo que el agente puede hacer.

### Tareas

```
🟢 Día 1 — Permission System
  - Modo Supervised: ActionRequest → UserConfirmation → Execute
  - Modo YOLO: whitelist check → execute direct
  - Modo Sandbox: dry-run → show output without executing
  - Modo Plan: collect actions → show plan → approve/reject all
  - UI: confirmation dialog con "Allow", "Deny", "Allow always"

🟢 Día 2 — Whitelist Configuration
  - Config YAML: allowed_commands, allowed_paths, blocked_commands
  - Ejemplo config:
    ```yaml
    modes:
      yolo:
        allowed_commands: ["ls", "cat", "head", "tail", "pwd", "echo", "date"]
        allowed_paths: ["~/developments/*", "/tmp/*"]
        blocked_commands: ["rm -rf", "sudo", ">", "|"]
    ```
  - Danger level: safe → warn → dangerous → blocked

🟢 Día 3 — Backup + Safety
  - Auto-backup antes de writes/edits
  - "Undo" para últimas 5 acciones
  - Log de todas las acciones ejecutadas (audit trail)
  - Modo Plan: "El agente quiere ejecutar 3 acciones:
    1. rm -rf ~/test (⚠️ peligroso)
    2. ls -la ~/ (✅ seguro)
    3. cat ~/file.txt (✅ seguro)
    ¿Aprobar todo?"
```

### Criterio de aceptación
```bash
# Modo supervisado:
# Usuario: "Borra el archivo temp.txt"
# → Ventana: "El agente quiere ejecutar: rm ~/temp.txt" [✓ Permitir] [✗ Denegar]

# Modo YOLO:
# → Ejecuta automático

# Modo Sandbox:
# → "Dry-run: se ejecutaría: rm ~/temp.txt (output simulado)"

# Log de acciones:
cat ~/.local/share/hyprAgent/logs/audit.log
# [2026-05-17 20:00:00] bash rm ~/temp.txt → EXIT 0 (approved)
```

---

## Fase 8 — Polish + Packaging (4 días)

### Objetivo
Producto listo para release.

### Tareas

```
🟢 Día 1 — Temas Visuales
  - Catppuccin Mocha theme (como en HyprCaffeine)
  - GTK CSS personalizado:
    - Dark background (#1e1e2e)
    - Accent verde (#a6e3a1)
    - Texto (white → #cdd6f4)
    - Bordes redondeados (14px)
  - Toggle light/dark mode

🟢 Día 2 — Performance + Edge Cases
  - Chats con 10k+ mensajes → lazy loading + virtual scrolling
  - RAG con carpetas de 100k chunks → pagination
  - Detección de agente desconectado
  - Recovery: si el daemon crashea, recuperar estado al reiniciar

🟢 Día 3 — AUR Package
  - PKGBUILD con:
    - source: GitHub release tarball
    - depends: gtk4, gtk4-layer-shell
    - optdepends: claude (para Claude Code), opencode, gemini-cli
  - Post-install: crear config template, waybar module
  - CHANGELOG.md
  - README.md con screenshots + quickstart

🟢 Día 4 — Docs + Release
  - AGENTS.md para IA agents (como HyprCaffeine)
  - PRD.md, TRD.md, PLAN.md finalizados
  - GitHub release v0.1.0
  - Screenshots de todas las funcionalidades
```

### Criterio de aceptación
```bash
# Install
git clone https://github.com/hbuddenberg/hyprAgent
cd hyprAgent && ./install.sh

# Start
hyprAgent daemon start
hyprAgent gui
hyprAgent waybar-setup
# → Todo funciona. Waybar botón visible. GUI se abre y cierra.

# Chatear
# → Mensaje → RAG → LLM → streaming → guardado → waybar spinner
```

---

## Dependencias entre Fases

```
Fase 0 ──▶ Fase 1 ──▶ Fase 2 ──▶ Fase 3 ──▶ Fase 5 ──▶ Fase 6
                │         │                        │
                │         └──────▶ Fase 4 ─────────┤
                │                                   │
                └──────────────▶ Fase 7 ◀───────────┘
                                        │
                                        ▼
                                    Fase 8
```

- **Fase 0** es prerequisito de todo
- **Fase 1** es prerequisito de GUI
- **Fase 2** necesita Fase 1 (para mostrar respuestas)
- **Fase 3** necesita Fase 2 (para tener agente que responda) y Fase 1 (para storage)
- **Fase 4** puede empezar después de Fase 2 (necesita estados de procesamiento)
- **Fase 5** necesita Fase 2 (necesita AgentConnector trait)
- **Fase 6** necesita Fase 5 (mismo patrón de connector)
- **Fase 7** puede ir en paralelo con Fase 5-6 (depende solo de Fase 1)
- **Fase 8** necesita todo lo demás

---

## Riesgos Identificados en la Implementación

| Riesgo | Fase | Mitigación |
|--------|------|-----------|
| GTK4 layer-shell no funciona en todas las versiones de Hyprland | 0 | Probar en hyprland-git y estable. Fallback a ventana normal. |
| ACP protocol no documentado públicamente | 5 | Implementar adapter genérico, capturar raw I/O para debugging. |
| Claude Code cambia su protocolo ACP | 5 | Versionar el adapter. Separar en módulo con tests de compatibilidad. |
| LanceDB embedder depende de API externa | 3 | Soporte para local embeddings (llama.cpp, bert) como fallback. |
| GTK4 rendering de 10k+ mensajes lento | 8 | Virtual scrolling (GtkListview con modelo paginado). |
| Rust + GTK4: tiempos de compilación largos | 0 | Usar cargo check + mold linker. CI con sccache. |
