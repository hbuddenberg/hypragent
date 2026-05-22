# HyprAgent POC v2 — Propuesta de Mejora

> Basado en la revisión del POC v5 + feedback del usuario + PRD/TRD/PLAN

---

## 1. Problemas Detectados en el POC Actual

### 1.1 Layout & Sidebar
- **Sidebar 220px demasiado estrecho** → el texto se trunca, los botones se amontonan
- **No hay persistencia del resize** → cada reinicio vuelve a 220px
- **No hay límite máximo** → el usuario puede arrastrar el sidebar hasta cubrir toda la ventana
- **Botón toggle (☰) existe pero no funciona visualmente** → no colapsa/expande el sidebar

### 1.2 Colores & Estética Terminal
- **Colores demasiado "GitHub Dark"** → `#0d1117`, `#58a6ff`, `#7ee787` son colores de GitHub, no de terminal
- **Debería parecer una terminal real** → fondo negro puro, texto verde/blanco/ámbar, bordes sutiles
- **JetBrains Mono Nerd Font** está declarado en CSS pero los tamaños son inconsistentes (9px-16px)
- **Message bubbles** parecen un chat app, no una terminal → border-radius 10px es demasiado redondeado

### 1.3 Git & Contexto
- **Git branch hardcodeado en mock data** → debería detectarse del filesystem
- **Pregunta abierta:** ¿La carpeta de contexto = carpeta del proyecto con git? ¿O son independientes?
- **No hay detección automática de git** al navegar carpetas

### 1.4 Funcionalidades Faltantes (Fase 0+)
- **No hay MCP** → Model Context Protocol no está en el TRD pero es esencial
- **No hay file upload** → botón 📎, drag & drop, file picker
- **No hay Markdown rendering** → los mensajes son texto plano
- **No hay syntax highlighting** → código aparece como texto
- **No hay streaming** → respuestas mock instantáneas

---

## 2. Propuesta de Arquitectura: Git & Contexto

### 2.1 Recomendación: Carpetas de Contexto = Working Directories

```
~/.local/share/hyprAgent/
├── folders/
│   ├── dev-project/               ← Carpeta de contexto
│   │   ├── metadata.json          ← nombre, icono, descripción
│   │   ├── workdir                ← SYMLINK o PATH al proyecto real
│   │   │                          ← Si workdir tiene .git → detectar branch
│   │   ├── chats/
│   │   │   ├── fix-api/
│   │   │   │   ├── metadata.json
│   │   │   │   └── messages.jsonl
│   │   │   └── refactor/
│   │   │       └── ...
│   │   └── rag/
│   │       └── index/
│   ├── system-config/
│   │   ├── metadata.json
│   │   ├── workdir → ~/.config    ← puede apuntar a cualquier dir
│   │   └── chats/
│   └── research/
│       ├── metadata.json
│       ├── workdir → ~/Documents/research
│       └── chats/
```

**Regla simple:**
- Cada "folder" en hyprAgent tiene un `workdir` (directorio de trabajo)
- Si el `workdir` contiene `.git/` → mostrar branch en sidebar + status bar
- Si NO tiene git → no mostrar branch, pero seguir funcionando normal
- El agente tiene contexto implícito del workdir: puede leer/escribir archivos ahí

**Detección de git:**
```rust
impl Folder {
    pub fn detect_git_branch(&self) -> Option<String> {
        let workdir = Path::new(&self.workdir);
        let git_dir = workdir.join(".git");
        if !git_dir.exists() { return None; }
        
        // Leer HEAD: "ref: refs/heads/feature/api-fix"
        let head = std::fs::read_to_string(git_dir.join("HEAD")).ok()?;
        head.strip_prefix("ref: refs/heads/")
            .map(|s| s.trim().to_string())
    }
}
```

### 2.2 Flujo al Crear Carpeta

1. Usuario clickea "📁+ New Folder"
2. Diálogo pregunta:
   - Nombre de la carpeta
   - Directorio de trabajo (file picker o path manual)
3. Al guardar → detectar git automáticamente
4. Si el dir ya tiene chats de hyprAgent → migrar

---

## 3. Propuesta: MCP (Model Context Protocol)

### 3.1 ¿Qué es MCP y por qué?

MCP es un protocolo estándar para que LLMs se conecten a herramientas externas (tool servers).
Ejemplos: filesystem, git, browser, databases, APIs. Claude Code, Cursor, Windsurf lo usan.

**hyprAgent debería ser un MCP client** — capaz de descubrir y usar tool servers.

### 3.2 Arquitectura Propuesta

```
┌─────────────────────────────────────────────┐
│              hyprAgent GUI                   │
│                                             │
│  ┌─────────┐  ┌──────────────────────┐     │
│  │ Sidebar  │  │  Chat View           │     │
│  │ Folders  │  │  Messages            │     │
│  │ Agents   │  │  + MCP Tool Calls    │     │
│  │ MCP Srvs │  │  + Tool Results      │     │
│  └─────────┘  └──────────────────────┘     │
│                                             │
│  ┌──────────────────────────────────────┐   │
│  │  MCP Client Manager                 │   │
│  │  ├── filesystem (built-in)           │   │
│  │  ├── git (built-in)                  │   │
│  │  ├── browser-puppeteer (external)    │   │
│  │  └── custom-user-server (config)     │   │
│  └──────────────────────────────────────┘   │
└─────────────────────────────────────────────┘
```

### 3.3 Fases MCP

| Fase | Qué | Cuándo |
|------|-----|--------|
| **F0** | Interfaz en sidebar para listar MCP servers (mock) | Ahora |
| **F1** | MCP client real: conectar a stdio/HTTP servers | Post-POC |
| **F2** | Tool discovery + ejecución + resultados en chat | Alpha |
| **F3** | MCP servers embebidos (filesystem, git built-in) | Beta |

### 3.4 UI MCP en Sidebar

```
╔══════════════════════╗
║  HYPRAGENT           ║
╠══════════════════════╣
║  ▾ Dev               ║  ← folder con git branch
║    ╟ feature/api-fix  ║  ← git branch en verde
║    ╠ Fix API bug      ║  ← chat activo
║    ╚ Refactor database║
║  ▸ System            ║
║  ▸ Research          ║
╟──────────────────────╢
║  AGENTS              ║
║  ● openai            ║
║  ● claude-code       ║
║  ● opencode          ║
╟──────────────────────╢
║  MCP SERVERS         ║  ← NUEVO
║  ● filesystem  ✓     ║  ← conectado
║  ● git         ✓     ║  ← conectado
║  ○ browser     ✗     ║  ← desconectado
║  + Add server        ║
╚══════════════════════╝
```

---

## 4. Propuesta: Estética Terminal Real

### 4.1 Paleta de Colores — "True Terminal"

| Elemento | Actual (GitHub Dark) | Propuesto (Terminal) |
|----------|---------------------|---------------------|
| **Fondo principal** | `#0d1117` (azul oscuro) | `#0a0a0a` (negro puro) |
| **Fondo sidebar** | `#0d1117` | `#0c0c0c` |
| **Texto primario** | `#c9d1d9` | `#d4d4d4` (blanco sucio) |
| **Texto secundario** | `#8b949e` | `#808080` (gris) |
| **Texto terciario** | `#484f58` | `#5a5a5a` |
| **User messages** | `#1f2937` + border | `#1a1a1a` + `│` left border `#4ec9b0` |
| **Agent messages** | fondo oscuro | `#111111` + `│` left border `#569cd6` |
| **System messages** | italic gray | `#5a5a5a` italic |
| **Accent/border** | `#58a6ff` (azul GitHub) | `#569cd6` (VS Code blue) |
| **Agent accent** | `#7ee787` (verde GitHub) | `#4ec9b0` (teal terminal) |
| **Error** | `#f85149` | `#f44747` |
| **Warning/tokens** | `#d29922` | `#dcdcaa` (ámbar) |
| **Input bg** | `#161b22` | `#141414` |
| **Input border** | `#30363d` | `#333333` |
| **Input focus** | `#58a6ff` glow | `#569cd6` glow |
| **Bordes/separator** | `#21262d` | `#262626` |

### 4.2 Tipografía — JetBrains Mono Nerd Font

```
Tamaños consistentes:
- Status bar:    10px  (info de sistema)
- Metadata:      11px  (timestamps, tokens)
- Body text:     13px  (mensajes, sidebar items)
- Headers:       14px  (títulos, secciones)
- Logo/title:    15px  (HYPRAGENT logo)

Font-family fallback:
"JetBrainsMono Nerd Font Propo", "JetBrainsMono Nerd Font",
"JetBrains Mono", "FiraCode Nerd Font", monospace
```

**NOTA:** Usar "Propo" (proporcional) para mejor legibilidad en UI. Solo "Mono" para bloques de código.

### 4.3 Messages — Terminal Style (no Chat App)

**ACTUAL (chat bubbles con border-radius):**
```
╭────────────────────────╮
│ You                     │
│ El endpoint retorna 500 │
│              17:15 24tok│
╰────────────────────────╯
```

**PROPUESTO (terminal lines):**
```
┌─ You ───────────── 17:15 ──────────────┐
│ El endpoint /api/users retorna 500      │
│                                         │
│ 24 tokens                               │
└─────────────────────────────────────────┘

┌─ Agent (openai/gpt-4o) ──── 17:15 ─────┐
│ Vamos a debuggear. Necesito revisar los │
│ logs del servidor para identificar la   │
│ causa del error 500.                    │
│                                         │
│ 87 tokens                               │
└─────────────────────────────────────────┘
```

O más minimalista (comoTerminal real):
```
 > El endpoint /api/users retorna 500
   24 tokens · 17:15

 < Vamos a debuggear. Necesito revisar los
   logs del servidor para identificar la
   causa del error 500.
   87 tokens · 17:15 · openai/gpt-4o
```

### 4.4 Border Radius & Shapes

| Elemento | Actual | Propuesto |
|----------|--------|-----------|
| Window border | `12px` | `8px` (sutil, no redondo) |
| Message bubbles | `10px` | `4px` (casi cuadrado) |
| Buttons | `6px` | `4px` |
| Input field | `8px` | `4px` |
| Sidebar rows | `6px` | `3px` |

---

## 5. Propuesta: Sidebar Mejorado

### 5.1 Dimensiones

| Parámetro | Valor | Regla |
|-----------|-------|-------|
| **Min width** | `280px` | Visible: nombre folder + git branch + chat title |
| **Default width** | `300px` | ~1/3 de ventana de 900px |
| **Max width** | `50%` de ventana | Dinámico: `paned.position = window.width / 2` |
| **Persistencia** | Guardar en config | `sidebar_width: 300` en `~/.config/hyprAgent/config.yaml` |

### 5.2 Implementación Resize con Límite

```rust
// En build_overlay():
paned.connect_notify(|paned, pspec| {
    if pspec.name() == "position" {
        let window_width = paned.width();
        let max_pos = window_width / 2;
        let current = paned.position();
        if current > max_pos {
            paned.set_position(max_pos);
        }
    }
});
```

Para persistencia, guardar al cerrar:
```rust
// Al destruir ventana:
let position = paned.position();
config.sidebar_width = position;
config.save();
```

### 5.3 Toggle Sidebar

```rust
fn toggle_sidebar(paned: &gtk::Paned, data: &mut AppData) {
    if data.sidebar_visible {
        // Colapsar: guardar posición y poner a 0
        data.sidebar_collapsed_pos = paned.position();
        paned.set_position(0);
        data.sidebar_visible = false;
    } else {
        // Expandir: restaurar posición guardada
        let pos = data.sidebar_collapsed_pos
            .max(280)  // min width
            .min(paned.width() / 2);  // max width
        paned.set_position(pos);
        data.sidebar_visible = true;
    }
}
```

---

## 6. Propuesta: File Upload (Fase 1)

### 6.1 UI en Input Bar

```
┌─────────────────────────────────────────────┐
│ 📎  │ Type a message or /help...    │ Send │
└─────────────────────────────────────────────┘
```

- Botón 📎 → `gtk::FileChooserDialog` nativo
- Multi-selección habilitada
- Preview de archivos adjuntos entre input y messages:

```
┌─────────────────────────────────────────────┐
│ 📄 Cargo.toml (3KB)  🖼 screenshot.png (2MB)│
│                                        ✕ all │
└─────────────────────────────────────────────┘
```

### 6.2 Implementación

```rust
// Agregar a input_bar.rs
let attach_btn = gtk::Button::with_label("\u{f0c6}"); // NF glyph
attach_btn.set_css_classes(&["attach-button"]);

attach_btn.connect_clicked(move |_| {
    let dialog = gtk::FileChooserDialog::new(
        Some("Attach files"),
        None::<&gtk::Window>,
        gtk::FileChooser::Action::Open,
        &[("Cancel", gtk::ResponseType::Cancel), ("Add", gtk::ResponseType::Accept)],
    );
    dialog.set_select_multiple(true);
    // Filter por tipo...
    dialog.show();
});
```

---

## 7. Resumen de Tareas Propuestas

### Prioridad Inmediata (este sprint)

| # | Tarea | Archivos | Impacto |
|---|-------|----------|---------|
| 1 | **Sidebar width: min 280, max 50%, persistencia** | `mod.rs`, `app_data.rs` | Layout |
| 2 | **Toggle sidebar funcional (collapse/expand)** | `mod.rs`, `sidebar.rs` | UX |
| 3 | **Paleta terminal: colores, border-radius** | `mod.rs` CSS | Estética |
| 4 | **Font consistente: JBM NF Propo, tamaños normalizados** | `mod.rs` CSS | Estética |
| 5 | **Messages estilo terminal (no chat bubbles)** | `chat_view.rs` CSS | Estética |
| 6 | **Git branch: detección real del filesystem** | `app_data.rs` nuevo método | Funcionalidad |

### Prioridad Fase 0+ (siguiente sprint)

| # | Tarea | Descripción |
|---|-------|-------------|
| 7 | **MCP servers section en sidebar** | Sección mock con lista de servidores |
| 8 | **File upload: botón 📎 + file picker** | `gtk::FileChooserDialog` |
| 9 | **Attachment preview** | Mini-bar entre input y messages |
| 10 | **Markdown rendering** | `gtk::Label::set_markup()` o sourceview |
| 11 | **Syntax highlighting código** | `gtksourceview` crate |

---

## 8. Wireframe Final Propuesto

```
╔══════════════════════════════════════════════════════════════╗
║  ☰  HYPRAGENT                                  + 📁  + 💬  ║
╠════════════════════════╤═════════════════════════════════════╣
║                        │  Fix API bug · 2 msgs · 111 tok   ║
║  ▾ Dev  feature/api-fix│───────────────────────────────────║
║    ╟ Fix API bug    ←  │                                   ║
║    ╟ Refactor database │ > El endpoint /api/users retorna   ║
║    ╚ Deploy script      │   500                             ║
║  ▸ System              │   24 tokens · 17:15                ║
║  ▸ Research  main      │                                   ║
║────────────────────────│ < Vamos a debuggear. Necesito     ║
║  AGENTS                │   revisar los logs del servidor    ║
║  ● openai              │   para identificar la causa del    ║
║  ● claude-code         │   error 500.                      ║
║  ● opencode            │   87 tokens · 17:15 · openai      ║
║────────────────────────│                                   ║
║  MCP SERVERS           │───────────────────────────────────║
║  ● filesystem    ✓     │ 📄 Cargo.toml · 🖼 screen.png  ✕  ║
║  ● git           ✓     │───────────────────────────────────║
║  ○ browser       ✗     │ 📎 │ > Type a message...   │Send│ ║
║  + Add server          │───────────────────────────────────║
║                        │ Dev · feature/api-fix · openai ·  ║
║                        │ gpt-4o · 111 tok                  ║
╚════════════════════════╧═════════════════════════════════════╝
```
