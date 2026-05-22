# PRD — hyprAgent (tentative name) / hyprCompanion

> **Product Requirements Document**
> Agente conversacional nativo para Hyprland — chat multi-agente con memoria persistente, RAG contextual, integración Waybar, y control autónomo del escritorio.

---

## 1. Resumen Ejecutivo

**Visión:** Un asistente AI conversacional nativo de Hyprland que funcione como un "compañero de escritorio" — capaz de chatear, recordar contexto, ejecutar acciones en el sistema, y coordinarse con otros agentes (Claude Code, OpenCode, Gemini CLI, Hermes Agent, OpenClaw).

**Público objetivo:**
- Usuarios avanzados de Hyprland (Arch, NixOS)
- Desarrolladores que trabajan con múltiples agentes AI
- Entusiastas del automation en Linux

**Diferenciador vs hypragent existente:**
| Aspecto | hypragent (GarriguesN) | hyprAgent (este proyecto) |
|---------|----------------------|--------------------------|
| Naturaleza | Config de OpenCode SKILLS | App nativa con GUI propia |
| Interfaz | Terminal (OpenCode CLI) | GUI desktop + Waybar + CLI |
| Multi-agente | Solo OpenCode | OpenAI-compatible + ACP |
| Memoria | No tiene | RAG por carpeta de chat |
| Organización | Una sesión | Carpetas con sub-chats |
| Histórico | Log de terminal | Histórico completo + búsqueda |

---

## 2. Investigación de Nombres

| Nombre | Existe? | Descripción | Conflicto? |
|--------|---------|-------------|------------|
| `hyprAgent` / `hypragent` | ✅ Sí | `GarriguesN/hypragent` (⬡ 0 stars), `markjspivey-xwisee/HyprAgent-Protocol` (⭐ 1) | ⚠️ **parcial** — hypragent es un pack de config para OpenCode, no una GUI. hyprAgent-Protocol es un protocol spec. **Ambos están verdes y sin tracción.** |
| `hyprCompanion` | ✅ Sí | `Kirottu/hyprcompanion` (⭐ 1) — helper DWM-like para Hyprland, inactivo desde 2023 | ✅ **Bajo** — proyecto muerto y no-relacionado |
| `hyprMind` | ❌ No | — | ✅ Libre |
| `hyprBrain` | ❌ No | — | ✅ Libre |
| `hyprChat` | ❌ No | — | ✅ Libre |

**Recomendación:** `hyprAgent` — a pesar de la colisión parcial, el alcance es completamente diferente (app GUI vs config CLI) y el proyecto existente tiene 0 tracción. Podemos distinguirnos claramente. Alternativa: `hyprMind`.

**Flag de diferenciación:** "hyprAgent no es una skin de OpenCode — es un chat de agentes completo con su propia GUI, memoria RAG y Waybar integration."

---

## 3. User Stories

### Must-Have (MVP)

| ID | Story | Prioridad |
|----|-------|-----------|
| US-01 | Como usuario, quiero un **chat conversacional** donde pueda enviar mensajes y recibir respuestas del agente AI | P0 |
| US-02 | Como usuario, quiero **múltiples backends** (OpenAI-compatible, Claude Code, OpenCode, Gemini CLI) seleccionables por chat | P0 |
| US-03 | Como usuario, quiero **carpetas de chats** donde organizar conversaciones relacionadas bajo un mismo contexto | P0 |
| US-04 | Como usuario, quiero que cada carpeta tenga **memoria RAG persistente** para que el agente recuerde contexto de la carpeta | P0 |
| US-05 | Como usuario, quiero un **botón en Waybar** que abra el chat y muestre un **spinner animado** (puntos cuadrados) cuando está procesando | P0 |
| US-06 | Como usuario, quiero que el agente pueda **ejecutar acciones en el sistema** (scripts, comandos, archivos) | P0 |
| US-07 | Como usuario, quiero un **historial completo** de todos los mensajes con búsqueda | P0 |
| US-08 | Como usuario, quiero poder **recordar/olvidar** (clear RAG) contexto específico | P0 |

### Should-Have

| ID | Story | Prioridad |
|----|-------|-----------|
| US-09 | Como usuario, quiero **modo YOLO** (sin confirmación) y **modo supervisado** (aprobación por acción) | P1 |
| US-10 | Como usuario, quiero comandos tipo `/terminal`, `/read`, `/edit` similares a Claude Code / OpenCode | P1 |
| US-11 | Como usuario, quiero conectarme a **Hermes Agent** y **OpenClaw** desde el mismo chat | P1 |
| US-12 | Como usuario, quiero que el botón de Waybar cambie de estado según si hay un agente activo (idle → processing → response) | P1 |

### Nice-to-Have

| ID | Story | Prioridad |
|----|-------|-----------|
| US-13 | Como usuario, quiero **templates de prompts** guardados para reutilizar | P2 |
| US-14 | Como usuario, quiero exportar/importar conversaciones | P2 |
| US-15 | Como usuario, quiero un **menú contextual** (Walker-style) para acciones rápidas | P2 |
| US-16 | Como usuario, quiero **temas visuales** (Catppuccin, etc.) | P2 |

---

## 4. Funcionalidades Detalladas

### 4.1 Chat UI (GTK4 / Walker / GTK Layer Shell)

```
┌──────────────────────────────────────────────────┐
│  hyprAgent ──────── [⋮] [-] [✕]                   │
│  ┌──────────────────────────────────────────────┐ │
│  │ 📁 Dev (carpeta activa)        [+ New Chat]   │ │
│  │  ├── 💬 Fix API bug                          │ │
│  │  ├── 💬 Refactor database                     │ │
│  │  └── 💬 Deploy script (actual) ←              │ │
│  │ 📁 System                                     │ │
│  │  ├── 💬 Config hyprland                       │ │
│  │  └── 💬 Performance tuning                    │ │
│  │ 📁 Research                                    │ │
│  │  └── 💬 RAG implementation                    │ │
│  └──────────────────────────────────────────────┘ │
│                                                    │
│  ┌──────────────────────────────────────────────┐ │
│  │ [System] Fix API bug                         │ │
│  │ 📅 17 May 2026                              │ │
│  │                                              │ │
│  │ 🧑 El endpoint /api/users retorna 500       │ │
│  │                                              │ │
│  │ ┌──────────────────────────────────────────┐ │ │
│  │ │ 🤖 Vamos a debuggear. Revisando el log...  │ │ │
│  │ │ ┌────────────────────────────────────────┐ │ │
│  │ │ │ ⏳  ■ ■ ■                              │ │ │
│  │ │ │ ■ ■ ■  (spinner cuadrado)             │ │ │
│  │ │ └────────────────────────────────────────┘ │ │
│  │ │ ✅ Encontrado: falta validación en línea 42│ │ │
│  │ │ 💾 ¿Quieres que lo arregle? [Yes] [No]    │ │ │
│  │ └──────────────────────────────────────────┘ │ │
│  │                                              │ │
│  │ [Input message...]                    [Send] │ │
│  │ [/help] [/run] [/read] [/edit]               │ │
│  └──────────────────────────────────────────────┘ │
│                                                    │
│  [🤖 Claude Code] [🔓 YOLO] [📎 Files] [🧹 Clear] │
└──────────────────────────────────────────────────┘
```

**Componentes clave:**
- **Sidebar izquierdo:** Árbol de carpetas → chats
- **Panel central:** Conversación con burbujas
- **Input bar:** Texto + comandos slash + selector de agente
- **Bottom bar:** Estado, modo YOLO/supervisado, acciones

### 4.x Sistema de Subida y Manejo de Archivos

**¿Por qué es crítico?** El agente necesita ver código, imágenes, documentos y logs para poder ayudarte. Sin file upload, el chat es solo texto.

**Soporte de tipos de archivo:**

| Tipo | Extensión | Cómo lo procesa el agente |
|------|-----------|--------------------------|
| **Código** | `.py`, `.rs`, `.js`, `.ts`, `.go`, `.c`, `.cpp`, `.h`, `.sh`, `.bash`, `.lua`, `.toml`, `.yaml`, `.yml`, `.json`, `.md`, `.css`, `.html`, `.conf` | Lee el contenido y lo inyecta en el contexto del mensaje como "Archivo: path/to/file\n\`\`\`lenguaje\n{contenido}\n\`\`\`" |
| **Imágenes** | `.png`, `.jpg`, `.jpeg`, `.webp`, `.svg`, `.gif` | Envía a modelo con visión (si el backend lo soporta) o convierte a descripción textual |
| **Documentos** | `.pdf`, `.docx`, `.txt`, `.log` | Extrae texto (OCR básico para PDF) y lo agrega al contexto |
| **Archivos comprimidos** | `.zip`, `.tar.gz` | Lista contenido + permite extraer archivos individuales |
| **Binarios** | Otros | Solo metadatos (nombre, tamaño, tipo MIME) + opción de hash |

**Flujo de subida:**

```
Usuario arrastra/sube archivo
        │
        ▼
┌────────────────────────────┐
│  Copy a ~/.cache/hyprAgent/ │
│  uploads/{chat_id}/{file}   │
└────────────┬───────────────┘
             ▼
┌────────────────────────────┐
│  Detectar tipo MIME        │
│  Si es texto/imagen/doc →  │
│    procesar contenido       │
│  Si es binario → metadatos  │
└────────────┬───────────────┘
             ▼
┌────────────────────────────┐
│  Adjuntar al mensaje:      │
│  {role: "user",            │
│   content: "...",          │
│   attachments: [{           │
│     type: "code|image|doc", │
│     path: "...",            │
│     content: "..."          │
│   }]}                      │
└────────────────────────────┘
             ▼
┌────────────────────────────┐
│  Enviar al agente con el    │
│  contenido inyectado en el  │
│  mensaje del usuario        │
└────────────────────────────┘
```

**UI de File Upload:**
- Botón 📎 en el input bar → abre file picker nativo GTK
- Drag & drop de archivos directamente al área de chat
- Vista previa de archivos adjuntos antes de enviar
- Miniaturas para imágenes
- Indicador de progreso para archivos grandes (>10MB)
- Límite configurable: 50MB por archivo (default), 200MB total por mensaje

**Drag & Drop visual:**
```
┌──────────────────────────────────────┐
│                                      │
│         📄 Cargo.toml (3KB)         │
│         🖼️ screenshot.png (2MB)      │
│         📜 error.log (45KB)          │
│                                      │
│   [Arrastra archivos aquí o haz clic]│
│                                      │
└──────────────────────────────────────┘
```

### 4.2 Arquitectura de Chats y Carpetas

```
~/.local/share/hyprAgent/
├── data/
│   ├── folders/
│   │   ├── dev/
│   │   │   ├── metadata.json          ← Nombre, desc, created_at, agent config
│   │   │   ├── rag/
│   │   │   │   └── index/             ← Vector store (chroma/lance/faiss)
│   │   │   ├── chats/
│   │   │   │   ├── fix-api-bug/
│   │   │   │   │   ├── metadata.json  ← Título, created_at, model
│   │   │   │   │   └── messages.jsonl ← Histórico de mensajes
│   │   │   │   ├── refactor-db/
│   │   │   │   │   ├── metadata.json
│   │   │   │   │   └── messages.jsonl
│   │   │   │   └── ...
│   │   ├── system/
│   │   │   ├── ...
│   │   └── research/
│   │       ├── ...
│   ├── settings.json                   ← Config global
│   └── agents/
│       └── (configs de agentes)
├── logs/
│   ├── agent.log                       ← Log centralizado
│   └── .../                            ← Logs por sesión
└── config.yaml                         ← Config del usuario
```

**RAG por carpeta:**
- Cada carpeta tiene su propio vector store
- Al enviar un mensaje, se hace RAG sobre TODOS los chats de la carpeta
- Se pueden marcar mensajes específicos como "importantes" para priorizarlos en RAG
- `🧹 Clear RAG` → elimina el índice de la carpeta, se reconstruye al próximo mensaje

### 4.3 Backend de Agentes

**Protocolos soportados:**

| Protocolo | Agentes | Cómo se conecta |
|-----------|---------|-----------------|
| **OpenAI-compatible API** | Cualquier LLM (OpenAI, Anthropic, Z.AI, Ollama, LM Studio, etc.) | HTTP POST a `/v1/chat/completions` con messages array |
| **ACP (Agent Communication Protocol)** | Claude Code, OpenCode, GitHub Copilot | Stdio-based JSON-RPC — spawn proceso y comunicar por stdin/stdout |
| **Hermes Agent API** | Hermes Agent | HTTP a gateway Hermes + WebSocket para streaming |
| **OpenClaw** | OpenClaw | SSH/HTTP a servidor OpenClaw |
| **Shell directo** | Comandos bash | Ejecución local con supervisión |

**ACP Integration (como Zed):**
```
┌─────────────┐     ACP Protocol (JSON-RPC)      ┌─────────────┐
│  hyprAgent   │ ──── stdin/stdout ──────────────▶│ Claude Code  │
│  (GUI)       │ ◀────────────────────────────────│ (proceso)    │
│              │     { "jsonrpc": "2.0",           │              │
│              │       "method": "tools/call",      │              │
│              │       "params": { "name": "bash",  │              │
│              │         "arguments": { "cmd":...}}}|              │
└─────────────┘                                   └─────────────┘
```

### 4.4 Sistema de Comandos Slash

| Comando | Descripción | Ejemplo |
|---------|-------------|---------|
| `/run` | Ejecutar comando | `/run pacman -Syu` |
| `/read` | Leer archivo | `/read ~/config/hypr/hyprland.conf` |
| `/edit` | Editar archivo | `/edit ~/.zshrc` |
| `/clear` | Limpiar RAG de la carpeta | `/clear` |
| `/agent` | Cambiar agente activo | `/agent claude-code` |
| `/mode` | Cambiar modo | `/mode yolo` |
| `/search` | Buscar en historial | `/search error 500` |
| `/export` | Exportar chat | `/export json` |
| `/memory` | Ver/editar memoria RAG | `/memory list` |
| `/help` | Todos los comandos | `/help` |

### 4.5 Waybar Integration

**Estados del botón:**

```
Estado idle:     🤖 hyprAgent    (texto normal)
Estado loading:  ⏳ ■ ■ ■       (spinner cuadrado animado con CSS)
                 ■ ■ ■
Estado response: 🤖 hyprAgent 💬 (con indicador de mensaje nuevo)
Error:           ⚠️ hyprAgent   (rojo)
```

**Módulo Waybar (JSON):**
```json
{
  "text": "🤖 hyprAgent",
  "alt": "hyprAgent",
  "class": "hypr-agent",
  "tooltip": "hyprAgent — Click to open"
}
```

**Spinner animation CSS:**
```css
@keyframes square-dot-spinner {
  0%, 100% { opacity: 0.2; transform: scale(0.8); }
  33% { opacity: 1; transform: scale(1.2); }
  66% { opacity: 0.5; transform: scale(1); }
}
/* 4 dots forming a square pattern */
```

### 4.6 Modos de Autonomía

| Modo | Confirmación | Casos de uso |
|------|-------------|-------------|
| 🔒 **Supervisado** | Pregunta antes de cada acción | Debugging, cambios críticos |
| 🔓 **YOLO** | Sin confirmación | Tareas rutinarias, scripts conocidos |
| 🛡️ **Sandbox** | Solo acciones dry-run | Exploración, aprendizaje |
| 📋 **Plan** | Muestra plan, pide aprobación | Cambios complejos multi-paso |

---

## 5. No-Alcance (MVP)

- Plugins / extensiones de terceros (post-MVP)
- Multi-usuario / colaboración en tiempo real
- Aplicación móvil
- Modelo local (solo API remota)
- Voice interface (post-MVP)

---

## 6. Criterios de Éxito

| Métrica | Target |
|---------|--------|
| Tiempo de apertura del chat | < 500ms |
| Tiempo de respuesta del agente (sin streaming) | < 2s primer token |
| Memoria RAM en idle | < 50MB |
| Memoria RAM en uso activo | < 200MB |
| RAG search time | < 100ms |
| Soportar carpetas anidadas | Ilimitado (por recursos) |
| Soportar mensajes por chat | > 10,000 sin degradación |

---

## 7. Riesgos y Mitigaciones

| Riesgo | Impacto | Mitigación |
|--------|---------|-----------|
| Dependencia de Walker/GTK4 | Cambios upstream pueden romper UI | Usar GTK4 estándar, no APIs experimentales |
| ACP protocolo inmaduro | Cambios en Claude Code/OpenCode | Implementar adapter pattern, fácil de parchar |
| RAG con archivos grandes | Lento o caro en tokens | Chunking inteligente + solo recuperar top-K |
| Seguridad en modo YOLO | El agente puede dañar el sistema | Whitelist de comandos permitidos, backup automático |
| Rendimiento del spinner | CPU usage en idle | CSS animations (GPU composited) |
