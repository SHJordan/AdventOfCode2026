# Day 08: Word Pass

- **Enunciado**: [Advent of Code 2026 — Day 8](https://adventofcode.com/2026/day/8)
- **Implementação**: [`src/main.rs`](src/main.rs)

## Resumo do Problema

Dada uma string inicial `Seed` de comprimento $L_0$, estendemos a sequência iterativamente: no passo $n \ge 1$ (1-based), tomamos a fatia de comprimento $n$ em `[n - 1 .. 2n - 1]` (0-based), invertemos sua ordem e concatenamos ao final da string.

- **Parte 1**: extrair a senha de tamanho `Password length` começando na posição 1-based `Password start` (no exemplo, `Seed: abcde`, início `60`, tamanho `8` resulta em `"dceacbed"`).
- **Parte 2**: deslocar `Password start` em `100_000_000_000_000` ($10^{14}$, `PART2_START_OFFSET`) e extrair a nova senha (no exemplo: `"edebcaac"`).

## Lógica da Solução

### Parte 1 e Parte 2

Como o comprimento no passo $n$ cresce quadraticamente, materializar a string na Parte 2 ($\sim 10^{14}$ caracteres) é inviável. Em [`char_at`](src/main.rs), invertemos a transformação diretamente em $O(\log \log \text{idx})$ por caractere:

1. **Comprimento fechado por passo**: antes do passo $n$, a string já tem $L_{n-1} = L_0 + \frac{n(n - 1)}{2}$ caracteres; ao final do passo $n$, tem $L_n = L_0 + \frac{n(n + 1)}{2}$.
2. **Descoberta do passo em $O(1)$**: para qualquer índice 0-based `idx >= L_0`, seja $d = \text{idx} - L_0$. O único passo $n \ge 1$ tal que $\frac{n(n - 1)}{2} \le d < \frac{n(n + 1)}{2}$ é calculado exatamente com raiz inteira (`u128::isqrt`):
   $$n = \left\lfloor \frac{\lfloor \sqrt{8d + 1} \rfloor + 1}{2} \right\rfloor$$
3. **Mapeamento reverso**: dentro do bloco anexado no passo $n$, o deslocamento é $\text{offset} = d - \frac{n(n - 1)}{2}$. Como o bloco é a reversão de `[n - 1 .. 2n - 1]`, o índice de origem na string anterior é:
   $$\text{source} = (2n - 2) - \text{offset}$$
4. Como $n = \Theta(\sqrt{\text{idx}})$, cada passo do `while idx >= seed_len` aplica aproximadamente uma raiz quadrada ao índice — exigindo apenas cerca de 6 iterações mesmo para $\text{idx} \approx 10^{14}$ — até cair dentro de `seed`.

## Complexidade e Validação

- **Tempo**: $O(P \cdot \log \log S)$, onde $P$ é `password_length` e $S$ é `password_start`.
- **Espaço**: $O(L_0 + P)$ para o `seed` e a string de saída.
- **Testes**: verificam os 11 passos e senhas do exemplo nas Partes 1 e 2 (`"dceacbed"` e `"edebcaac"`), índices enormes ($10^{18}$), sementes curtas e rejeição de entradas inválidas, além de validação cruzada contra simulação direta (`part1_forward_reference`) e busca binária/exponencial (`part2_bsearch_reference`).

## Como Executar

```sh
cargo run --release -p day08
cargo test -p day08
```
