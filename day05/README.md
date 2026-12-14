# Day 05: Rhythmic Factory

- **Enunciado**: [Advent of Code 2026 — Day 5](https://adventofcode.com/2026/day/5)
- **Implementação**: [`src/main.rs`](src/main.rs)

## Resumo do Problema

Um visor começa mostrando `0` e pode receber pressionamentos de botões especificados na entrada:

- `[A]`: concatena os dígitos `A` ao final do número (substituindo `0`).
- `[*A]`: multiplica o visor por `A`.
- `[/A]`: divisão inteira do visor por `A`.
- `[A->B]`: substitui todas as ocorrências da subcadeia decimal `A` por `B`.
- `[oct]`: converte o valor para base octal e interpreta seus dígitos como base 10.
- `[bksp]`: remove o último dígito decimal (`display / 10`).

Objetivos:

- **Parte 1**: somar todos os valores distintos alcançáveis a partir de `0` em **no máximo `3` pressionamentos** (`MAX_PRESSES_PART1 = 3`). No exemplo, há `22` valores cuja soma é `4268`.
- **Parte 2**: o visor passa a aceitar apenas valores de até `4` dígitos (`0..=9999`; qualquer operação que ultrapasse `MAX_DISPLAY_PART2 = 9_999` não altera o visor). Somar todos os valores distintos alcançáveis em **qualquer número de pressionamentos** (no exemplo, `8040` valores somando `35332647`).

## Lógica da Solução

Os botões são representados pelo enum [`Button`](src/main.rs) com aritmética segura em `u128` via `Button::apply_checked` (incluindo conversão octal por divisões sucessivas por `8` e multiplicadores decimais pré-computados para `[A]`).

### Parte 1

[`reachable_values`](src/main.rs) executa uma busca em largura (BFS) em exatamente `3` camadas a partir de `0`, mantendo os valores já visitados em um `HashSet<u128>` e evitando expandir estados repetidos entre camadas. Ao fim, `part1` soma os elementos do conjunto com `checked_add`.

### Parte 2

Como o espaço de estados fica estritamente limitado a `0..=9999`, [`reachable_bounded`](src/main.rs) usa um bitmap `Vec<bool>` de tamanho `10_000` e uma `VecDeque<usize>` para explorar todo o grafo alcançável a partir de `0` usando `Button::apply_bounded`, somando ao final todos os índices marcados como alcançáveis.

## Complexidade e Validação

- **Tempo**: $O(S_3 \cdot B)$ na Parte 1 (onde $S_3$ é o total de estados distintos alcançados até profundidade `3` e $B$ a quantidade de botões) e $O(10^4 \cdot B)$ na Parte 2.
- **Espaço**: $O(S_3)$ na Parte 1 e $O(10^4)$ na Parte 2.
- **Testes**: validam os exemplos de ambas as partes, cada tipo de botão individualmente, casos de borda/overflow, tokens inválidos e comparação exaustiva contra referências baseadas em strings (`exhaustive_reachable` e `apply_string_reference`).

## Como Executar

```sh
cargo run --release -p day05
cargo test -p day05
```
