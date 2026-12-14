# Day 07: Lava Flows

- **Enunciado**: [Advent of Code 2026 — Day 7](https://adventofcode.com/2026/day/7)
- **Implementação**: [`src/main.rs`](src/main.rs)

## Resumo do Problema

A entrada contém pistas de coordenadas 2D envolvendo locais nomeados em maiúsculas, com três tipos de instrução:

- `<LOC> is at x,y`: posição absoluta conhecida.
- `<LOC> is +dx,+dy from <BASE>`: deslocamento relativo a outro local (`LOC = BASE + (dx, dy)`).
- `<LOC> is between <A> and <B>`: ponto médio exato (`2 * LOC = A + B`).

Objetivos:

- **Parte 1**: determinar `"x,y"` do local `SHOVEL` (`PART1_TARGET`, exemplo `"10185,13797"`).
- **Parte 2**: determinar `"x,y"` do local `X` (`PART2_TARGET`), lidando com sistemas acoplados/cíclicos e componentes falsos ou subdeterminados que não afetam `X`.

## Lógica da Solução

### Parte 1 e Parte 2

Um mesmo motor algébrico exato ([`solve_location`](src/main.rs)) resolve ambas as partes, pois as equações de `x` e `y` compartilham exatamente a mesma matriz de coeficientes:

1. **Extração da componente conexa**: [`build_target_component`](src/main.rs) indexa as variáveis e percorre o grafo não direcionado de dependências via BFS a partir do alvo (`SHOVEL` ou `X`), descartando ruídos e ramos desconexos que poderiam conter contradições irrelevantes.
2. **Eliminação Gaussiana racional esparsa até RREF**: cada equação da componente é inserida como uma linha esparsa (`BTreeMap<usize, Rat>`) com termos independentes `(rx, ry)` usando aritmética racional exata reduzida em `i128` (`Rat`).
   - Durante a inserção (`PivotRow`), cada linha é reduzida pelos pivôs existentes e normalizada; se uma equação zerar à esquerda com lado direito não nulo, detecta-se inconsistência.
   - Em seguida, uma substituição regressiva em ordem decrescente de colunas pivô produz a forma escalonada reduzida por linhas (RREF).
3. **Verificação de unicidade e integralidade**: o alvo precisa terminar em uma linha pivô unitária (`terms.len() == 1`), e seus valores racionais `(rx, ry)` devem ter denominador `1` cabendo em `i64` (`Rat::to_exact_i64`).

## Complexidade e Validação

- **Tempo**: $O(E \cdot K \log V)$ típico pela esparsidade das equações na componente conexa do alvo (onde $E$ são as equações da componente e $K$ o número de não-zeros por linha pivô).
- **Espaço**: $O(V + E \cdot K)$ para os pivôs esparsos.
- **Testes**: validam o exemplo do enunciado, deduções reversas, sistemas cíclicos com `between` acoplado, ramos subdeterminados e validação cruzada contra duas referências independentes: DFS forward com memoização (`part1_dfs_reference`) e grafo de potenciais Union-Find com congruência de pontos médios (`solve_via_uf_congruence` / `OffsetUf`).

## Como Executar

```sh
cargo run --release -p day07
cargo test -p day07
```
