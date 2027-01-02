🌐 [English](../../en/architecture/theme-and-tokens.md) | **Português** | 🏠 [Índice](../index.md)

---

# Tema e tokens

Como o `oito2_ui_iced` transforma uma cor de destaque ou um preset nas cores de cada widget, e onde ficam os números compartilhados. Código: `crates/oito2_ui_iced/src/{tokens.rs,theme/,font.rs,density.rs}` e `crates/oito2_ui_iced_themes/src/`.

## Tokens

O `tokens.rs` entrega os design tokens do crate `oito2_ui` nos tipos do Iced; nenhum valor é escrito neste repositório:

| Módulo | Conteúdo |
|---|---|
| `tokens::radius` | Três níveis de arredondamento, `ROUND_*` (o que os widgets usam), `SLIGHTLY_ROUND_*` e `SQUARE_*`, cada um com `XS`, `S`, `M`, `L` e `FULL`; `ROUND_XS` 4 (menus, caixas de seleção), `ROUND_S` 8 (campos, linhas, abas), `ROUND_M` 16 (cards, popovers, diálogos), `ROUND_L` 32, `ROUND_FULL` (botões) |
| `tokens::spacing` | `XXS` 2, `XS` 4, `SM` 8, `MD` 12, `LG` 16, `PAGE` 20, `XL` 24, `XXL` 32, `XXXL` 48 |
| `tokens::density` | A escala de espaçamento em três densidades, `COMPACT_*`, `STANDARD_*` e `SPACIOUS_*` |
| `tokens::size` | Altura do botão 40, barra de título 40, ícones 16, 20 (grande) e 24 (toque), borda de foco 2, controle da janela 24, progresso 6, alvos mínimos 24 (ponteiro) e 48 (toque) |
| `tokens::layout` | Larguras do trilho de navegação e da barra lateral, os pontos de quebra, as larguras em que os componentes mudam de forma, as maiores larguras dos painéis sobre a página e os limites dos painéis divididos |
| `tokens::motion` | `DURATION_FAST` 100 ms, `DURATION_NORMAL` 160, `DURATION_SLOW` 240, `DURATION_EMPHASIS` 360, e as esperas de dicas, hover cards, toasts, aviso de cópia, busca por digitação e toque longo |
| `tokens::opacity` | Opacidades de hover, foco, pressionado, selecionado, desabilitado, véu e janela inativa |
| `tokens::typography` | Os 15 estilos de texto do Material (`DISPLAY_LARGE` … `LABEL_SMALL`), o peso de ênfase e a lista de fontes alternativas |
| `tokens::Accent` | Os seis destaques (azul, ciano, verde, laranja, roxo, rosa) e suas cores |
| `tokens::Neutrals`, `tokens::Status` | As superfícies neutras e as cores de status, claras e escuras |

## De uma cor de destaque aos papéis de cor

```text
cor de destaque + brilho + contraste
        │
        ▼
material-colors: SchemeTonalSpot (HCT)    ── paletas tonais a partir da semente
        │
        ▼
theme::roles: compõe os papéis do Material 3 sobre os neutros do OITO2,
              cores de chrome, semânticas e de sintaxe
        │
        ▼
contrast::ensure: ajusta cada papel de texto até a meta WCAG
              contra as superfícies em que aparece
        │
        ▼
ColorRoles  ──►  Theme
```

- `ColorRoles::base(brightness, accent, contrast)` monta os papéis dos temas base do OITO2; `ColorRoles::resolve(&Palette, contrast)` monta os papéis a partir das cores brutas de uma família (`Palette`), que é como os presets funcionam.
- `theme::SelectionColors::over(background, &roles)` dá as cores de um item selecionado ou com foco sobre qualquer fundo; `fill` e `foreground` escolhem o par de um estado. Linhas de lista e de árvore, itens de menu e destinos de navegação as usam.
- `theme::contrast` reúne os auxiliares da WCAG: `ratio`, `foreground_for`, `min_ratio`, `ensure`, e as metas `TEXT_AA` (4.5), `NON_TEXT_AA` (3.0) e `TEXT_AAA` (7.0).
- Os testes comparam cada papel dos temas base com os vetores de conformidade `schemes/base`; os vetores de contraste rodam no `oito2_ui_core`, cujas fórmulas o `theme::contrast` usa.

## O `Theme`

O `Theme` guarda os `ColorRoles` resolvidos, um nome e as preferências de aparência, atrás de um ponteiro compartilhado, para que cloná-lo seja barato.

| Construtor | Monta |
|---|---|
| `Theme::new(brightness, Accent)` | Um tema base a partir de uma das seis cores de destaque |
| `Theme::base(brightness, Color, Contrast)` | Um tema base a partir de qualquer cor de destaque e de um nível de contraste |
| `Theme::light()`, `Theme::dark()` | Os temas base com a cor de destaque padrão (azul) |
| `Theme::from_palette(name, &Palette, Contrast)` | Um tema a partir das cores brutas de uma família |
| `Theme::from_roles(name, ColorRoles)` | Um tema a partir de papéis montados à mão |

`with_appearance` (e `with_roundness`, `with_density`, `with_input_density`, `with_reduce_motion`, `with_text_scale`), `with_name`, `brightness`, `contrast`, `appearance`, `shape`, `spacing`, `roles`, `control_height`, `icon_size` e `focus_ring` o completam. O `Theme` implementa `iced::theme::Base`, então o Iced também consegue escolher sozinho um padrão claro ou escuro.

## Catálogos de estilo e classes

O `theme/` tem um submódulo por widget nativo do Iced: `button`, `checkbox`, `container`, `float`, `menu`, `pane_grid`, `pick_list`, `progress_bar`, `radio`, `rule`, `scrollable`, `slider`, `table`, `text`, `text_editor`, `text_input`, `toggler` e, atrás de features, `svg`, `qr_code` e `markdown`. Cada um implementa o `Catalog` do widget para o `Theme` com um enum `Class`:

```rust
pub enum Class<'a> {
    Filled,
    Tonal,
    Elevated,
    Outlined,
    Text,
    Danger,
    Chrome,
    Fab,
    Icon,
    Custom(StyleFn<'a, Theme>),
}
```

`impl From<StyleFn> for Class` mantém funcionando o builder `.style(|theme, status| …)` de cada widget do Iced; escolher uma classe com `.class(…)` exige a feature `advanced` do Iced, que o `oito2_ui_iced` ativa. As camadas de estado seguem o Material: `HOVER_OPACITY` 0.08, `PRESSED_OPACITY` 0.10, contêineres desativados a 0.12 e conteúdo desativado a 0.38.

## Presets

`oito2_ui_iced_themes::Preset` lista os 13 presets. Cada um tem sua paleta oficial (`palettes::catppuccin` lê o crate `catppuccin`, os outros estão escritos por extenso), transformada em `FamilyColors`, depois em uma `Palette` (`Palette::from_family`), depois em `ColorRoles` com as mesmas regras de contraste dos temas base. Os testes executam os vetores de conformidade `schemes/presets`, 13 presets × contraste padrão e alto, e comparam as 212 cores de paleta que eles listam.

## Fontes

O `font.rs` embute oito instâncias estáticas da Inter (Regular, Medium, SemiBold, Bold e seus itálicos) na família `OITO2 Inter`; o `oito2_ui_iced_syntax::font` embute quatro da JetBrains Mono (Regular, Bold e itálicos) em `OITO2 JetBrains Mono`. Instâncias estáticas são obrigatórias: a pilha de texto do Iced encontra uma face pelo peso exato, então os outros pesos de uma fonte variável caem para uma fonte do sistema. Os nomes de família próprios impedem que uma cópia da Inter instalada no sistema as substitua. As fontes estão sob a SIL Open Font License (`assets/fonts/OFL.txt`).

## Aparência

`appearance::set(Appearance)` guarda o arredondamento, a densidade, os tamanhos de ponteiro ou de toque, o movimento reduzido e a escala de texto em uma thread-local; os widgets leem `appearance::shape()`, `appearance::spacing()`, `density::control_height()` e os estilos de texto escalados enquanto fazem o layout, e os catálogos de estilo leem os mesmos valores do tema. O app a chama no início do `view`, com a aparência do seu tema, para que layout e estilo concordem.
