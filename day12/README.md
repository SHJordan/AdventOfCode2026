# Day 12: Unfathomable Workshop

- **Enunciado**: [Advent of Code 2026 — Day 12](https://adventofcode.com/2026/day/12)
- **Implementação**: [`src/main.rs`](src/main.rs)

> **Nota sobre a estrutura do dia**: o Day 12 é o encerramento do calendário do Advent of Code 2026 e possui **apenas uma parte** (a segunda estrela é obtida automaticamente ao completar todos os dias anteriores).

## Resumo do Problema

O esquema da oficina define tipos de salas identificados por um único caractere sensível a maiúsculas e minúsculas (como `'T'` e `'t'`). Cada sala possui dois diagramas quadrados:

- **Modo recursivo ($S \times S$)**: matriz de nomes de salas a serem instanciadas em cada célula.
- **Modo mundano ($M \times M$)**: labirinto de paredes (`#`) e espaços vazios (`.`) com exatamente uma abertura em cada uma das 4 paredes externas (`Norte`, `Leste`, `Sul`, `Oeste`), alinhadas entre salas adjacentes.

Começando com uma instância recursiva da sala `'T'`, realizamos **8 expansões recursivas** (`PART1_EXPANSIONS = 8`) e, por fim, implantamos todas as salas no modo mundano — gerando uma grade gigantesca de $(S^9 \cdot M) \times (S^9 \cdot M)$ células ($9\,765\,625 \times 9\,765\,625$ no exemplo `5x5`; e com salas `19x19` na entrada real, $19^{10} \times 19^{10}$). O objetivo é encontrar o **menor número de passos ortogonais** de qualquer espaço vazio na coluna mais à esquerda até qualquer espaço vazio na coluna mais à direita (`40` sem expansões, `222` após `1` expansão, `1168` após `2` expansões e `19472200` após `8` expansões no exemplo).

## Lógica da Solução

### Programação Dinâmica Hierárquica com Verificação de Invariante

Expandir o mapa explicitamente é impossível, então [`solve_with_expansions`](src/main.rs) resume cada tipo de sala no nível $k$ por sua matriz `4 x 4` de menores distâncias entre as 4 portas centrais (`DistMatrix = [[Option<u128>; 4]; 4]` em `u128` com `checked_add`):

1. **Nível 0 (modo mundano)**: [`compute_mundane_distances`](src/main.rs) executa BFS 4-direcional a partir de cada uma das `4` aberturas da parede externa de cada sala para preencher sua matriz `4 x 4` inicial.
2. **Níveis intermediários `1..=8`** ([`advance_level`](src/main.rs)): para cada sala $R$, construímos o grafo de portas de sua grade recursiva $S \times S$ (com $4S^2$ vértices: `4` portas por sub-sala, arestas internas dadas pelas matrizes do nível $k - 1$ e arestas de costura de peso `1` entre sub-salas adjacentes).
   - **Prova e checagem da Invariante de Centro Ativo** ([`verify_active_center_invariant`](src/main.rs)): com $S$ ímpar ($\text{mid} = S / 2$), rodamos Union-Find (`Dsu`) nos $4S^2$ vértices e verificamos que **nenhuma** das $4S - 4$ portas periféricas não centrais está conectada a qualquer outra porta da borda externa. Por indução sobre os níveis, isso garante matematicamente que aberturas não centrais nas costuras internas são becos sem saída e nunca participam de travessias entre sub-salas — portanto, a contração para a matriz `4 x 4` das `4` portas centrais é **100% exata**.
   - **Contração**: [`run_subgrid_dijkstra`](src/main.rs) executa Dijkstra (`BinaryHeap`) a partir de cada uma das `4` portas centrais (`center_perimeter_ports`) para obter a nova `DistMatrix` de $R$ no nível $k$.
3. **Nível final na raiz `'T'`**: rodamos [`run_subgrid_dijkstra`](src/main.rs) multi-origem partindo de todas as $S$ portas oeste da fronteira de `'T'` e tomamos o menor custo até qualquer uma das $S$ portas leste.

## Complexidade e Validação

- **Tempo**: $O(E \cdot R \cdot S^2 \log S + R \cdot M^2)$, onde $E = 8$ expansões e $R$ é o total de tipos de sala — executando em poucos milissegundos em release mesmo para $19^{10} \times 19^{10}$.
- **Espaço**: $O(R \cdot (S^2 + M^2))$ para armazenar as grades e os grafos de portas de tamanho $4S^2$.
- **Testes**: validam os resultados do enunciado (`40`, `222`, `1168`, `19472200`), troca de rota ótima entre níveis em grafos cíclicos, `rec_size != mun_size`, sensibilidade a maiúsculas/minúsculas, rejeição de violações de invariante/entradas inválidas e validação cruzada contra BFS em grade completa materializada (`reference_materialized_bfs`) e Dijkstra linear $O(K^2)$ recursivo independente (`reference_linear_dijkstra_recursive`).

## Como Executar

```sh
cargo run --release -p day12
cargo test -p day12
```
