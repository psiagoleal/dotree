<!-- Caminho relativo: docs/adr/0006-custos-medidos-por-sintese-aberta.md -->

# ADR 0006: Custos de tecnologia medidos por síntese aberta, não informados

- **Status:** Accepted
- **Data:** 2026-12-01
- **Decisores:** Iago Leal
- **Tags:** custos, células, ASIC, FPGA, reprodutibilidade

## Contexto

Desde a v0.3, o dotree mede área e atraso em $A_{FA}$ e $T_{FA}$. O padrão vem da rede de FA
(spec 00), e cada custo pode ser trocado (GER-12). Faltavam números de tecnologia real.
O orientador pediu contadores 7:3 e 15:4 otimizados para ASIC e para FPGA, sem FA por
dentro, e esperava-se dele os custos. Inventar números não é aceitável. Copiar números de
material de curso também não (ADR 0004).

## Alternativas consideradas

| Alternativa | Por que não |
|---|---|
| Valores de artigos | Cada artigo usa uma biblioteca, um canto e uma métrica. Misturá-los não dá uma régua comum, e o aluno não consegue refazer a conta. |
| Ferramentas comerciais (Vivado, Design Compiler) | Licença, instalação pesada e resultado que um leitor externo não reproduz. |
| Esperar números do orientador | O prazo é 03/12, e a resposta pediu justamente que o trabalho fosse feito. |

## Decisão

Os custos de tecnologia do dotree são **medidos** por síntese aberta, com um método
versionado em `docs/estudos/contadores-por-tecnologia`:

- Yosys, ABC e GHDL na imagem pública `hdlc/ghdl:yosys`;
- ASIC na biblioteca SkyWater sky130 `sky130_fd_sc_hd`, canto típico;
- FPGA em LUT6 (Xilinx) e LUT4 (iCE40);
- cada célula sintetizada sozinha e dividida pelo FA do mesmo fluxo.

Só entra um circuito provado igual à contagem em todas as entradas, por equivalência
formal, e a prova tem um controle com defeito plantado.

O painel de custos ganha três conjuntos medidos (ASIC sky130 rápido, FPGA com LUT6, FPGA
com LUT4), aplicados por botão. O padrão continua sendo a rede de FA.

O VHDL gerado não muda. O `counter_7_3` sem FA (`termo_7_3`) fica no estudo, provado, como
alternativa.

## Consequências

- **Impacto positivo:**
  - qualquer pessoa refaz os números em cerca de 35 s;
  - o aluno vê que o mesmo contador custa diferente em cada tecnologia: mais rápido e maior
    no ASIC, menor e mais rápido na LUT6, sem ganho na LUT4;
  - o otimizador trabalha com esses custos sem mudança.
- **Impacto negativo:**
  - os números valem para um fluxo e um canto, sem roteamento no FPGA;
  - a célula é medida sozinha.
- **Trade-offs aceitos:**
  - o ASIC tem só o conjunto por atraso, porque por área a rede de FA já é o melhor que o
    fluxo achou;
  - no FPGA, o atraso é contado em níveis de LUT.

## Diretriz de Conformidade de Código

- Proibido: pôr no app um custo de tecnologia que não saia de `medir.sh` e `tabela.py`, ou
  de outro método versionado e reproduzível.
- Obrigatório:
  - mudar um conjunto medido junto com `resultados.txt`, a tabela do estudo e o teste
    `MEASURED_COSTS` de `app/web/src/lib/costs.spec.ts`;
  - toda variante de contador do estudo passa pela prova formal.

> Qualquer desvio desta regra viola as diretrizes de conformidade arquitetural do projeto
> e deve ser reportado para revisão antes de prosseguir.
