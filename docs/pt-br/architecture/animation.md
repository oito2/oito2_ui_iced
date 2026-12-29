🌐 [English](../../en/architecture/animation.md) | **Português** | 🏠 [Índice](../index.md)

---

# Animação

Como os widgets do OITO2 se animam e como um app anima o próprio estado com o mesmo movimento. Código: `crates/oito2_ui_iced/src/animation.rs`, além de cada widget animado.

## Movimento do OITO2 sobre a `Animation` do Iced

O Iced 0.14 tem `iced::animation::Animation<T>`, construída sobre o crate `lilt`, com uma variante `Easing::Custom(fn(f32) -> f32)`. O `oito2_ui_iced::animation` reexporta `Animation` e `Easing` e acrescenta o movimento do oito2_ui:

| Item | Valor |
|---|---|
| `STANDARD`, `standard(t)` | A curva dos design tokens, Bézier cúbica (0.2, 0, 0, 1): um início rápido e uma longa desaceleração |
| `ease_out(t)`, `ease_out_back(t)` | As curvas dos ícones animados |
| `tokens::motion::DURATION_FAST`, `_NORMAL`, `_SLOW`, `_EMPHASIS` | 100, 160, 240 e 360 ms |
| `motion_duration(duration)` | `duration`, ou zero quando a aparência pede movimento reduzido |

As curvas são testadas nas pontas, no ponto médio e quanto à monotonicidade.

## Dentro dos widgets

Os widgets animados guardam o progresso no estado da sua árvore e pedem ao Iced um redesenho só enquanto algo se move; eles leem o tempo dos eventos de redesenho, então um app **não precisa de subscription** para eles. Um widget desenhado pela primeira vez mostra seu estado final, então as páginas não se animam ao carregar.

| Widget | Movimento |
|---|---|
| Checkbox, radio, switch | 100 ms a cada mudança |
| Grupo de segmentos, barra de abas | O marcador da seleção desliza (segmentos: 100 ms, barra de abas: 160 ms) |
| Expansível | A seta gira e a altura do conteúdo entra e sai suavemente em 160 ms |
| Undershoot da área de rolagem | Sombras nas bordas aparecem e somem em 160 ms |
| Toasts, sheets | Deslizam em 240 ms ao entrar; os toasts também deslizam ao sair |
| Avaliação | Preenchimento em 700 ms |
| Carrossel, indicador de página | Deslize da página em 360 ms e troca do ponto em 240 ms |
| Swap | Esmaecer, escalar, girar ou virar entre dois filhos em 160 ms |
| Marquee | Rola a 40 px/s, pausado com o mouse em cima, com o foco e por clique, Enter ou Espaço |
| Tour | O holofote se move em 240 ms |
| Ícones animados | Dez ícones desenhados em um canvas, tocados uma vez, repetidos ou parados |
| Indicadores de progresso | Ciclos indeterminados lineares e circulares |

## Movimento reduzido

Com `reduce_motion` nas [preferências de aparência](../guides/layout-and-density.md), todo widget mostra o estado final de imediato e não pede nenhum quadro de animação. O `oito2_ui_iced_settings` a preenche a partir do sistema. Um widget isolado também pode ficar parado com `.animated(false)` (carrossel, expansível, marquee, indicador de página, progresso, avaliação, área de rolagem, swap, tour, tree view e os ícones animados); `.animated(true)` nunca se sobrepõe ao movimento reduzido. Para as próprias animações, um app passa a duração por `motion_duration`.

## Animando o estado do app

Para o estado que pertence ao app, mantenha uma `Animation` no modelo e assine `iced::window::frames()` só enquanto ela roda:

```rust
use iced::time::Instant;
use iced::{Subscription, window};
use oito2_ui_iced::animation::{self, Animation};
use oito2_ui_iced::tokens::motion;

struct App {
    open: Animation<bool>,
}

#[derive(Debug, Clone)]
enum Message {
    Toggle,
    Frame(Instant),
}

impl App {
    fn new() -> Self {
        Self {
            open: Animation::new(false)
                .duration(motion::DURATION_NORMAL)
                .easing(animation::STANDARD),
        }
    }

    fn update(&mut self, message: Message) {
        match message {
            Message::Toggle => {
                let next = !self.open.value();
                self.open.go_mut(next, Instant::now());
            }
            Message::Frame(_) => {}
        }
    }

    fn subscription(&self) -> Subscription<Message> {
        if self.open.is_animating(Instant::now()) {
            window::frames().map(Message::Frame)
        } else {
            Subscription::none()
        }
    }

    fn height(&self) -> f32 {
        self.open.interpolate(0.0, 120.0, Instant::now())
    }
}
```

## Limites do Iced 0.14

O Iced 0.14 não consegue desenhar uma subárvore com opacidade ou rotação. Onde o SDK Flutter esmaece ou gira, o oito2_ui_iced aproxima: os toasts deslizam sem esmaecer, diálogos e sheets somem sem animação de saída, e os efeitos do swap mostram o filho mais visível a cada momento ou o escalam e recortam.
