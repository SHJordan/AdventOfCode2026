# Day 06: Obscured Airfield

- **Enunciado**: [Advent of Code 2026 — Day 6](https://adventofcode.com/2026/day/6)
- **Implementação**: [`src/main.rs`](src/main.rs)

## Resumo do Problema

A entrada descreve, em linhas `<id>-<vizinho1>,<vizinho2>,...`, um grafo não direcionado de luzes conectadas formando uma grade quadrada $N \times N$ embaralhada.

- **Parte 1**: reconstruir a grade $N \times N$ e descobrir o ID da luz exatamente no centro (`grid[N/2][N/2]`). No exemplo `3x3`, a luz central é `6`.
- **Parte 2**: dadas as coordenadas cartesianas `(x, y)` conhecidas de `3` luzes âncora (`PART2_ANCHORS` para os IDs `1`, `2` e `3`), determinar a orientação (rotação/reflexão e translação) da grade no plano e informar `"x,y"` da luz `2026` (`PART2_TARGET_ID`). No exemplo, a luz `7` vai para `"12,22"`.

## Lógica da Solução

### Parte 1

Em [`validate_grid_shape`](src/main.rs) e [`unfold_grid`](src/main.rs):

1. Valida-se que $|V| = N^2$, $|E| = 2N(N - 1)$ e que os graus dos vértices seguem exatamente a assinatura de uma grade quadrada: `4` cantos de grau `2`, `4(N - 2)` bordas de grau `3` e `(N - 2)^2` nós internos de grau `4`.
2. Fixamos um dos cantos de grau `2` em `(0, 0)` e seus dois vizinhos em `(0, 1)` e `(1, 0)` (a escolha da orientação canônica não altera o centro).
3. As bordas superior (`row = 0`) e esquerda (`col = 0`) são preenchidas de forma única avançando pelo vizinho ainda não alocado com grau $\le 3$.
4. Cada célula interna `(r, c)` ($r, c \ge 1$) é determinada univocamente como o único vizinho comum não alocado de `grid[r - 1][c]` e `grid[r][c - 1]`.
5. Ao final, [`verify_grid_isomorphism`](src/main.rs) confirma que todas as adjacências da grade coincidem exatamente com o grafo original, e `part1` devolve `grid[N / 2][N / 2]`.

### Parte 2

A partir das posições `(r_i, c_i)` das 3 luzes âncora na grade reconstruída e de suas posições reais `(x_i, y_i)`, [`locate_light_after_orientation`](src/main.rs) resolve o sistema linear afim exato em `i128` via regra de Cramer:

- Calcula os vetores base da transformação `(u_x, u_y)` e `(v_x, v_y)` sobre o determinante `det = dr2 * dc3 - dc2 * dr3`.
- Verifica não colinearidade (`det != 0`), ortogonalidade (`ux * vx + uy * vy == 0`), isotropia (`len_u_sq == len_v_sq > 0`) e divisibilidade inteira exata ao projetar o alvo `2026`.

## Complexidade e Validação

- **Tempo**: $O(V \log V)$ para montar e ordenar adjacências e $O(N^2 \log N)$ para reconstruir e verificar a grade (com $V = N^2$).
- **Espaço**: $O(V)$ para listas de adjacência e matriz `N x N`.
- **Testes**: cobrem os exemplos de ambas as partes, todas as 8 simetrias de $D_4$, rotações pitagóricas, escalonamentos, rejeição de grafos não-grade e validação cruzada contra referências independentes (`center_via_bfs_reference`, `orient_via_d4_reference`, `orient_via_corner_bfs_and_d4` e `trilaterate_via_bfs_manhattan`).

## Como Executar

```sh
cargo run --release -p day06
cargo test -p day06
```
