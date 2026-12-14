# Day 11: Sprawling Warehouse

- **Enunciado**: [Advent of Code 2026 — Day 11](https://adventofcode.com/2026/day/11)
- **Implementação**: [`src/main.rs`](src/main.rs)

## Resumo do Problema

A entrada é um programa linear sobre um único acumulador inteiro `acc`, onde cada linha executa `acc = acc + X` ou `acc = X - acc`, opcionalmente sob a condição `if acc < Y` ou `if acc > Y`.

- **Parte 1**: executar o programa do início ao fim partindo de `acc = 2026` (`TARGET_ITEM_ID`) e retornar o valor final de `acc` (exemplo: `3545`).
- **Parte 2**: contar quantos valores inteiros iniciais distintos $x \in \mathbb{Z}$ (incluindo negativos) produzem exatamente `acc = 2026` ao término do programa (no exemplo, são `40` valores entre `412` e `507`).

## Lógica da Solução

### Parte 1

[`parse_instructions`](src/main.rs) converte cada linha em [`Instruction`](src/main.rs) (`Op::Add(i128)` / `Op::SubFrom(i128)` e `Condition { op: CmpOp::Lt | CmpOp::Gt, threshold }`), e [`execute_program`](src/main.rs) simula sequencialmente em `i128` com verificação de overflow.

### Parte 2

Como o domínio inicial é todo $\mathbb{Z}$ (infinito) e operações `X - acc` e desvios condicionais dobram e refletem intervalos, [`forward_multiplicity_segments`](src/main.rs) acompanha exatamente a função de multiplicidade constante por partes $m(y) = |\{x \in \mathbb{Z} : F(x) = y\}|$:

1. **Representação por segmentos fechados**: começamos com um único intervalo `Segment { lo: Bound::NegInf, hi: Bound::PosInf, count: 1 }`.
2. **Propagação por instrução** ([`step_segments`](src/main.rs)):
   - Se há condição `< Y` ou `> Y`, cada segmento é particionado no limiar em ramo verdadeiro e ramo falso (com igualdade caindo sempre no ramo falso).
   - No ramo verdadeiro (ou em instruções incondicionais), [`apply_op_to_bounds`](src/main.rs) translada `[lo, hi]` em `+X` ou reflete para `[X - hi, X - lo]`, invertendo `NegInf` e `PosInf`.
3. **Varredura linear (*sweep line*)** ([`merge_pieces`](src/main.rs)): os segmentos resultantes (que podem se sobrepor) são convertidos em eventos de abertura `Delta::Add` e fechamento `Delta::Sub` em `hi + 1`. Os eventos são ordenados processando `Sub` antes de `Add` na mesma coordenada (evitando overflow transitório de `u128`), gerando segmentos disjuntos e fundindo vizinhos adjacentes de mesma multiplicidade.
4. **Consulta final**: [`lookup_multiplicity`](src/main.rs) faz busca binária (`partition_point`) nos segmentos finais para ler a contagem em `2026`.

## Complexidade e Validação

- **Tempo**: $O(L^2 \log L)$ no pior caso, onde $L$ é o número de instruções (cada instrução adiciona no máximo $O(1)$ pontos de quebra aos segmentos).
- **Espaço**: $O(L)$ para a lista ordenada de segmentos disjuntos.
- **Testes**: verificam microexemplos e o exemplo completo nas duas partes (`3545` e `40`), igualdade estrita no limiar, valores negativos, detecção de overflow/underflow e validação cruzada contra `reference_eval` e um solver independente por inversão regressiva de intervalos + *meet-in-the-middle* (`backward_preimage_intervals`).

## Como Executar

```sh
cargo run --release -p day11
cargo test -p day11
```
