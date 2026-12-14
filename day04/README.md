# Day 04: Perilous Pier

- **Enunciado**: [Advent of Code 2026 — Day 4](https://adventofcode.com/2026/day/4)
- **Implementação**: [`src/main.rs`](src/main.rs)

## Resumo do Problema

A entrada traz códigos de barras danificados formados pelas `6` cores (`r`, `o`, `y`, `g`, `b`, `v`) e caracteres curinga `?` (células ilegíveis). Cada código foi impresso repetindo ciclicamente uma sequência mínima de $P$ instruções.

- **Parte 1**: para cada linha (código de barras independente), encontrar o menor comprimento de período $P \ge 1$ compatível com todas as cores visíveis e somar os resultados (exemplo: `16`).
- **Parte 2**: concatenar todas as linhas em um único código de barras contínuo e determinar o menor período $P$ compatível com o código completo (exemplo: `16`).

## Lógica da Solução

### Parte 1 e Parte 2

Um código de comprimento $L$ pode ser gerado por um ciclo de tamanho $P$ se, e somente se, todas as células conhecidas que caem na mesma classe residual módulo $P$ forem idênticas:

1. Em [`Barcode::has_period`](src/main.rs), para um candidato $P$, só é preciso testar deslocamentos `offset` em `0..min(P, L - P)` (posições $\ge L - P$ têm no máximo um elemento na sua classe e nunca geram conflito).
2. Para cada `offset`, percorremos `offset`, `offset + P`, `offset + 2P`, ... ignorando `None` (`?`) e verificando se todas as cores conhecidas coincidem com a primeira encontrada; ao primeiro conflito, retornamos `false`.
3. [`Barcode::min_instructions`](src/main.rs) testa $P = 1, 2, \dots, L$ em ordem crescente e devolve o primeiro válido.
4. `part1` soma `min_instructions` linha a linha (`parse_barcodes`), enquanto `part2` concatena todos os caracteres válidos ignorando espaços e quebras de linha (`Barcode::parse_concatenated`) e aplica o mesmo algoritmo.

## Complexidade e Validação

- **Tempo**: $O(L^2)$ no pior caso por código de barras (com saída antecipada a cada conflito; na prática próximo de linear quando o período é pequeno).
- **Espaço**: $O(L)$ para armazenar `Vec<Option<Color>>`.
- **Testes**: verificam os exemplos do enunciado para Parte 1 e Parte 2, conflitos não adjacentes separados por `?`, CRLF, erros para caracteres inválidos e validação cruzada contra `naive_min_instructions` e reconstrução explícita do ciclo (`build_witness`).

## Como Executar

```sh
cargo run --release -p day04
cargo test -p day04
```
