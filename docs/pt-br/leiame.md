<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../img/github-header-dark.svg">
  <img alt="OITO2 UI for Iced, da OITO2 Labs — temas, componentes e chrome da janela para apps Iced" src="../img/github-header-light.svg" width="100%">
</picture>

# OITO2 UI for Iced

O SDK Rust do [OITO2 UI](https://github.com/oito2/oito2_ui) para apps desktop nativos feitos com [Iced](https://iced.rs) 0.14, com o Linux em primeiro lugar: um tema para cada widget do Iced, 104 componentes com uso completo pelo teclado, 13 presets de cor, contraste verificado pela WCAG e chrome da janela em seis estilos.

[![CI](https://github.com/oito2/oito2_ui_iced/actions/workflows/ci.yml/badge.svg)](https://github.com/oito2/oito2_ui_iced/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/oito2_ui_iced?label=crates.io)](https://crates.io/crates/oito2_ui_iced)
[![Rust](https://img.shields.io/badge/rust-1.97%2B-orange?logo=rust)](https://www.rust-lang.org)
[![Iced](https://img.shields.io/badge/iced-0.14-3645FF)](https://iced.rs)
[![Plataforma](https://img.shields.io/badge/plataforma-Linux-informational?logo=linux)](getting-started/installation.md)
[![Licença](https://img.shields.io/github/license/oito2/oito2_ui_iced?label=licen%C3%A7a)](../../LICENSE)

🌐 **Idioma:** [English](../../README.md) · Português

## Índice

- [Visão geral](#visão-geral)
- [Pré-requisitos e instalação rápida](#pré-requisitos-e-instalação-rápida)
- [Atualização e manutenção](#atualização-e-manutenção)
- [Documentação](#documentação)
- [Licença](#licença)

## Visão geral

O [OITO2 UI](https://github.com/oito2/oito2_ui) é o design system dos apps OITO2: ele define os tokens, os textos e o comportamento, e um SDK o implementa para cada tecnologia — Flutter ([oito2_ui_flutter](https://github.com/oito2/oito2_ui_flutter)), Svelte com Tauri v2 ([oito2_ui_svelte](https://github.com/oito2/oito2_ui_svelte)) e Iced, neste repositório. O OITO2 UI for Iced é para apps desktop em Rust puro, sem webview.

Ele implementa a versão 0.10 da [especificação do OITO2 UI](https://github.com/oito2/oito2_ui/tree/main/spec) e passa nos vetores de conformidade dela, que os testes executam a cada mudança. Até a 1.0.0, a versão menor dos crates é a versão menor da especificação. A versão atual, `0.10.0-alpha.1`, é um pré-lançamento: a API ainda pode mudar antes da `0.10.0`.

O que ele oferece:

- **Um tema para cada widget do Iced** — `oito2_ui_iced::Theme` implementa o catálogo de estilos de todos os widgets nativos do Iced, com os papéis de cor do Material 3, as superfícies da janela, as cores de status e as cores de sintaxe do OITO2 UI, claro e escuro, seis cores de destaque, contraste padrão e alto.
- **104 componentes no crate principal** — botões, alternadores, campos, seletores, menus com submenus, popovers, diálogos, painéis, toasts, abas, barra lateral, trilho de navegação, barra de menus, barra de status, paleta de comandos, mestre-detalhe, caixa de lista, árvore, carrossel, tour, painel flutuante e mais; todos os interativos têm foco de teclado, navegação com Tab e anel de foco.
- **Chrome da janela** — barra de título, barra de cabeçalho e controles da janela nos estilos GNOME, Breeze, Xfwm, COSMIC, Windows e macOS, e alças de redimensionamento. Cada janela é decorada pelo app ou pelo sistema, conforme o desktop ou a escolha do app.
- **Layout de moldura e ilhas** — barra de título, barra lateral e barra de status na moldura, conteúdo em ilhas, até em janelas estreitas e telas de toque.
- **Configurações do sistema** — cor de destaque, preferência por claro ou escuro, alto contraste, movimento reduzido, escala do texto, estilo dos controles da janela e layout dos botões, lidos do desktop e acompanhados enquanto o app roda.
- **Preferências de aparência** — arredondamento, densidade, tamanho do texto, movimento, tema e cor de destaque, com um painel de configurações pronto e gravadas em JSON.
- **Inglês e português do Brasil** — todos os textos que os widgets mostram, datas, números e tamanhos.
- **Presets** — Everforest, Rosé Pine, Nord, Dracula e Alucard, e Catppuccin, 13 no total.
- **Crates satélites** — realce de sintaxe com blocos de código, QR codes, um painel de assinatura, um recortador de imagens, um menu de navegação, e envio de arquivos, área de soltar e download.
- **Ainda sem suporte a tecnologias assistivas** — o Iced 0.14 não tem árvore de acessibilidade (não há AccessKit no upstream), então leitores de tela não conseguem ler os widgets. Todo controle pode ser usado pelo teclado.

O OITO2 UI for Iced é licenciado sob a GPL-3.0-or-later: um app que o usa precisa ser distribuído sob uma licença compatível.

<!-- TODO: capturar uma imagem da janela principal do showcase
![O showcase do OITO2 UI for Iced](../img/showcase.png)
-->

### Crates

| Crate | Conteúdo |
|---|---|
| [`oito2_ui_iced`](../../crates/oito2_ui_iced) | Tema, tokens, fontes, ícones, foco, overlay, widgets, chrome da janela, animação, coleções, formatos, atalhos, preferências e strings |
| [`oito2_ui_iced_settings`](../../crates/oito2_ui_iced_settings) | Configurações do desktop como uma subscription do Iced, e o tema que as acompanha |
| [`oito2_ui_iced_themes`](../../crates/oito2_ui_iced_themes) | Os 13 presets de cor |
| [`oito2_ui_iced_syntax`](../../crates/oito2_ui_iced_syntax) | Realce de sintaxe, o bloco de código e a fonte JetBrains Mono |
| [`oito2_ui_iced_extras`](../../crates/oito2_ui_iced_extras) | QR code, painel de assinatura, recortador de imagens e menu de navegação |
| [`oito2_ui_iced_files`](../../crates/oito2_ui_iced_files) | Área de soltar, envio de arquivos, seletor de arquivos e download |

## Pré-requisitos e instalação rápida

### Sistemas suportados

| SO | Status | Versão mínima / distribuições | Dependências de execução |
|---|---|---|---|
| Linux | Suportado (principal) | X11 ou Wayland; compilado e testado no Ubuntu (`ubuntu-latest` do GitHub) | `libxkbcommon`, GLib, um driver Vulkan ou OpenGL (ou o renderizador por software) |
| Windows | Melhor esforço | Compila e passa nos testes na CI (`windows-latest`); sem promessa de integração nativa | — |
| macOS | Melhor esforço | Compila e passa nos testes na CI (`macos-latest`); sem promessa de integração nativa | — |

O projeto é distribuído como crates para o crates.io; o showcase é compilado a partir do código-fonte. Não há instaladores nem binários.

### Requisitos

- [rustup](https://rustup.rs): o repositório fixa o Rust **1.99.0** em `rust-toolchain.toml`, que o rustup instala no primeiro uso. Os crates compilam com o Rust **1.97** ou mais recente.
- No Linux, os arquivos de desenvolvimento da `libxkbcommon` e da GLib:

  ```bash
  # Debian / Ubuntu
  sudo apt install libxkbcommon-dev libglib2.0-dev
  # Fedora
  sudo dnf install libxkbcommon-devel glib2-devel
  ```

O [guia de instalação](getting-started/installation.md) cobre todos os sistemas e o [início rápido](getting-started/quickstart.md) monta um primeiro app.

### Experimente o showcase

```bash
git clone https://github.com/oito2/oito2_ui_iced.git
cd oito2_ui_iced
cargo run -p oito2_ui_iced_showcase
```

Defina `ICED_BACKEND=tiny-skia` para forçar o renderizador por software.

### Adicione os crates a um app

> **Ainda fora do crates.io.** Até a saída do primeiro pré-lançamento, troque cada versão abaixo por `{ git = "https://github.com/oito2/oito2_ui_iced" }`.

Adicione o Iced e os crates de que você precisa. Um pré-lançamento é fixado na versão exata:

```toml
[dependencies]
iced = "0.14"
oito2_ui_iced = "=0.10.0-alpha.1"
# Crates opcionais, conforme a necessidade:
oito2_ui_iced_settings = "=0.10.0-alpha.1"
oito2_ui_iced_themes = "=0.10.0-alpha.1"
```

Registre as fontes embutidas, use o tema OITO2 e envolva a view na navegação de foco:

```rust
use iced::Element;
use oito2_ui_iced::{Theme, focus, font};
use oito2_ui_iced::widget::button;

fn main() -> iced::Result {
    font::INTER_FONTS
        .into_iter()
        .fold(iced::application(App::default, App::update, App::view), |app, bytes| {
            app.font(bytes)
        })
        .default_font(font::INTER)
        .theme(|_: &App| Theme::light())
        .run()
}

#[derive(Default)]
struct App {
    count: u32,
}

#[derive(Debug, Clone)]
enum Message {
    Increment,
}

impl App {
    fn update(&mut self, message: Message) {
        match message {
            Message::Increment => self.count += 1,
        }
    }

    fn view(&self) -> Element<'_, Message, Theme> {
        focus::navigation(
            button::filled(format!("Clicked {} times", self.count)).on_press(Message::Increment),
        )
        .into()
    }
}
```

## Atualização e manutenção

- **Um app** passa para uma versão nova mudando-a no `Cargo.toml`, a mesma para todos os crates `oito2_ui_iced*`: eles são lançados juntos. Leia antes o changelog; até a 1.0.0, uma versão menor pode quebrar a compatibilidade.
- **O showcase** compilado a partir de um clone é atualizado com `git pull` seguido de `cargo run -p oito2_ui_iced_showcase`.

O [changelog](../../CHANGELOG.md) resume cada lançamento e aponta para o changelog de cada crate.

## Documentação

- [Índice da documentação](index.md) — tudo o que está abaixo, e mais.
- [Instalação](getting-started/installation.md) e [Início rápido](getting-started/quickstart.md).
- [Por que o OITO2 UI for Iced](concepts/why-oito2_ui_iced.md) — incluindo quando escolher outro SDK.
- [Visão geral da arquitetura](concepts/architecture.md).
- [Guias](index.md#-guias) — temas, layout e densidade, localização, arquivos e integração com o desktop.
- [Crates e features](reference/crates-and-features.md) e a API completa no [docs.rs](https://docs.rs/oito2_ui_iced).
- [Componentes](reference/components.md) — todas as páginas do showcase e o módulo Rust por trás de cada uma.
- [Como contribuir](contribuindo.md), [Código de Conduta](codigo-de-conduta.md) e [Política de Segurança](seguranca.md).

## Licença

Código: GPL-3.0 — veja [LICENSE](../../LICENSE). Documentação: CC BY-SA 4.0 — veja [LICENSE-DOCS](../../LICENSE-DOCS).
