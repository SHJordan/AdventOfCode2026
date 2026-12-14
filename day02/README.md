# Day 02: Fulminating Farmland

- **Enunciado**: [Advent of Code 2026 — Day 2](https://adventofcode.com/2026/day/2)
- **Implementação**: [`src/main.rs`](src/main.rs)

## Resumo do Problema

Um robô se desloca **sempre para frente** ao longo de um ciclo infinito de `6` cores repetidas em sequência: vermelho (`r`), laranja (`o`), amarelo (`y`), verde (`g`), azul (`b`) e violeta (`v`), começando em um ponto vermelho (`Color::Red`).

- **Parte 1**: executar a lista de cores exatamente na ordem dada pela entrada; a cada instrução, o robô avança até a **próxima** ocorrência daquela cor (`1` a `6` passos, dando uma volta completa de `6` passos se for a mesma cor atual). Para `"obbvb"`, a distância total é `16`.
- **Parte 2**: reordenar livremente as instruções do programa para **maximizar** a distância total percorrida. Para `"rybryb"`, o máximo é `32`.

## Lógica da Solução

### Parte 1

Em [`Color::distance_to`](src/main.rs), cada cor recebe um índice circular de `0` a `5` (`CYCLE_LEN = 6`). O avanço da cor atual `cur` até `next` é `(next + 6 - cur) % 6`, trocando `0` por `6` quando `next == cur`. A função `part1` apenas soma essas transições em uma única passagem por [`parse_program`](src/main.rs).

### Parte 2

Para maximizar a distância total ao escolher a ordem das instruções:

1. **Agrupamento por cor**: visitar uma mesma cor consecutivamente sempre rende `6` passos por repetição adicional — o maior salto possível no ciclo. Logo, nunca vale a pena intercalar instruções de uma mesma cor quando todas as ocorrências daquela cor podem ser drenadas em bloco.
2. **Escolha gulosa pela maior distância**: em [`part2`](src/main.rs), contamos quantas vezes cada uma das 6 cores aparece (`[u64; 6]`). A cada iteração, procuramos em `(1..=CYCLE_LEN).rev()` a primeira cor restante mais distante à frente de `current` (usando [`Color::advance`](src/main.rs)).
3. Somamos `step + (count - 1) * 6` ao total (com `checked_add`/`checked_mul`), zeramos a contagem daquela cor e atualizamos `current`, repetindo no máximo 6 vezes.

## Complexidade e Validação

- **Tempo**: $O(N)$, onde $N$ é a quantidade de caracteres de cor na entrada (com laço de no máximo `6` grupos na Parte 2).
- **Espaço**: $O(N)$ para armazenar o programa validado (e $O(1)$ auxiliar para os contadores).
- **Testes**: validam os exemplos do enunciado (`"obbvb"` $\to 16$, `"rybryb"` $\to 32$), exemplos adicionais (`"roygbv"`, `"vbgyor"`, `"groovyyoyo"`), entradas vazias/CRLF e rejeição de caracteres inválidos.

## Como Executar

```sh
cargo run --release -p day02
cargo test -p day02
```
