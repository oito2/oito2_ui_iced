🌐 [English](../../en/architecture/parity-and-generators.md) | **Português** | 🏠 [Índice](../index.md)

---

# Conformidade e geradores

Como o comportamento se mantém igual à especificação do oito2_ui, quais arquivos são gerados e o que a CI roda. Código: `tools/sync-conformance.sh`, `crates/oito2_ui_iced_test_utils/src/conformance.rs`, `tools/icons`, `tools/fonts`, `.github/workflows/`.

## Vetores de conformidade

O oito2_ui publica os resultados esperados das suas regras como suítes JSON em `conformance/`; todo SDK as executa. O script copia de uma tag de release as suítes que este repositório executa:

```bash
tools/sync-conformance.sh <path to oito2_ui> <tag>
```

Ele lê os arquivos da tag, então o checkout pode estar em qualquer branch, e escreve a tag e o commit dela em `crates/oito2_ui_iced/tests/vectors/source.json`. Os vetores nunca são editados à mão, e `tests/` fica fora dos pacotes publicados.

| Crate | Suítes |
|---|---|
| `oito2_ui_iced` | `schemes/base`, `schemes/selection`, `color/format-hex`, `color/parse-hex`, `files/mime-icon`, `password/strength` e todas as de `dates`, `format`, `l10n`, `layout`, `search`, `shortcuts` e `widgets` |
| `oito2_ui_iced_themes` | `schemes/presets` |
| `oito2_ui_iced_syntax` | `syntax/scope-roles`, `files/gitignore-match`, `files/gitignore-trim` |
| `oito2_ui_iced_extras` | `qr/encode` |
| `oito2_ui_iced_files` | `files/accept` |

As outras 12 suítes (contraste, plataforma e botões da janela) rodam no repositório `oito2_ui_platform`; um teste confere que nenhuma suíte do `index.json` ficou de fora.

### Casos pendentes

O `tests/all/conformance.rs` de cada crate é uma tabela: cada suíte com a função que responde aos casos e, enquanto o port está em andamento, os casos que ainda não passam e a fase que os resolve. O teste falha quando:

- um caso fora da lista falha;
- um caso da lista passa, então a lista nunca fica desatualizada;
- um arquivo em `tests/vectors/` não tem linha na tabela, ou o contrário.

A mensagem lista cada caso que falhou com a entrada, o resultado esperado e o obtido, e os números dos casos na forma que a tabela recebe. `Suite::missing` marca uma suíte que nada no crate responde ainda; os casos dela não são executados.

Uma regra, portanto, muda primeiro no oito2_ui, é publicada lá e chega a este repositório com o script.

### Divergência conhecida: tokens de sintaxe

O SDK Flutter realça código com o highlight.js; o oito2_ui_iced usa gramáticas TextMate (`syntect` com o conjunto de gramáticas `two-face`), então os limites dos tokens diferem. A tokenização é medida como concordância de caracteres com as amostras do highlight.js em `crates/oito2_ui_iced_syntax/tests/data/highlight_js.json` (pelo menos 60 % por linguagem e 80 % no total) em vez de comparada exatamente.

## Ícones Lucide

`crates/oito2_ui_iced/src/icon/lucide.rs` guarda cada ícone Lucide como uma constante `Icon` (`folder-open` é `FOLDER_OPEN`). Ele é gerado a partir de um checkout do Lucide em uma tag de release — a tag que o oito2_ui usa — e nunca é editado à mão:

```bash
cargo run -p oito2_ui_iced_icons -- generate <path to lucide>
cargo run -p oito2_ui_iced_icons -- check <path to lucide>
```

O `generate` escreve o módulo, copia a licença do Lucide para o lado dele (`LICENSE-LUCIDE`) e registra a tag e a quantidade de ícones em `tools/icons/source.json`; o `check` sai com status 1 quando o módulo difere. O linker descarta os ícones que um app não usa. `icon::Freedesktop` mapeia nomes de ícones do freedesktop.org para ícones Lucide, como o oito2_ui faz.

## Fontes

`tools/fonts/make_instances.py` escreve instâncias estáticas das fontes variáveis Inter e JetBrains Mono com o fontTools, nas famílias `OITO2 Inter` e `OITO2 JetBrains Mono`. Veja em [Tema e tokens](./theme-and-tokens.md#fontes) por que instâncias estáticas são obrigatórias.

## Referência da API no showcase

O showcase mostra uma referência da API no fim das páginas de componentes, gerada a partir dos itens públicos e dos comentários de documentação dos crates do workspace em `apps/showcase/src/generated/api_reference.rs` pela ferramenta `oito2_ui_iced_gen_docs`, em `tools/gen_docs`. A CI a roda com `--check`, que falha quando o arquivo está desatualizado.

## Workflows de CI

| Workflow | Gatilho | Jobs |
|---|---|---|
| `ci.yml` | Push para `main`, pull requests, manual | **checks**: `cargo fmt`, `cargo clippy` (`-D warnings`), `cargo doc` (`-D warnings`), `cargo deny`, `oito2_ui_iced_gen_docs --check`; **test**: os testes do workspace com `ICED_TEST_BACKEND=tiny-skia` no Ubuntu, no Windows e no macOS (Windows e macOS não fazem o workflow falhar), enviando os snapshots que falharam; **msrv**: `cargo +1.97 check` |
| `conformance.yml` | Push para `main`, pull requests, toda segunda-feira, manual | Os vetores são iguais aos da release do oito2_ui que o `source.json` indica; toda semana e sob demanda, também aos da release mais nova |

As actions são fixadas por SHA de commit, as permissões são somente leitura e todo job tem um tempo limite. Ainda não há workflow de release.
