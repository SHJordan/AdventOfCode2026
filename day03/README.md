# Day 03: Foggy Forest

- **Enunciado**: [Advent of Code 2026 — Day 3](https://adventofcode.com/2026/day/3)
- **Implementação**: [`src/main.rs`](src/main.rs)

## Resumo do Problema

A entrada é uma grade retangular de caracteres representando árvores (`#`) e terreno aberto (`.`).

- **Parte 1**: contar quantos **quadrados alinhados aos eixos** possuem uma árvore (`#`) em cada um dos quatro vértices.
- **Parte 2**: contar quantos **quadrados em qualquer rotação** (incluindo quadrados inclinados na malha inteira) possuem uma árvore em cada um dos quatro vértices.

## Lógica da Solução

[`Grid::parse`](src/main.rs) armazena a grade linearizada em `Vec<bool>`, a lista de colunas com árvores por linha (`row_trees`) e a lista de todas as coordenadas `(row, col)` de árvores em ordem linha-maior (`trees`).

### Parte 1

[`Grid::count_aligned_squares`](src/main.rs) percorre pares de árvores `(r, c1)` e `(r, c2)` com `c2 > c1` na mesma linha `r`:

- O lado do quadrado é `side = c2 - c1`.
- Como `row_trees[r]` está ordenado, quando `side > height - 1 - r` interrompemos o laço interno (`break`).
- Caso contrário, basta consultar `is_tree(r + side, c1)` e `is_tree(r + side, c2)` em $O(1)$.

### Parte 2

[`Grid::count_all_squares`](src/main.rs) usa uma parametrização canônica para contar todo quadrado da malha **exatamente uma vez**, sem deduplicação via conjunto:

- Todo quadrado tem um único vértice superior-esquerdo canônico `(r1, c1)` (menor linha; em empate, menor coluna).
- A partir dele, o vértice adjacente no sentido horário `(r2, c2)` satisfaz `dr = r2 - r1 >= 0` e `dc = c2 - c1 > 0`.
- Rotacionando o vetor `(dr, dc)` em $90^\circ$ no sentido horário, os outros dois vértices ficam univocamente em `(r1 + dc, c1 - dr)` e `(r2 + dc, c2 - dr)`.
- Iterando `trees` em ordem linha-maior, podemos parar o laço interno assim que `r2 + 1 >= height` ou `dr > c1`, e checar os dois vértices restantes diretamente na grade em $O(1)$.

## Complexidade e Validação

- **Tempo**: $O(T \cdot W)$ na Parte 1 e $O(T^2)$ no pior caso na Parte 2, onde $T$ é o total de árvores e $W$ a largura da grade.
- **Espaço**: $O(H \cdot W)$ para armazenar a grade e os índices de árvores.
- **Testes**: cobrem todos os exemplos do enunciado (alinhados e rotacionados, incluindo `5x5` cheio = `30` na Parte 1 e `7x7` cheio = `196` na Parte 2), casos de borda e validação cruzada contra referências independentes (`naive_count_aligned_squares`, `naive_count_all_squares` por distâncias quadráticas e `diagonal_count_all_squares` por diagonais).

## Como Executar

```sh
cargo run --release -p day03
cargo test -p day03
```
