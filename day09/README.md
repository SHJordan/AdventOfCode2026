# Day 09: Peaceful Parlor

- **Enunciado**: [Advent of Code 2026 — Day 9](https://adventofcode.com/2026/day/9)
- **Implementação**: [`src/main.rs`](src/main.rs)

## Resumo do Problema

A entrada é uma placa retangular composta por obstruções (`#`), posições danificadas (`.`) e `6` formatos de trilhas de grau 2 (`|`, `-`, `F`, `7`, `L`, `J`), onde cada trilha válida possui tempo base (`|`: 2, `-`: 3, `F`: 5, `7`: 7, `L`: 11, `J`: 13) multiplicado pelo fator de posição `1 + row + 1000 * col`.

- **Parte 1**: deduzir iterativamente as posições `.` cujas conexões são forçadas pelas restrições locais de grau `2` (nenhuma trilha pode apontar para fora da placa, para `#` ou para uma direção fechada do vizinho) e somar os tempos de impressão das trilhas conhecidas e deduzidas (`290521` e `1853455` nos exemplos 1 e 2).
- **Parte 2**: reparar **todas** as posições danificadas de modo que todas as células não obstruídas formem um **único laço fechado** (ciclo hamiltoniano) e somar o tempo total de impressão (`662985` e `2663193` nos exemplos 1 e 2).

## Lógica da Solução

### Parte 1

Em [`EdgeGrid`](src/main.rs) e [`deduce_traces`](src/main.rs), cada fronteira entre células adjacentes (além das bordas externas da placa) recebe o estado `Unknown`, `Yes` ou `No`:

- Bordas externas e todas as arestas incidentes a `#` são marcadas como `No`.
- Cada trilha fixa preenche suas `2` direções como `Yes` e as outras `2` como `No`.
- Uma fila (`VecDeque`) processa células `.`: se `yes_count == 2`, todas as arestas `Unknown` restantes viram `No`; se `no_count == 2`, todas as `Unknown` restantes viram `Yes`. Quando os 4 lados ficam definidos, a máscara determina univocamente o `Tile` e re-enfileira os vizinhos afetados.

### Parte 2

Em [`LoopState`](src/main.rs) e [`solve_single_loop`](src/main.rs), combinamos a propagação local com rastreamento de cadeias em $O(1)$ por aresta e busca com retrocesso (*backtracking*):

1. **Prevenção de subciclos**: `other_end` e `chain_len` mantêm as extremidades e o tamanho de cada caminho aberto. Sempre que unir dois extremos criaria um ciclo com menos que `total_traces` células, a ligação é proibida; além disso, se as duas pontas de uma cadeia aberta menor que `total_traces` forem adjacentes, a aresta desconhecida entre elas é imediatamente forçada para `No`, propagando novas deduções em cascata.
2. **Busca MRV e unicidade**: [`search_single_loop`](src/main.rs) escolhe a célula `.` mais restrita (mais arestas conhecidas), ramifica uma aresta desconhecida em `Edge::Yes` / `Edge::No` com clonagem do estado e propagação completa, e [`verify_single_loop`](src/main.rs) valida a solução única final.

## Complexidade e Validação

- **Tempo**: $O(R \cdot C)$ na Parte 1 pela propagação orientada a fila; na Parte 2, propagação polinomial com poda de subciclos reduzindo a busca apenas às decisões ambíguas.
- **Espaço**: $O(R \cdot C)$ para `EdgeGrid`, `other_end` e `chain_len`.
- **Testes**: cobrem os exemplos do enunciado (`EXAMPLE_1`, `TINY_EXAMPLE`, `EXAMPLE_2`), casos de borda/sublaços/ambiguidade e validação cruzada contra dois solvers independentes: filtragem de domínios AC-1 (`deduce_domain_reference`) e AC-1 com poda por Union-Find (`solve_dsu_domain_reference`).

## Como Executar

```sh
cargo run --release -p day09
cargo test -p day09
```
