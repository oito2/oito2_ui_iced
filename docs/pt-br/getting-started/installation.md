🌐 [English](../../en/getting-started/installation.md) | **Português** | 🏠 [Índice](../index.md)

---

# Instalação

O OITO2 UI for Iced é um conjunto de crates Rust, não um aplicativo: "instalá-lo" significa adicionar os crates a um app. O repositório também contém um app showcase, que você compila a partir do código. O projeto não produz binários, instaladores nem pacotes. A versão atual é a `0.10.0-alpha.1`, um pré-lançamento.

## Plataformas suportadas

| SO | Status | Observações |
|---|---|---|
| Linux | Suportado (principal) | X11 e Wayland; todo ambiente desktop. Compilado e testado na CI no Ubuntu. |
| Windows | Melhor esforço | Compilado e testado na CI no `windows-latest`; chrome da janela no estilo Windows; sem promessa de integração nativa. |
| macOS | Melhor esforço | Compilado e testado na CI no `macos-latest`; chrome da janela no estilo macOS, sem os semáforos nativos; sem promessa de integração nativa. |

Instale primeiro os [pré-requisitos](./prerequisites.md) do seu sistema.

## Adicionar os crates a um app

> **Ainda fora do crates.io.** Até a saída do primeiro pré-lançamento, troque cada versão `oito2_ui_iced*` abaixo por `{ git = "https://github.com/oito2/oito2_ui_iced" }`.

Adicione os crates de que você precisa a partir do [crates.io](https://crates.io/crates/oito2_ui_iced), junto com o Iced 0.14:

```toml
[dependencies]
iced = "0.14"
oito2_ui_iced = "=0.10.0-alpha.1"

# Crates opcionais, conforme a necessidade:
oito2_ui_iced_settings = "=0.10.0-alpha.1"
oito2_ui_iced_themes = "=0.10.0-alpha.1"
oito2_ui_iced_syntax = "=0.10.0-alpha.1"
oito2_ui_iced_extras = "=0.10.0-alpha.1"
oito2_ui_iced_files = "=0.10.0-alpha.1"
```

Um pré-lançamento é fixado na versão exata com `=`, e todos os crates `oito2_ui_iced*` usam a mesma versão, porque são lançados juntos. Para experimentar uma mudança ainda sem lançamento, use o repositório Git em todas as entradas, `{ git = "https://github.com/oito2/oito2_ui_iced" }`; o Cargo registra o commit no `Cargo.lock`.

| Crate | Adicione para |
|---|---|
| `oito2_ui_iced` | O tema, os tokens, as fontes, os ícones, o foco, o overlay, todos os widgets principais e o chrome da janela |
| `oito2_ui_iced_settings` | Acompanhar a cor de destaque do desktop, a preferência por claro ou escuro, o alto contraste e os botões da janela |
| `oito2_ui_iced_themes` | Os 13 presets de cor |
| `oito2_ui_iced_syntax` | Blocos de código e um realçador para o editor de texto do Iced |
| `oito2_ui_iced_extras` | QR code, painel de assinatura, recortador de imagens e menu de navegação |
| `oito2_ui_iced_files` | Área de soltar, envio de arquivos, seletor de arquivos e download |

### Renderizadores e features

O `oito2_ui_iced` depende do Iced sem as features padrão dele, então o app escolhe os renderizadores. `iced = "0.14"` com as features padrão habilita tanto o renderizador `wgpu` quanto o fallback por software `tiny-skia`. O crate principal tem estas features próprias:

| Feature | Padrão | Habilita |
|---|---|---|
| `svg` | Sim | O catálogo de estilos de SVG e os glifos de ícones Lucide, usados por muitos widgets |
| `image` | Não | Fotos em avatares |
| `qr_code` | Não | O catálogo de estilos do widget de QR code do Iced |
| `markdown` | Não | O catálogo de estilos do widget de Markdown do Iced |

Veja [Crates e features](../reference/crates-and-features.md) para todos os crates.

## Linux

1. Instale os pacotes de compilação dos [pré-requisitos](./prerequisites.md#linux) (`libxkbcommon-dev` e `libglib2.0-dev` no Debian e no Ubuntu).
2. Adicione os crates como acima e compile o app com `cargo build`.

Os mesmos passos compilam o showcase:

```bash
git clone https://github.com/oito2/oito2_ui_iced.git
cd oito2_ui_iced
cargo run -p oito2_ui_iced_showcase
```

Para uma compilação otimizada, rode `cargo build --release -p oito2_ui_iced_showcase`; o binário é `target/release/oito2_ui_iced_showcase`. Defina `ICED_BACKEND=tiny-skia` para forçar o renderizador por software.

## Windows

Melhor esforço: os passos são os mesmos do Linux, sem pacotes de sistema. No PowerShell:

```powershell
git clone https://github.com/oito2/oito2_ui_iced.git
cd oito2_ui_iced
cargo run -p oito2_ui_iced_showcase
```

O binário de release é `target\release\oito2_ui_iced_showcase.exe`.

## macOS

Melhor esforço: os passos são os mesmos do Linux, sem pacotes de sistema:

```bash
git clone https://github.com/oito2/oito2_ui_iced.git
cd oito2_ui_iced
cargo run -p oito2_ui_iced_showcase
```

## O que a instalação deixa no sistema

Nada fora dos lugares que o Cargo sempre usa: o clone, o diretório de compilação `target/` dele e as dependências baixadas no cache do Cargo (`~/.cargo/registry` e `~/.cargo/git`). O showcase não instala entrada de desktop, ícone nem serviço, e não grava arquivos de configuração nem de dados.

Para remover o showcase, apague o clone. Para remover os crates de um app, apague as linhas deles do `Cargo.toml` do app; as fontes baixadas ficam no cache do Cargo, compartilhado por todos os projetos.
