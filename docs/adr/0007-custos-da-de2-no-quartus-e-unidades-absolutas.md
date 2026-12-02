<!-- Caminho relativo: docs/adr/0007-custos-da-de2-no-quartus-e-unidades-absolutas.md -->

# ADR 0007: Custos da DE2 medidos no Quartus, e custos em unidades absolutas

- **Status:** Accepted
- **Data:** 2026-12-01
- **Decisores:** Iago Leal
- **Tags:** custos, FPGA, DE2, Quartus, unidades

## Contexto

A ADR 0006 mediu os custos por síntese aberta e recusou ferramentas comerciais, porque um
leitor externo não as reproduz. O orientador pediu, depois, duas coisas:

- custos da placa da disciplina, a DE2 (Cyclone II EP2C35F672C6), medidos no Quartus, que é
  a ferramenta usada nela;
- custos em unidades absolutas, além das relativas ao FA: atraso em nanossegundos e área em
  quantidade de portas lógicas, como na resposta da síntese do próprio Quartus.

Ele também estranhou o HA com a mesma área e o mesmo atraso do FA, como nos conjuntos de
FPGA.

## Alternativas consideradas

| Alternativa | Por que não |
|---|---|
| Atraso de pino a pino, como o relatório padrão do Quartus | Os *buffers* e o roteamento até os pinos pesam mais que a célula: o FA leva 9,29 ns e o HA 5,42 só pela posição dos pinos. Somar células assim não faz sentido. Esse número fica no estudo, ao lado. |
| Converter as unidades no app (A_FA vezes a área do FA) | Exige uma escala por conjunto e arredonda duas vezes. Guardar os valores na unidade em que foram medidos é mais simples e mais fiel. |
| Usar tabelas de terceiros | Sem método versionado nem fonte pública (ADR 0004). |

## Decisão

1. **A DE2 é medida no Quartus II 13.0 Web Edition**, uma exceção à preferência da ADR
   0006 por ferramentas abertas. A versão é gratuita, não pede licença, roda em Linux e
   Windows, e é a última com o Cyclone II. O método fica versionado em `quartus.sh`. Cada
   célula é compilada com as opções padrão e entre registradores. O atraso é o pior
   caminho de registrador a registrador, no modelo lento, e fica a mediana de três
   sementes do *fitter*. A prova formal dos VHDL continua sendo a do `medir.sh`, com os
   mesmos arquivos.
2. **Os custos podem ter unidades** (`Costs.units`): sem elas, centésimos de $A_{FA}$ e
   $T_{FA}$, como antes; com elas, centésimos de portas lógicas de 2 entradas ou de
   elementos lógicos (LE), e de ns. As métricas continuam sendo somas, na mesma unidade. O
   teto passa de 100 para 10 000 nas unidades absolutas.
3. **O conjunto `quartusDe2` fica em LE e ns**, com o FA medido (2 LE, 0,86 ns), e usa o
   7:3 `funcional`, como os conjuntos de LUT.
4. **O HA igual ao FA no FPGA é medido, não suposto**, e o estudo mostra também a contagem
   de portas (HA com 2, FA com 5) e as portas equivalentes do ASIC (área dividida pela do
   NAND2).

## Consequências

- **Impacto positivo:**
  - o aluno vê os custos da placa que usa, nas unidades do relatório do Quartus;
  - os valores livres podem ser digitados em portas ou LE e ns;
  - a pergunta sobre o HA tem resposta medida em três réguas.
- **Impacto negativo:**
  - refazer a DE2 exige instalar o Quartus II 13.0 (cerca de 45 min de medida);
  - o atraso de uma célula pequena varia até 38% entre sementes;
  - 0,858 ns vira 0,86 ns, porque os custos ficam em centésimos.
- **Trade-offs aceitos:**
  - trocar a unidade no painel não converte os valores: o usuário digita os de cada célula;
  - os conjuntos relativos continuam como estão.

## Diretriz de Conformidade de Código

- Proibido: pôr no app um custo da DE2 que não saia de `quartus.sh` e `tabela.py`, ou um
  conjunto em unidades absolutas sem dizer as unidades.
- Obrigatório:
  - mudar o conjunto `quartusDe2` junto com `resultados-quartus.txt`, a tabela do estudo,
    `CostProfile::costs`, o teste `cost_profiles` e o `MEASURED_COSTS` da web;
  - toda área e todo atraso mostrados levam a unidade dos custos em vigor.

> Qualquer desvio desta regra viola as diretrizes de conformidade arquitetural do projeto
> e deve ser reportado para revisão antes de prosseguir.
