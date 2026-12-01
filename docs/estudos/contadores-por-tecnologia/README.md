<!-- Caminho relativo: docs/estudos/contadores-por-tecnologia/README.md -->

# Contadores 7:3, 15:4 e 31:5 por tecnologia: sem FA por dentro, medidos em ASIC e FPGA

> MT-55 e MT-56, 2026-12-01. Pedido do orientador: otimizar o 7:3 e o 15:4 para ASIC e FPGA, evitando
> o uso interno de FA (contadores 3:2). Os números abaixo saem de `medir.sh` e `tabela.py`,
> nesta pasta, e vão para o painel de custos do dotree como **custos medidos** (GER-12). Com
> um conjunto medido em vigor, o VHDL gerado usa a arquitetura de 7:3 que foi medida
> (VHD-12); ver [Conjuntos do dotree](#conjuntos-do-dotree).

## Resultado

| Tecnologia | 7:3 | 15:4 | 31:5 | HA |
|---|---|---|---|---|
| Padrão do dotree (rede de FA) | 4 $A_{FA}$, 3 $T_{FA}$ | 11, 5 | 26, 9 | 0,5, 0,5 |
| ASIC sky130, rápido | **6,20, 1,69** | 20,80, 3,06 | 46,86, 4,78 | 0,87, 0,52 |
| FPGA com LUT6 (Xilinx) | **2,5, 2** | 7,5, 4 | 18,5, 6 | 1, 1 |
| FPGA com LUT4 (iCE40) | 4, 3 | 11,5, 5 | 27, 7 | 1, 1 |

- **ASIC:** o 7:3 sem FA, por código termômetro, chega a **1,69 $T_{FA}$**. A rede de 4 FA
  custa 3 $T_{FA}$ no modelo, e a mesma rede achatada e sintetizada para atraso chega a 1,91.
  Em troca, o circuito rápido custa 6,2 $A_{FA}$ em vez de 4. Ou seja, no ASIC o contador
  dedicado é mais rápido, mas não é menor: área e atraso ficam em lados opostos.
- **FPGA com LUT6:** é onde o contador dedicado vence nas duas medidas. O 7:3 ocupa
  **5 LUT em 2 níveis**, enquanto a rede de 4 FA, com cada FA como bloco, ocupa 8 LUT em
  3 níveis. Cada saída do 7:3 depende de 7 bits; numa LUT6 isso cabe em duas camadas,
  qualquer que seja a estrutura escrita.
- **FPGA com LUT4:** o 7:3 empata com a rede de FA (4 e 3). O 15:4 e o 31:5 saem um pouco
  maiores que a rede (11,5 contra 11; 27 contra 26), e o 31:5 é mais rápido (7 contra 9).
  Com LUT pequena, o contador quase não traz ganho.
- **No FPGA, o 7:3 descrito só pela função é a melhor base:** o 15:4 e o 31:5 feitos dele
  (`func_15_4`, `func_31_5`) ocupam menos LUTs que os feitos da rede de FA.

## Pergunta e critério

Que custo, em $A_{FA}$ e $T_{FA}$, tem cada célula quando é sintetizada como bloco numa
tecnologia real, e quanto se ganha sem FA por dentro? O critério foi fixado antes de medir:

1. **Mesma régua para todos.** Cada célula é sintetizada sozinha, achatada, e dividida
   pelo FA sintetizado **no mesmo fluxo**: mesmo roteiro do ABC no ASIC, mesma família no
   FPGA. É o modelo do dotree: uma célula é um bloco com área e atraso próprios.
2. **Só entra circuito provado.** Cada variante é provada igual à contagem de uns em
   **todas** as entradas, por equivalência formal (SAT, `miter` e `sat -prove` do Yosys),
   inclusive o 31:5 com $2^{31}$ entradas. Um controle com defeito plantado (o `y1` do
   termômetro trocado) tem de ser recusado, e é.
3. **ASIC, por atraso:** em cada contador fica a estrutura mais rápida, com a área dela.
   **FPGA:** fica o mapeamento com menos LUTs, e o atraso é contado em níveis de LUT.

## As variantes

| Arquivo | O que é |
|---|---|
| `vhdl/counter_7_3.vhd`, `counter_15_4.vhd`, `counter_31_5.vhd` | Os contadores do dotree (ADR 0005): redes de `full_adder`, como o VHDL gerado |
| `vhdl/termo_7_3.vhd` | **7:3 sem FA.** Conta 4 e 3 entradas em código termômetro ($a_k$ = pelo menos $k$ em 1), junta os dois ($t_k = \bigvee_{i+j=k} a_i b_j$) e tira os bits: $y_2 = t_4$, $y_1 = t_2 \bar t_4 + t_6$, $y_0$ = paridade |
| `vhdl/termo_15_4.vhd`, `termo_31_5.vhd` | 15:4 com dois `termo_7_3` e a soma de 3 bits; 31:5 com dois `termo_15_4` e a soma de 4 bits |
| `vhdl/pop_7_3.vhd`, `pop_15_4.vhd`, `pop_31_5.vhd` | Só a função: a soma das entradas. É a referência das provas e a terceira estrutura de partida da síntese |
| `vhdl/func_15_4.vhd`, `func_31_5.vhd` | 15:4 com dois `pop_7_3` e a soma de 3 bits; 31:5 com dois `func_15_4` e a soma de 4 bits |

A ideia do termômetro (empilhar os uns e converter a pilha em binário) é a mesma dos
contadores por empilhamento simétrico de Fritz e Fam (2017), que tira as XOR do caminho
crítico. O `termo_7_3` desta pasta é uma versão simples, escrita para o estudo, e não
reproduz o circuito do artigo. A técnica é objeto da patente US 11.321.049; para um
produto, isso deve ser conferido.

## Método

- **Ferramentas:** Yosys 0.66 com ABC e o plugin GHDL, na imagem pública `hdlc/ghdl:yosys`.
- **ASIC:** biblioteca SkyWater sky130 `sky130_fd_sc_hd`, canto típico (25 °C, 1,8 V),
  copiada do OpenROAD-flow-scripts. A área vem em µm² e o atraso em ps, pelo `stime` do
  ABC. Oito roteiros do ABC (`abc/r1` a `r8`, por área, por atraso, com `dch`, `&nf` e
  `&deepsyn`). As duas tabelas abaixo usam os roteiros representativos: `r4`, por área, e
  `r6`, por atraso com dimensionamento (`upsize`, `dnsize`). Os outros estão em
  `resultados.txt`.
- **FPGA:** `synth_xilinx` (LUT6) e `synth_ice40` (LUT4) com `-abc9` e `-nocarry`. A área
  é o número de LUTs. O atraso é o número de LUTs no caminho mais longo (`ltp`), sem rota.

### ASIC sky130 hd, por atraso (`r6`): FA = 37,54 µm², 282 ps

| Célula | Área (µm²) | Atraso (ps) | $A_{FA}$ | $T_{FA}$ |
|---|---:|---:|---:|---:|
| HA | 32,53 | 146 | 0,87 | 0,52 |
| 7:3 de FA | 222,71 | 539 | 5,93 | 1,91 |
| **7:3 termômetro** | 232,72 | **478** | 6,20 | **1,69** |
| 7:3 só a função | 252,74 | 806 | 6,73 | 2,86 |
| 15:4 de FA | 744,46 | 966 | 19,83 | 3,42 |
| **15:4 com termômetro** | 780,75 | **863** | 20,80 | **3,06** |
| 15:4 só a função | 668,14 | 1490 | 17,80 | 5,28 |
| 31:5 de FA | 1844,27 | 1514 | 49,13 | 5,37 |
| **31:5 com termômetro** | 1759,19 | **1348** | 46,86 | **4,78** |
| 31:5 só a função | 1483,92 | 2068 | 39,53 | 7,33 |

### ASIC sky130 hd, por área (`r4`): FA = 25,02 µm², 415 ps

| Célula | Área (µm²) | Atraso (ps) | $A_{FA}$ | $T_{FA}$ |
|---|---:|---:|---:|---:|
| HA | 15,01 | 203 | 0,60 | 0,49 |
| 7:3 de FA | 126,37 | 825 | 5,05 | 1,99 |
| 7:3 termômetro | 151,40 | 763 | 6,05 | 1,84 |
| 7:3 só a função | 112,61 | 1310 | 4,50 | 3,16 |
| 15:4 de FA | 339,08 | 1598 | 13,55 | 3,85 |
| 15:4 com termômetro | 406,64 | 1219 | 16,25 | 2,94 |
| 31:5 de FA | 843,31 | 2394 | 33,71 | 5,77 |
| 31:5 com termômetro | 949,66 | 2204 | 37,96 | 5,31 |

Por área, nenhum contador achatado fica abaixo da rede de FA com cada FA como bloco (4, 11
e 26 $A_{FA}$). A célula `sky130_fd_sc_hd__fa_1` da biblioteca (20,02 µm², duas saídas) é
ainda menor que o FA mapeado, mas o ABC não mapeia células de duas saídas. **Por área, o
padrão do dotree já é o melhor que este fluxo acha**, e por isso não há um conjunto
"ASIC por área".

### FPGA: LUTs e níveis (FA = 2 LUT, 1 nível nas duas famílias)

| Célula | LUT6: LUTs | níveis | LUT4: LUTs | níveis |
|---|---:|---:|---:|---:|
| HA | 2 | 1 | 2 | 1 |
| 7:3 de FA | **5** | **2** | 10 | 3 |
| 7:3 termômetro | 14 | 3 | 17 | 4 |
| 7:3 só a função | **5** | **2** | **8** | **3** |
| 15:4 de FA | 16 | 4 | 27 | 5 |
| 15:4 com termômetro | 30 | 5 | 45 | 6 |
| **15:4 com 7:3 funcional** | **15** | **4** | **23** | **5** |
| 15:4 só a função | 19 | 5 | 27 | 6 |
| 31:5 de FA | 39 | 6 | 59 | 7 |
| 31:5 com termômetro | 63 | 7 | 98 | 8 |
| **31:5 com 7:3 funcional** | **37** | **6** | **54** | **7** |
| 31:5 só a função | 47 | 7 | 62 | 8 |

O `func_31_5` na LUT6 usa ainda uma célula `MUXF7` (junta duas LUT6), que não entra na
contagem de LUTs. No FPGA, o mapeador de LUTs refaz a lógica e a estrutura escrita importa pouco. O
termômetro, bom no ASIC, sai **pior** em LUTs, porque abre funções que a LUT já cobre
inteiras. Cada tecnologia pede uma descrição própria.

## Conjuntos do dotree

Cada conjunto usa **uma** arquitetura de 7:3, e o 15:4 e o 31:5 são feitos dela, como no VHDL
que o dotree gera com aquele conjunto (VHD-12). Os valores, em $A_{FA}$ e $T_{FA}$, são as
últimas linhas de `python3 -I tabela.py resultados.txt`. Todos os conjuntos põem o FA em
1 e 1, porque tudo é dividido por ele.

| Conjunto | Arquitetura do `counter_7_3` no VHDL | HA | 7:3 | 15:4 | 31:5 |
|---|---|---|---|---|---|
| Padrão (spec 00) | rede de 4 FA | 0,5, 0,5 | 4, 3 | 11, 5 | 26, 9 |
| [`asicSky130`](#asicsky130) | `termometro`, sem FA | 0,87, 0,52 | 6,2, 1,69 | 20,8, 3,06 | 46,86, 4,78 |
| [`fpgaLut6`](#fpgalut6) | `funcional`, só a soma | 1, 1 | 2,5, 2 | 7,5, 4 | 18,5, 6 |
| [`fpgaLut4`](#fpgalut4) | `funcional`, só a soma | 1, 1 | 4, 3 | 11,5, 5 | 27, 7 |

### asicSky130

"ASIC sky130, rápido" no painel. Biblioteca `sky130_fd_sc_hd`, canto típico, Yosys e ABC
com o roteiro `r6` (mapeamento por atraso e dimensionamento). O FA mede 37,54 µm² e 282 ps;
cada célula é dividida por ele. O 7:3 é o `termo_7_3`, a estrutura mais rápida nos três
contadores. Por área, o padrão já é o melhor deste fluxo.

### fpgaLut6

"FPGA com LUT6" no painel. `synth_xilinx -abc9 -nocarry`. A área é o número de LUTs e o
atraso o número de LUTs no caminho mais longo, e o FA ocupa 2 LUTs em 1 nível. O 7:3 é o
`pop_7_3` (só a soma), com o 15:4 e o 31:5 feitos dele.

### fpgaLut4

"FPGA com LUT4" no painel. `synth_ice40 -abc9 -nocarry`, com as mesmas medidas da LUT6. O
FA também ocupa 2 LUTs em 1 nível. A arquitetura do 7:3 é a mesma da LUT6.

### Prova do VHDL gerado

Os casos de referência `c73_asic`, `c154_asic`, `c315_asic`, `c73_lut6` a `c315_lut6` e
`c73_lut4` a `c315_lut4` (`app/core/examples/vhdl_referencia.rs`) acertam todas as entradas
no GHDL e no ModelSim ASE 10.1d, sem avisos. O `c73_asic_quebrado` (o `y1` do termômetro
errado) erra 56 de 128 e é acusado.

## Limites

- **A célula é medida sozinha.** Numa árvore inteira achatada, a síntese também comprime
  as redes de FA, e o ganho do contador dedicado tende a ser menor que o desta tabela.
- **Atraso de FPGA sem rota:** contar níveis de LUT ignora o roteamento e a cadeia de
  *carry*, desligada de propósito (`-nocarry`). Contadores generalizados (GPC) que usam a
  cadeia de *carry* ficam para outro estudo.
- **Um canto e um fluxo:** sky130 típico, com o ABC sem restrição de carga de saída. Outra
  biblioteca, outro canto ou uma ferramenta comercial dão outros números. Por isso o
  método é reproduzível e os números ficam como **um** conjunto medido, não como verdade.
- **O VHDL segue o conjunto, não os valores.** Com o padrão ou com custos digitados, o
  `counter_7_3` é a rede de FA. Só um conjunto medido em vigor troca a arquitetura. Se um
  valor do conjunto for editado, os custos passam a ser personalizados e o VHDL volta à
  rede de FA.

## Para reproduzir

Na raiz do repositório (a biblioteca, com 12 MB, fica fora do git):

```bash
E=docs/estudos/contadores-por-tecnologia
curl -sSL -o "$E/sky130_hd_tt.lib" https://raw.githubusercontent.com/The-OpenROAD-Project/OpenROAD-flow-scripts/master/flow/platforms/sky130hd/lib/sky130_fd_sc_hd__tt_025C_1v80.lib
docker run --rm -v "$PWD/$E:/e" hdlc/ghdl:yosys bash /e/medir.sh > "$E/resultados.txt"
python3 -I "$E/tabela.py" "$E/resultados.txt"
```

Leva cerca de 35 s. As 6 provas saem `ok` e o controle sai `FALHOU`.

## Referências

- B. Parhami, *Computer Arithmetic: Algorithms and Hardware Designs*, 2ª ed., Oxford
  University Press, 2010, cap. 8 (contadores paralelos e árvores de adição de vários
  operandos).
- C. Fritz e A. T. Fam, "Fast Binary Counters Based on Symmetric Stacking", *IEEE
  Transactions on VLSI Systems*, v. 25, n. 10, p. 2971–2975, 2017,
  doi:10.1109/TVLSI.2017.2723475.
- SkyWater Technology e Google, *SKY130 PDK*, biblioteca `sky130_fd_sc_hd` (Apache 2.0).
- C. Wolf *et al.*, *Yosys Open SYnthesis Suite*; Berkeley Logic Synthesis Group, *ABC: A
  System for Sequential Synthesis and Verification*.
