# Day 10: Icy Expanse

- **Enunciado**: [Advent of Code 2026 — Day 10](https://adventofcode.com/2026/day/10)
- **Implementação**: [`src/main.rs`](src/main.rs)

## Resumo do Problema

A entrada contém várias regiões separadas por linhas em branco, formadas por cristais intransponíveis (`#`), caminhos (`.`), robôs (`@`) e abrigos (`S`). A resposta final é o **produto** do número mínimo de instruções necessário em cada região para levar todos os robôs a abrigos distintos.

- **Parte 1**: cada instrução move **um robô escolhido** em `1` passo ortogonal (sem atravessar paredes ou outros robôs). No exemplo com 3 regiões (`[28, 36, 48]`), o produto é `48384`.
- **Parte 2**: modo *broadcast* — cada instrução (`U`, `D`, `L`, `R`) é enviada simultaneamente a **todos** os robôs (um robô bloqueado por cristal ou por outro robô que não pôde avançar permanece parado). No exemplo (`[21, 16, 34]`), o produto é `11424`.

## Lógica da Solução

### Parte 1

[`min_instructions_region`](src/main.rs) decompõe cada região em componentes 4-conexas ([`partition_components`](src/main.rs)) e executa BFS multi-origem a partir de todos os abrigos ([`distances_to_nearest_shelter`](src/main.rs)):

- Componentes com `1` robô têm distância mínima exata lida diretamente da BFS.
- Componentes com múltiplos robôs são resolvidos por A* exato ([`solve_multi_robot_component`](src/main.rs)) sobre tuplas ordenadas de posições com a heurística admissível [`heuristic_sum`](src/main.rs) (soma das distâncias até o abrigo mais próximo).

### Parte 2

[`solve_broadcast_region`](src/main.rs) trata dois regimes:

1. **Robôs em componentes disjuntas** ([`solve_independent_broadcast`](src/main.rs)): cada robô vira um autômato finito determinístico [`RobotAutomaton`](src/main.rs) sem colisões entre si, resolvido em 5 fases por **CEGAR com Pattern Databases de subconjuntos (`SubsetPdb`) e A\* com filas em balde (`BucketQueue`)**:
   - Calcula distâncias exatas de `1` robô e PDBs exatas de todos os pares (`MAX_PAIR_PDB_STATES = 100_000`).
   - Faz refinamento guiado por contraexemplos (CEGAR): extrai a palavra ótima da PDB atual, simula todos os robôs e expande o subconjunto com o robô falho mais restrito até resolver diretamente ou atingir o orçamento.
   - Remove PDBs subsumidas e roda A* exato com heurística $\max$ sobre as PDBs ativas, escolhendo automaticamente entre tabela plana (`astar_flat_independent`), chaves compactadas em `u128` com `FxBuildHasher` (`astar_packed_u128_independent`) ou `Vec<usize>` (`astar_vec_independent`).
2. **Múltiplos robôs na mesma componente** ([`solve_general_broadcast`](src/main.rs)): aplica A* exato com [`broadcast_step_general`](src/main.rs) respeitando ordenação de movimento sem colisões e heurística $\max$ das distâncias até abrigos.

## Complexidade e Validação

- **Tempo**: Parte 1 linear na BFS para componentes unitárias e exponencial apenas nos aglomerados acoplados; Parte 2 dominada pela construção dos `SubsetPdb` dentro do limite de estados e busca A* guiada por `max`-PDB admissível.
- **Espaço**: limitado por `MAX_HIGHER_PDB_STATES = 2_000_000`, `MAX_TOTAL_HIGHER_PDB_STATES = 6_000_000` e `MAX_FLAT_STATES = 3_000_000`.
- **Testes**: cobrem os exemplos de ambas as partes, congestionamentos em corredores/junções em T, casos impossíveis em broadcast e validação cruzada contra BFS sem heurística (`reference_min_instructions_region`, `reference_broadcast_bfs`, `reference_flat_automata_bfs`) além de simulação passo a passo da sequência gerada.

## Como Executar

```sh
cargo run --release -p day10
cargo test -p day10
```
