🌐 [English](../../en/guides/localization.md) | **Português** | 🏠 [Índice](../index.md)

---

# Localização

Como os widgets do OITO2 obtêm seus textos, números e datas em inglês e em português do Brasil, e como se espelham para idiomas da direita para a esquerda.

## As strings

`oito2_ui_iced::l10n::Localizations` guarda todos os textos que os widgets mostram — tooltips dos botões da janela, "Copiado", "Limpar", rótulos do calendário, mensagens de envio de arquivos — conferidos com os vetores de conformidade `l10n/messages` do OITO2 UI.

| Construtor | Idioma |
|---|---|
| `Localizations::en()` | Inglês, também o fallback |
| `Localizations::pt_br()` | Português do Brasil |
| `Localizations::for_locale(tag)` | Português para qualquer tag `pt` (`pt-BR`, `pt_BR`, `pt`), inglês nos demais casos |

O oito2_ui_iced não detecta o idioma do sistema: o app decide, por exemplo a partir das próprias configurações ou da variável de ambiente `LANG`, e passa o resultado aos widgets que mostram texto.

```rust
use oito2_ui_iced::l10n::Localizations;
use oito2_ui_iced::widget::{button, password};

let l10n = Localizations::for_locale("pt-BR");

let close = button::close_button(&l10n);
let field = password::password_field(&l10n, &self.password).on_input(Message::Password);
```

Entre os widgets que recebem um `&Localizations` estão os botões de fechar e de voltar, os campos de busca, senha, número, PIN e tags, as entradas de data e hora, o calendário, o seletor de cores, o botão e o campo de copiar, os toasts, as sheets, a paleta de comandos, a paginação, os passos, a árvore, o carrossel, o host do tour, os rótulos dos controles da janela (`window::Labels::new`), o bloco de código e os widgets de extras e de arquivos. As strings vêm do catálogo do crate `oito2_ui`, e cada uma é um método de `Localizations` (via `Deref` para `Strings`), como `l10n.minimize_window()`, para textos seus que devam combinar. `l10n.locale().tag()` é a tag de idioma, para o `Format::new`.

## Números, tamanhos e tempos relativos

`oito2_ui_iced::format::Format` formata para uma tag de idioma, com as regras do OITO2 UI (conferidas com os vetores de conformidade `format`):

```rust
use std::time::{Duration, SystemTime};
use oito2_ui_iced::format::{ByteUnits, Format};

let format = Format::new("pt-BR");
let price = format.number(1234.5, 2);
let typed = format.parse_number("1.234,50");
let size = format.bytes(1_536_000, ByteUnits::Si, 1);
let count = format.compact_number(12_400.0);
let now = SystemTime::now();
let when = format.relative_time(now - Duration::from_secs(300), now);
```

## Datas e horas

`oito2_ui_iced::date::{Date, Time}` são valores simples, sem fuso horário; converta-os a partir da biblioteca de datas que seu app usa. `Localizations` os formata e interpreta na forma compacta de cada idioma (`mm/dd/yyyy` em inglês, `dd/mm/aaaa` em português):

| Método | Faz |
|---|---|
| `compact_date(date)`, `parse_compact_date(text)` | Data compacta para texto e de volta |
| `parse_date(text, reference)` | Como `parse_compact_date`, expandindo anos de um ou dois dígitos em torno de `reference` |
| `time_of_day(time, use_24_hour)`, `parse_time(text)` | `h:mm AM` ou `HH:mm`, e os formatos que uma entrada de hora aceita |
| `full_date(date)` | A data por extenso, com o dia da semana: `Monday, November 9, 2026` ou `segunda-feira, 9 de novembro de 2026` |
| `month_year(date)`, `first_day_of_week()` | Título e primeira coluna de um calendário; `l10n::first_day_of_week(tag)` responde para qualquer tag de idioma |

As entradas de data e hora, o calendário e o seletor de datas os usam; o "hoje" sempre vem do app.

## Direção de leitura

Texto em escritas da direita para a esquerda é moldado pela pilha de texto do Iced. O espelhamento do layout é explícito: widgets com direção aceitam `.direction(ReadingDirection::RightToLeft)` (de `oito2_ui_iced::widget::helpers`), que inverte chevrons, setas, lados e as setas do teclado. `overlay::Placement::Start` e `End` seguem a mesma direção. Os toasts a recebem da fila, com `Toasts::with_direction`.

```rust
use oito2_ui_iced::widget::helpers::ReadingDirection;
use oito2_ui_iced::widget::rating;

let stars = rating::rating(self.score)
    .direction(ReadingDirection::RightToLeft)
    .on_change(Message::Score);
```

## Limites

- Só inglês e português do Brasil vêm incluídos; ainda não há como registrar outro idioma.
- Os formatos numéricos na entrada de número seguem apenas o inglês e o português.
- Não há mecanismo de plural ou de gramática além das funções de `Localizations` (`time_ago`, `result_count`, `page_of`…).
