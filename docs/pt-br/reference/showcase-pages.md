🌐 [English](../../en/reference/showcase-pages.md) | **Português** | 🏠 [Índice](../index.md)

---

# Páginas do showcase

O showcase (`apps/showcase`, pacote `oito2_ui_iced_showcase`) lista suas páginas em `apps/showcase/src/catalog.rs`, em sete grupos, na ordem da barra lateral. Cada página é um módulo de `apps/showcase/src/pages/` com o mesmo nome do seu identificador, que a paleta de comandos também usa (`Go to <page>`).

```bash
cargo run -p oito2_ui_iced_showcase
```

## Visão geral

| Página | Identificador | Conteúdo |
|---|---|---|
| Getting Started | `getting_started` | Como configurar um app (`apps/showcase/assets/docs/getting_started.md`) |
| Changelog | `changelog` | O `CHANGELOG.md` de cada crate publicado |
| About | `about` | O projeto (`apps/showcase/assets/docs/about.md`) |

## Guias

Os padrões que todos os componentes compartilham, a partir de `apps/showcase/assets/docs/guides/`.

| Página | Identificador |
|---|---|
| Styling | `styling` |
| App Skeleton | `app_skeleton` |
| Composition | `composition` |
| Component State | `component_state` |
| Animations | `animations` |
| Forms | `forms` |
| Refs | `refs` |

## Componentes, Extras e Arquivos

106 páginas de componentes do `oito2_ui_iced`, quatro do `oito2_ui_iced_extras` e duas do `oito2_ui_iced_files`. [Componentes](./components.md) lista todas com seus módulos Rust.

## Utilitários

| Página | Identificador | Módulo Rust |
|---|---|---|
| Collections | `collections` | `oito2_ui_iced::collections` |
| Commands | `commands` | `oito2_ui_iced::shortcuts`, `oito2_ui_iced::widget::command_palette` |
| Format | `format` | `oito2_ui_iced::format` |
| FreedesktopIcons | `freedesktop_icons` | `oito2_ui_iced::icon::Freedesktop` |

## Tema

| Página | Identificador | Módulo Rust |
|---|---|---|
| Material theme | `material_theme` | `oito2_ui_iced::theme`, `oito2_ui_iced::tokens` |
| Foundation | `foundation` | `oito2_ui_iced::foundation` (reexport de `oito2_ui_core`) |

## Recursos de toda a janela

| Recurso | Como abrir |
|---|---|
| Busca da barra lateral | Ctrl+F (Command+F no macOS), ou o campo no topo da barra lateral, que filtra as páginas pelo título |
| Menus | Pages, View e Help na barra de título; com menos de 600 pixels de espaço, um só botão de menu |
| Gaveta | Em uma janela com menos de 620 pixels e com tamanhos de toque, o botão da barra de título abre a barra lateral como gaveta |
| Estilo claro, escuro ou do sistema | Ctrl+Shift+L, ou o primeiro botão no fim da barra de título |
| Código de uma página | O botão no fim do cabeçalho da página |
| Paleta de comandos | Ctrl+K (Command+K no macOS) |
| Diálogo de configurações | Ctrl+, (Command+, no macOS), o item Settings da barra lateral ou o menu Pages: o painel de aparência, tema de cores (preset), entrada, movimento, tamanho do texto, idioma e desktop simulado |
| Renderizador por software | Inicie com `ICED_BACKEND=tiny-skia` |
