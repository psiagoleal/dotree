<!-- Caminho relativo: docs/estudos/contadores-por-tecnologia/README.md -->

# Contadores 7:3, 15:4 e 31:5 por tecnologia: sem FA por dentro, medidos em ASIC e FPGA

> MT-55 a MT-57, 2026-12-01. Pedido do orientador: otimizar o 7:3 e o 15:4 para ASIC e FPGA,
> evitando o uso interno de FA (contadores 3:2), e medir também na placa DE2 com o Quartus.
> Os números abaixo saem de `medir.sh`, `quartus.sh` e `tabela.py`, nesta pasta, e vão para
> o painel de custos do dotree como **custos medidos** (GER-12). Com um conjunto medido em
> vigor, o VHDL gerado usa a arquitetura de 7:3 que foi medida (VHD-12); ver
> [Conjuntos do dotree](#conjuntos-do-dotree).

## Resultado

| Tecnologia | 7:3 | 15:4 | 31:5 | HA |
|---|---|---|---|---|
| Padrão do dotree (rede de FA) | 4 $A_{FA}$, 3 $T_{FA}$ | 11, 5 | 26, 9 | 0,5, 0,5 |
| ASIC sky130, rápido | **6,20, 1,69** | 20,80, 3,06 | 46,86, 4,78 | 0,87, 0,52 |
| FPGA com LUT6 (Xilinx) | **2,5, 2** | 7,5, 4 | 18,5, 6 | 1, 1 |
| FPGA com LUT4 (iCE40) | 4, 3 | 11,5, 5 | 27, 7 | 1, 1 |
| Quartus, DE2 (Cyclone II), em $A_{FA}$ e $T_{FA}$ | 4, 3,24 | 11, 5,29 | 27,5, 6,64 | 1, 1 |
| Quartus, DE2, em LE e ns | 8 LE, 2,78 ns | 22, 4,54 | 55, 5,70 | 2, 0,86 |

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
- **DE2 no Quartus:** o Cyclone II tem LUT de 4 entradas, e o resultado lembra o da LUT4. O
  7:3 sozinho não ganha da rede de FA: a própria rede, que o Quartus achata, sai mais rápida
  (2,35 contra 2,78 ns). O ganho aparece no 15:4 e no 31:5 feitos do 7:3 funcional, com a
  mesma área da rede e 12% e 23% menos atraso (4,54 contra 5,14 ns; 5,70 contra 7,38 ns).
- **O HA custa o mesmo que o FA em FPGA, e isso é medido.** Numa LUT, o HA e o FA ocupam
  uma LUT por saída e um nível; na DE2, 2 LE e 0,86 ns cada. Contando portas lógicas, os dois
  se separam: o HA tem 2 portas e o FA tem 5 (0,4 $A_{FA}$). No ASIC sky130, o HA mede 0,87
  $A_{FA}$ e 0,52 $T_{FA}$. O padrão do dotree (0,5 e 0,5) fica perto da contagem de portas.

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
- **DE2 (MT-57):** Quartus II 13.0 Web Edition, a última versão com o Cyclone II, no
  EP2C35F672C6 da placa, com as opções padrão. Cada célula é compilada duas vezes:
  - **sozinha, como topo**, para a área em LEs e o atraso de pino a pino (`report_path` de
    qualquer entrada a qualquer saída), que soma os *buffers* e o roteamento até os pinos;
  - **entre registradores**, um na entrada e um na saída de cada sinal, para o atraso da
    célula: o pior caminho da saída de um registrador à entrada do outro, sem o tempo de
    saída nem o de preparo.

  O app usa o atraso entre registradores, porque somar células só faz sentido sem os
  pinos. O posicionamento muda com a semente do *fitter*, e o atraso com ele (até 38%):
  cada compilação é repetida com as sementes 1, 2 e 3, e fica a mediana. O atraso é o do
  modelo lento (pior caso) do TimeQuest.
- **Portas lógicas (MT-57):** a mesma síntese mapeada numa biblioteca mínima, `portas.lib`,
  com portas de 2 entradas (AND, OR, XOR e as negadas) de área 1 e o inversor à parte. O
  `&deepsyn` do ABC acha o menor número no FA, no HA e no 7:3; nas células maiores, passa
  de 10 minutos, e elas ficam de fora. No ASIC, a área também sai em **portas
  equivalentes**: a área dividida pela do NAND2 da sky130 (3,7536 µm²), a unidade usual de
  área em ASIC.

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

### DE2 no Quartus II 13.0 (FA = 2 LE, 0,858 ns entre registradores, 9,29 ns de pino a pino)

Mediana das sementes 1, 2 e 3, com a faixa entre parênteses.

| Célula | LEs | Célula (ns) | Pino a pino (ns) | $A_{FA}$ | $T_{FA}$ |
|---|---:|---:|---:|---:|---:|
| HA | 2 | 0,857 | 5,424 | 1 | 1 |
| **7:3 de FA** | 8 | **2,346** (2,114–2,860) | 10,527 | 4 | **2,73** |
| 7:3 termômetro | 15 | 2,910 (2,826–3,912) | 11,290 | 7,5 | 3,39 |
| 7:3 só a função | 8 | 2,784 (2,514–3,134) | 10,867 | 4 | 3,24 |
| 15:4 de FA | 22 | 5,135 (4,858–6,246) | 14,014 | 11 | 5,98 |
| 15:4 com termômetro | 36 | 4,536 (4,231–4,636) | 14,629 | 18 | 5,29 |
| **15:4 com 7:3 funcional** | **22** | **4,536** (4,137–5,271) | 12,922 | 11 | **5,29** |
| 15:4 só a função | 25 | 5,234 (4,342–5,743) | 13,079 | 12,5 | 6,10 |
| 31:5 de FA | 53 | 7,382 (6,135–8,166) | 16,089 | 26,5 | 8,60 |
| 31:5 com termômetro | 78 | 6,462 (6,436–8,565) | 15,708 | 39 | 7,53 |
| **31:5 com 7:3 funcional** | **55** | **5,698** (5,283–6,487) | 14,957 | 27,5 | **6,64** |
| 31:5 só a função | 61 | 7,491 (6,673–7,965) | 16,274 | 30,5 | 8,73 |

De pino a pino, o FA leva 9,29 ns e o HA 5,42: a diferença é a posição dos pinos, que pesa
mais que a célula (0,86 ns). Por isso essa coluna não serve para somar células, e o 7:3
parece custar só 1,13 FA. Ela fica na tabela porque é o número que o relatório do Quartus
mostra para um projeto sem registradores.

### Portas lógicas de 2 entradas

| Célula | Portas | Inversores | $A_{FA}$ |
|---|---:|---:|---:|
| FA | 5 | 1 | 1 |
| HA | 2 | 0 | 0,4 |
| 7:3 de FA | 20 | 2 | 4 |
| 7:3 termômetro | 20 | 4 | 4 |
| 7:3 só a função | 20 | 0 | 4 |

Em portas, as três descrições do 7:3 chegam ao mesmo número, que é o de 4 FA: sem a
tecnologia, nenhuma tem vantagem de área.

### ASIC sky130 hd, por atraso (`r6`), em portas equivalentes e ns

| Célula | Portas equivalentes | Atraso (ns) |
|---|---:|---:|
| FA | 10,0 | 0,282 |
| HA | 8,7 | 0,146 |
| 7:3 termômetro | 62,0 | 0,478 |
| 15:4 com termômetro | 208,0 | 0,863 |
| 31:5 com termômetro | 468,7 | 1,348 |

O `func_31_5` na LUT6 usa ainda uma célula `MUXF7` (junta duas LUT6), que não entra na
contagem de LUTs. No FPGA, o mapeador de LUTs refaz a lógica e a estrutura escrita importa pouco. O
termômetro, bom no ASIC, sai **pior** em LUTs, porque abre funções que a LUT já cobre
inteiras. Cada tecnologia pede uma descrição própria.

## Conjuntos do dotree

Cada conjunto usa **uma** arquitetura de 7:3, e o 15:4 e o 31:5 são feitos dela, como no VHDL
que o dotree gera com aquele conjunto (VHD-12). Os valores são as linhas de conjuntos de
`python3 -I tabela.py resultados.txt resultados-quartus.txt`. Os conjuntos relativos, em
$A_{FA}$ e $T_{FA}$, põem o FA em 1 e 1, porque tudo é dividido por ele. O da DE2 fica em
LE e ns, como o relatório do Quartus, com o FA medido (MT-58).

| Conjunto | Arquitetura do `counter_7_3` no VHDL | HA | 7:3 | 15:4 | 31:5 |
|---|---|---|---|---|---|
| Padrão (spec 00) | rede de 4 FA | 0,5, 0,5 | 4, 3 | 11, 5 | 26, 9 |
| [`asicSky130`](#asicsky130) | `termometro`, sem FA | 0,87, 0,52 | 6,2, 1,69 | 20,8, 3,06 | 46,86, 4,78 |
| [`fpgaLut6`](#fpgalut6) | `funcional`, só a soma | 1, 1 | 2,5, 2 | 7,5, 4 | 18,5, 6 |
| [`fpgaLut4`](#fpgalut4) | `funcional`, só a soma | 1, 1 | 4, 3 | 11,5, 5 | 27, 7 |
| [`quartusDe2`](#quartusde2) | `funcional`, só a soma | 2 LE, 0,86 ns (FA também) | 8, 2,78 | 22, 4,54 | 55, 5,70 |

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

### quartusDe2

"Quartus, DE2" no painel. Cyclone II EP2C35F672C6 no Quartus II 13.0 Web Edition, com as
opções padrão, atraso entre registradores, mediana de três sementes. O FA mede 2 LE e
0,86 ns, e o HA também. O 7:3 é o `pop_7_3` (só a soma), com o 15:4 e o 31:5 feitos dele:
com a mesma área da rede de FA, são os mais rápidos. Sozinho, o 7:3 funcional (2,78 ns)
perde para a rede de FA (3 FA em série, 2,58 ns no modelo do dotree), e o otimizador vê
isso. Os valores ficam em centésimos de LE e de ns, então o atraso de 0,858 ns vira 0,86.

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
- **DE2 com uma placa e uma versão:** os números são do Quartus II 13.0 com as opções
  padrão e três sementes. Outra versão, outras opções ou um projeto inteiro (em que o
  *fitter* junta células) dão outros números. O atraso de uma célula pequena varia até 38%
  entre sementes.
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

Leva cerca de 1 min. As 8 provas saem `ok` e o controle sai `FALHOU`. A área e o atraso não
mudam de uma rodada para outra, com uma exceção: o roteiro `r8` e a contagem de portas usam
o `&deepsyn`, que tem limite de tempo, e numa máquina mais lenta ou ocupada podem achar
outra coisa. Nenhum dos dois entra num conjunto.

A DE2 precisa do Quartus II 13.0 Web Edition instalado (gratuito, sem licença, para Linux e
Windows; `QUARTUS13` aponta o diretório `bin` dele) e leva cerca de 45 min:

```bash
bash "$E/quartus.sh" > "$E/resultados-quartus.txt"
python3 -I "$E/tabela.py" "$E/resultados.txt" "$E/resultados-quartus.txt"
```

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
- Altera, *Quartus II Web Edition*, versão 13.0, 2013, e *Cyclone II Device Handbook*
  (o elemento lógico com LUT de 4 entradas).
- Terasic, *DE2 Development and Education Board*, com o Cyclone II EP2C35F672C6.
