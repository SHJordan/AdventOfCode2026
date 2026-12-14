# Day 01: Dusty Shed

- **Enunciado**: [Advent of Code 2026 — Day 1](https://adventofcode.com/2026/day/1)
- **Implementação**: [`src/main.rs`](src/main.rs)

## Resumo do Problema

A entrada é uma lista de IDs numéricos inteiros de contêineres (um por linha, ignorando linhas vazias).

- **Parte 1**: calcular o produto dos **3 IDs mais frequentes** na lista. No exemplo do enunciado, os três mais frequentes geram `186276`.
- **Parte 2**: calcular o produto dos **3 IDs menos frequentes** na lista. No mesmo exemplo, os três menos frequentes geram `193050`.

## Lógica da Solução

### Parte 1 e Parte 2

As duas partes compartilham exatamente o mesmo pipeline de agregação e ordenação em [`ranked_ids`](src/main.rs):

1. **Parsing**: [`parse_ids`](src/main.rs) lê cada linha não vazia e converte o token para `u64`.
2. **Contagem de frequências**: [`count_frequencies`](src/main.rs) acumula a contagem de cada ID em um `HashMap<u64, usize>`.
3. **Ordenação determinística**: [`ranked_by_frequency`](src/main.rs) ordena os pares `(id, count)` pela chave `(Reverse(count), id)` — frequência decrescente com desempate por ID crescente — garantindo determinismo e exigindo ao menos `3` IDs distintos.
4. **Produto seguro contra overflow**: [`product_of_ids`](src/main.rs) multiplica em `u128` usando `checked_mul`:
   - `part1` usa os 3 primeiros elementos (`&ranked[..3]`).
   - `part2` usa os 3 últimos elementos (`&ranked[ranked.len() - 3..]`).

## Complexidade e Validação

- **Tempo**: $O(N + U \log U)$, onde $N$ é o número de linhas e $U$ a quantidade de IDs distintos.
- **Espaço**: $O(U)$ para o mapa de frequências e o vetor ordenado.
- **Testes**: cobrem o exemplo do enunciado para ambas as partes, quebras de linha CRLF e espaços extras, erro quando há menos de `3` IDs distintos e multiplicação de IDs grandes em `u128`.

## Como Executar

```sh
cargo run --release -p day01
cargo test -p day01
```
