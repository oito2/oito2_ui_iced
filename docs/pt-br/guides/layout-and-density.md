🌐 [English](../../en/guides/layout-and-density.md) | **Português** | 🏠 [Índice](../index.md)

---

# Layout e densidade

Como dimensionar e espaçar um app para que ele se alinhe aos widgets do OITO2, com ponteiro ou em tela de toque, numa janela larga ou estreita.

## Preferências de aparência

Cinco preferências mudam a forma e o tamanho de todos os widgets. O Iced faz o layout dos widgets sem o tema, então elas ficam em `oito2_ui_iced::appearance`, e o app as define no início de cada `view` a partir das que o seu tema carrega:

```rust
use oito2_ui_iced::appearance;

fn view(&self) -> Element<'_, Message, Theme> {
    appearance::set(self.theme().appearance());
    // monta a view
}
```

| Preferência | Valores | O que muda |
|---|---|---|
| `roundness` | `Round`, `SlightlyRound`, `Square` | Os raios dos cantos de todos os widgets |
| `density` | `Compact`, `Standard`, `Spacious` | O espaço dentro dos widgets e entre eles |
| `input_density` | `Pointer`, `Touch` | O tamanho dos ícones e dos alvos; o toque sempre usa o espaçamento padrão |
| `reduce_motion` | `true`, `false` | Com `true`, todo widget mostra o estado final de imediato |
| `text_scale` | 1 para o tamanho normal | Os textos, e os controles e barras de título que os contêm |

O `oito2_ui_iced_settings::theme` as obtém do sistema. Para deixar o usuário escolher, defina-as no tema: `with_roundness`, `with_density`, `with_input_density`, `with_reduce_motion`, `with_text_scale`, ou `with_appearance` para as cinco.

Nas suas próprias views, `appearance::spacing()` dá a escala de espaçamento da densidade (de `xs` a `xxxl`) e `appearance::shape()`, os raios do arredondamento (`xs`, `s`, `m`, `l` e `full`). O `styled_text` segue a escala de texto; um `text` puro do Iced não segue, então dê a ele `typography::BODY_LARGE.scaled_size()` ou outro estilo escalado.

| Função | Retorna |
|---|---|
| `density::control_height()` | 40, ou mais quando a escala de texto exige |
| `density::title_bar_height()` | 40, ou mais quando a escala de texto exige |
| `density::icon_size()` | 16 (ponteiro) ou 20 (toque) |
| `density::navigation_icon_size()` | Os ícones da navegação: 20 (ponteiro) ou 24 (toque) |
| `control_height_of(density)`, `icon_size_of(density)` | Os tamanhos de uma densidade de entrada dada, no tamanho normal de texto |

Com o toque, os controles mantêm o tamanho desenhado e respondem numa área de pelo menos 48 pixels. `widget::touch_target::touch_target(content)` dá a mesma área a um controle seu.

## Espaçamento, raios e tamanhos

Use os tokens em vez de números, para que layouts personalizados se alinhem aos widgets:

| Módulo | Valores |
|---|---|
| `tokens::spacing` | `XXS` 2, `XS` 4, `SM` 8, `MD` 12, `LG` 16, `PAGE` 20, `XL` 24, `XXL` 32, `XXXL` 48 |
| `tokens::radius` | `ROUND_XS` 4, `ROUND_S` 8, `ROUND_M` 16, `ROUND_L` 32, `ROUND_FULL` |
| `tokens::size` | `BUTTON_HEIGHT` 40, `TITLE_BAR_HEIGHT` 40, `ICON_SIZE` 16, `ICON_SIZE_LARGE` 20, `MIN_POINTER_TARGET` 24, `MIN_TOUCH_TARGET` 48 |

```rust
use iced::widget::{column, container};
use oito2_ui_iced::tokens::spacing;

let page = container(column![title, body].spacing(spacing::MD)).padding(spacing::PAGE);
```

## Superfícies

As superfícies da janela vêm das cores de chrome do tema, por meio das classes de container:

| Área | Classe |
|---|---|
| Barra lateral | `container::Class::Sidebar` |
| Área da barra de ferramentas principal | `container::Class::Mainbar` |
| Moldura da janela, em volta das ilhas | `container::Class::Frame` |
| Conteúdo sobre a moldura | `island::island`, ou `container::Class::Island` |
| Cartões e grupos | `container::Class::Card`, ou `containers::border_container` |
| Barra de título | desenhada por `window::title_bar` e `window::header_bar` |

`widget::containers` também tem `section` (um título sobre conteúdo agrupado), `tile` e `tile_list` (linhas de uma página de configurações) e `watermark`.

## Moldura e ilhas

Um aplicativo neste layout tem cinco zonas: a barra de título, a barra lateral e a barra de status na cor da moldura, e o conteúdo e um painel de contexto opcional em ilhas.

```rust
use iced::widget::{column, container, row};
use oito2_ui_iced::theme::container::Class;
use oito2_ui_iced::widget::island::island;
use oito2_ui_iced::widget::status_bar::status_bar;

let window = container(column![
    header_bar.frame(),
    row![sidebar, container(island(page)).padding(spacing::SM)].height(Length::Fill),
    status_bar().start("Synced"),
])
.class(Class::Frame);
```

A barra lateral recolhe para 56 px com `collapsed(true)`. `sidebar_scaffold::sidebar_scaffold` a coloca ao lado do conteúdo e, em uma janela estreita ou com toque, em uma gaveta que o aplicativo abre. A página App Skeleton do showcase tem o exemplo completo.

## Rolagem

`scroll_area::scroll_area(content)` é um `scrollable` com as barras de rolagem do OITO2; `.undershoot(true)` adiciona sombras suaves nas bordas que têm mais conteúdo além delas. `scroll_area::undershoot` as adiciona a qualquer scrollable montado à mão.

## Layouts adaptativos

Vários widgets mudam de layout conforme a própria largura:

| Widget | Largo | Estreito |
|---|---|---|
| `master_detail` | Lista e detalhe lado a lado, com um divisor redimensionável (a partir de 620 px, `DEFAULT_BREAKPOINT`) | Lista, depois detalhe com um botão de voltar |
| `navigation_page` | Trilho de navegação com rótulos ou estendido ao lado do conteúdo | Abaixo de 600 px (`COMPACT_BREAKPOINT`): um trilho compacto, ou, com toque e dois ou mais destinos, uma barra de navegação inferior, com as pontas do trilho numa barra de título acima da página |
| `sidebar_scaffold` | A barra lateral ao lado do conteúdo | Abaixo de 620 px (`DRAWER_BREAKPOINT`), ou com toque: a barra lateral em uma gaveta sobre o conteúdo |
| `pagination` | Números de página com reticências | Abaixo de 420 px (`COMPACT_WIDTH`), ou quando os botões de página não cabem: um contador entre os botões de anterior e próxima |
| `command_palette`, `shortcuts_help_dialog` | A pelo menos 40 px dos lados da janela | Em uma janela com menos de 600 px: a 12 px de cada borda |
| `floating_panel` | Onde o usuário o deixou | Em uma área que diminuiu: movido e depois encolhido para caber, até a área crescer de novo |
| `menu_bar` | Um botão por menu | Com menos de 600 px de espaço, ou com toque: um só botão, com cada menu como submenu |
| `command_search` | Ícone, dica e teclas, com até 420 px | Com menos de 160 px, ou com toque: só o ícone |

Para layouts próprios, use o widget `responsive` do Iced, que entrega o tamanho disponível a uma closure.

## Painéis redimensionáveis

- `splitter::splitter(&state, panes)` dispõe dois ou mais painéis lado a lado ou empilhados, com divisores arrastáveis e operáveis pelo teclado, tamanhos mínimos e máximos e painéis recolhíveis; os tamanhos ficam num `splitter::State` que o app mantém.
- `paned_view` é a forma de dois painéis com um lado fixo; com `on_collapsed_change`, o painel recolhe e expande.
- O `pane_grid` do Iced também é estilizado, para ladrilhamento livre.

## Direita para a esquerda

Widgets que apontam para algum lado (sheets, splitters, menus, popovers, calendários, carrosséis, abas, grupos de segmentos e de alternância, barras de chips, sliders, campos de tags, avaliações, indicadores de progresso e outros) aceitam `.direction(ReadingDirection::RightToLeft)` para se espelhar; veja [Localização](./localization.md#direção-de-leitura).
