<!-- Caminho relativo: docs/plano-pos-v0.1.md -->

# Plano depois da v0.1 — escala, placa e capítulos 4 a 12 do Parhami

> **Plano, não spec.** Registra pedidos levantados ao usar o dotree com multiplicadores
> grandes (64 × 64 numa placa DE2), com a avaliação de cada um e uma ordem
> proposta. Nada aqui muda o escopo da v0.1 sem decisão do autor; cada ticket só começa
> depois que a spec correspondente for atualizada e aprovada (`spec-como-contrato`).
> Avaliação feita em 2026-11-05 sobre o código do commit `e0bad41`. Os pedidos P9 a P21,
> sobre os capítulos 4 a 12 do Parhami, foram avaliados em 2026-11-06 sobre o commit
> `9f07dd2` (ver [Capítulos 4 a 12](#capítulos-4-a-12-do-parhami)).

## Decisões do autor (2026-11-05)

- Ordem proposta aprovada. Todos os pedidos entram no plano, inclusive os grandes.
- **MT-19** entra junto com o MT-16, antes da v0.1.0.
- **MT-20** (aplicar a solução): implementar. A adequação didática é reavaliada depois do
  uso; a spec 03 passa a permitir a substituição do circuito pela solução, contada como
  ajuda.
- **MT-22** (placa): seguir as portas que o FPGAEmuWeb já mapeia por padrão, em vez de uma
  tabela de pinos própria. Conferido no código público do emulador (lido para entender o
  comportamento; o repositório não declara licença, então nada dele é copiado):
  - a entidade de topo é lida até `end entity;` ou `end <nome>;`;
  - cada `component X is` do topo puxa o arquivo `X.vhd`;
  - portas com estes nomes ligam-se sozinhas à placa emulada: `CLOCK_50`, `CLK_500Hz`,
    `CLK_1Hz`, `CLK_10Hz`, `KEY` (4 bits), `SW` (18), `LEDR` (18), `HEX0` a `HEX7` (7 cada,
    ativos em 0);
  - os pinos reais da DE2 para o `.qsf` vêm do manual da placa, conferidos contra o
    arquivo de pinos distribuído com ela (que fica fora do repositório).
- **MT-27** (blocos hierárquicos): escrever a ADR antes do código.

## Decisões do autor (2026-11-06)

- **v0.2:** MT-20, MT-21, MT-22, MT-28, MT-29, MT-30 e MT-38 (versão mínima); MT-31 se
  der tempo. Entregável: *tag* `v0.2.0` e demonstração no FPGAEmuWeb. O relatório da
  síntese no Quartus (estrutural × comportamental) fica fora deste repositório.
- **Constante aditiva:** entra como ponto fixo em 1, comprimido como qualquer outro; o app
  não simplifica a célula que o recebe (fica como melhoria futura).
- **Depois da v0.2:** ordem por dependências, com o módulo $2^n-1$ (P16) adiantado, porque
  os sistemas de resíduos (cap. 4) vêm antes da multiplicação. Marcos: $2^n-1$ primeiro;
  depois a célula composta (P13); por fim números com sinal e Booth (P14, P15), os
  capítulos 9 e 10.
- **Modelo de custo** (unitário, em $A_{FA}$ e $T_{FA}$): FA = 1 $A_{FA}$ e 1 $T_{FA}$; HA =
  0,5 e 0,5; MUX $2^a{:}1$ = $a/2$ $A_{FA}$ e $a/2$ $T_{FA}$; portas AND contadas à parte. O
  dotree já usa o de FA e HA.
- **Multiplicação por constantes (2026-11-08):** as funções do gerador do SPIRAL (P21) entram
  reimplementadas em Rust **a partir dos artigos**, sem portar nem ler o código deles, que é
  GPL; o dotree continua MIT. O gerador online serve só como referência para os testes.
- **Comparação de soluções (P20):** aprovada.

## Os pedidos, avaliados

| # | Pedido | Situação hoje | Esforço | Specs afetadas |
|---|---|---|---|---|
| P1 | Larguras maiores: até 64 bits por variável, 128 bits de entrada, 4096 pontos; matriz navegável (zoom, rolagem); verificação por amostra | Limites de 16 bits, 32 bits e 256 pontos (`expr::MAX_WIDTH`, `MAX_INPUT_BITS`, `matrix::MAX_DOTS`). A amostra já existe acima de 24 bits. As entradas são `u64` e o valor esperado `u128`, então 64 bits por variável estoura em somas de produtos (A·B + C·D tem 129 bits) | **Grande** | 00, 01, 04, 06, 09 (desempenho) |
| P2 | Fatiar variáveis: `A[63:32]` e `A[31:0]` em vez de inventar variáveis, mantendo as portas `A` e `B` inteiras | A gramática só aceita uma letra por variável; sinais e portas saem de uma variável inteira | **Médio-grande** | 01, 05, 06 |
| P3 | Blocos hierárquicos: um subproduto ($A_H B_H$) como multiplicador instanciado, para o dividir-em-4 aparecer como 4 multiplicadores e a soma final | Fora da v0.1 ("blocos AMM como célula composta", spec 00). Netlist, diagrama e VHDL só conhecem FA, HA e AND | **Grande** | 00, 02, 05, 06 |
| P4 | VHDL comportamental (`*` e `+` de `numeric_std`) além do estrutural, para comparar recursos e caminho crítico | Fora da v0.1 (spec 06). O gerador já tem nome, larguras e testbench | **Pequeno-médio** | 06 |
| P5 | "Usar esta solução": formar as células de Dadda no exercício | O núcleo já calcula a redução de Dadda inteira (`help::dadda_solution`); a interface só mostra métricas e níveis. A spec 03 exclui a "correção automática do circuito do usuário" | **Pequeno** no código; **decisão didática** | 03 |
| P6 | Topo para a DE2 (SW, KEY, LEDR, HEX); acima de 18 bits de entrada, um painel que carrega os operandos em palavras pelas KEY e mostra o produto em fatias nos displays | Fora da v0.1 ("atribuição de pinos de placa", spec 06). Até 18 bits é só ligação; acima disso é uma máquina de estados com testbench próprio | **Médio** (≤ 18 bits) a **grande** (painel) | 06, nova spec de placa |
| P7 | Compatibilidade com o FPGAEmuWeb: `end <nome>;` em vez de `end entity <nome>;`, um arquivo por componente | Um arquivo por componente **já existe** (`full_adder.vhd`, `half_adder.vhd`, topo, testbench). Falta só a forma curta do `end`, que todo VHDL aceita e o GHDL do CI confere | **Pequeno** | 06 |
| P8 | Projeto do Quartus: `.qpf`/`.qsf` com a DE2 (EP2C35F672C6) e as atribuições de pinos | Fora da v0.1 (spec 06). Sem pinos é texto fixo; com pinos depende de P6 e de uma tabela de pinos conferida no manual da placa | **Pequeno** (sem pinos) a **médio** | 06, nova spec de placa |

### Dependências entre os pedidos

- **P1 precisa de P5 para ser usável.** Comprimir 4096 pontos à mão não é exercício; com
  matriz grande, o caminho é aplicar a solução e estudar o circuito.
- **P3 precisa de P2.** Os subprodutos são produtos de fatias ($A_H = A[63:32]$).
- **P8 precisa de P6** para as atribuições de pinos.
- P4, P5 e P7 não dependem de nada além da v0.1.

## Ordem proposta

```mermaid
flowchart LR
  v01[v0.1.0] --> MT19[MT-19 VHDL compatível com o FPGAEmuWeb]
  v01 --> MT20[MT-20 aplicar a solução de Dadda]
  v01 --> MT21[MT-21 VHDL comportamental]
  v01 --> MT22[MT-22 topo DE2 até 18 bits + projeto Quartus]
  MT22 --> MT23[MT-23 painel de operandos em palavras]
  MT20 --> MT24[MT-24 aritmética larga no núcleo]
  MT24 --> MT25[MT-25 matriz navegável e limites de 64 bits]
  v01 --> MT26[MT-26 fatias de variáveis]
  MT26 --> MT27[MT-27 blocos hierárquicos]
  MT25 --> MT27
```

- **Fácil e de valor imediato (v0.2):** MT-19, MT-20, MT-21. Se o autor quiser, o MT-19
  cabe antes da v0.1.0: é só a forma do `end`, conferida pelo GHDL.
- **Placa (v0.2 ou v0.3):** MT-22 e MT-23.
- **Escala (v0.3):** MT-24 a MT-27. Exigem revisão das specs 00, 01, 05 e
  06 e provavelmente uma ADR (aritmética larga no núcleo e modelo de bloco hierárquico).

## Tickets propostos

### MT-19: VHDL compatível com o FPGAEmuWeb (P7)
- **Objetivo:** fechar entidade, arquitetura e componente na forma curta (`end <nome>;`,
  `end <arquitetura>;`, `end component;`), mantendo um arquivo por componente.
- **Arquivos no escopo:** `app/core/src/vhdl/**`, `docs/specs/06-vhdl.md`
- **Critério de aceite:** testes do núcleo sem `end entity` nem `end architecture`; job
  GHDL do CI verde; o autor confere um `.zip` no FPGAEmuWeb.
- **Decidido:** o emulador só lê o fechamento da entidade (`end entity;` ou `end <nome>;`);
  basta `end <nome>;` nas entidades. **Feito (2026-11-05)**, junto com o MT-16: GHDL com
  os mesmos vereditos do CI, e a análise de portas do emulador leu as 8 portas do R2.

### MT-20: Aplicar a solução de Dadda ao exercício (P5)
- **Objetivo:** botão "usar esta solução" depois da etapa 2 da solução, com confirmação;
  substitui o circuito do aluno pela solução, desfazível num passo, e fica no registro de
  ajudas.
- **Arquivos no escopo:** `app/wasm/src/**`, `app/web/src/**`, `docs/specs/03-ajuda-sob-demanda.md`
- **Critério de aceite:** e2e (R1 → solução aplicada → verificação "0 erros" e VHDL
  disponível; desfazer devolve o circuito do aluno).
- **Decidido:** implementar; aplicar não corrige, substitui, e conta como revelação do
  caminho. A spec 03 é ajustada no ticket.
- **Feito (2026-11-06):** AJU-09 na spec 03 e nota na spec 08. `Reduction::adopt` guarda o
  estado final da solução como um passo do histórico (desfazer devolve o circuito do aluno;
  recusa outra matriz e o circuito já igual); `Session.applySolution` exige a etapa 2 e
  conta `solutionApplied`; botão "Usar esta solução" com confirmação, fora do modo leitura.

### MT-21: VHDL comportamental (P4)
- **Objetivo:** gerar `<nome>_comportamental.vhd` com a mesma interface, usando `unsigned`,
  `*` e `+` de `numeric_std` e `resize` para W bits; o mesmo testbench serve aos dois.
- **Arquivos no escopo:** `app/core/src/vhdl/**`, `app/web/src/**`, `docs/specs/06-vhdl.md`
- **Critério de aceite:** testes do núcleo; job GHDL roda o testbench contra as duas
  arquiteturas (R2: 16 384 casos corretos em ambas).
- **Feito (2026-11-09):** VHD-10 na spec 06. Entidade própria `<nome>_comportamental` (as
  mesmas portas, um arquivo por entidade, como pede o VHD-09), para o Quartus escolher o
  topo; o testbench instancia as duas e relata cada uma. Coeficiente acima de $2^{31}-1$
  vai como cadeia de bits. GHDL e ModelSim: R2 correto nas duas; o comportamental
  estragado de propósito falha só nele.

### MT-22: Topo para a DE2 até 18 bits e projeto do Quartus (P6, P8)
- **Objetivo:** com até 18 bits de entrada, gerar um topo que liga as entradas às chaves
  `SW`, o resultado a `LEDR` e `HEX` (hexadecimal); exportar `.qpf`/`.qsf` para a
  EP2C35F672C6 com as atribuições de pinos.
- **Arquivos no escopo:** `app/core/src/vhdl/**` (ou módulo novo `board`), `app/web/src/**`,
  nova spec de placa
- **Critério de aceite:** testes do núcleo; tabela de pinos conferida contra o manual da
  DE2, com referência à fonte e sem copiar o documento; GHDL compila o topo.
- **Decidido:** portas com os nomes padrão do FPGAEmuWeb (`SW`, `KEY`, `LEDR`, `HEX0`–`HEX7`),
  que ele liga sem mapeamento manual. Spec nova, `10-placa.md`.
- **Feito (2026-11-09):** spec 10 (PLA-01 a PLA-07). Módulo `board` (limites, pinos,
  segmentos); topo `<nome>_de2`, `tb_<nome>_de2`, `.qpf` e `.qsf` quando há até 18 bits de
  entrada e $W \le 32$. Pinos conferidos contra duas cópias do arquivo de pinos da DE2;
  Quartus II 13.0 compilou o projeto do R2 com os pinos certos; GHDL e ModelSim conferiram o
  testbench da placa e pegaram o topo estragado de propósito.

### MT-23: Painel de operandos em palavras (P6)
- **Objetivo:** acima de 18 bits de entrada, uma máquina de estados que carrega cada
  operando em palavras pelas `KEY` e mostra o resultado em fatias nos displays.
- **Critério de aceite:** testbench próprio do painel no job GHDL.
- **Depende de:** MT-22

### MT-24: Aritmética larga no núcleo (P1, parte 1)
- **Objetivo:** entradas e valores acima de 64 e 128 bits (inteiro largo próprio ou crate),
  sem perder a simulação bit-paralela.
- **Decisão pendente:** ADR sobre o tipo de inteiro largo.
- **Depende de:** MT-20 (sem aplicar a solução, a escala não é praticável)

### MT-25: Limites de 64 bits e matriz navegável (P1, parte 2)
- **Objetivo:** 64 bits por variável, 128 de entrada, 4096 pontos; matriz com zoom e
  rolagem; desempenho medido com 4096 pontos.
- **Depende de:** MT-24
- **Degrau 1 adiantado (2026-11-13):** o MT-25a, na v0.3, sobe até 64 bits de entrada e
  1024 pontos, sem inteiro largo; zoom e rolagem chegam com ele. Aqui fica o resto.

### MT-26: Fatias de variáveis (P2)
- **Objetivo:** `A[63:32]` na expressão, com a largura da variável inteira declarada uma
  vez; sinais e portas mantêm `A` inteira.
- **Decisão pendente:** sintaxe (`A[63:32]` ou `A_H` declarado como fatia) e o que a
  matriz mostra.

### MT-27: Blocos hierárquicos (P3)
- **Objetivo:** subprodutos como blocos multiplicadores instanciados (netlist, diagrama,
  VHDL), cada um com o próprio exercício ou a solução automática.
- **Decisão pendente:** modelo do bloco e se o aluno comprime cada bloco ou só a soma
  final. Precisa de ADR.
- **Depende de:** MT-25, MT-26

## Capítulos 4 a 12 do Parhami

Referência: B. Parhami, *Computer Arithmetic*, 2.ª ed., caps. 4 a 12. Os exemplos e casos
de referência do plano são do próprio projeto.

### O que a v0.1 já cobre

- **Contadores paralelos generalizados (cap. 8), quase todos:** um contador é uma matriz
  de bits independentes ({2,2,3; …} = `A+B+C+2D+2E+4F+4G`, larguras 1). Falta parar num
  perfil de saída (P12).
- **Somas de produtos sem constante aditiva**, **multiplicação por constante em parte**
  (constante expandida em pontos, até 32 bits de entrada) e o **AMM** (cap. 12) como soma
  de produtos.

### Os pedidos

| # | Pedido (capítulo) | Situação hoje | Esforço | Specs |
|---|---|---|---|---|
| P9 | Constante aditiva: `+36`, `+8`, `+1164` (caps. 5 e 8) | O parser já a representa como monômio sem variáveis e a recusa de propósito (`ConstantTerm`, EXP-13); um sinal sem fatores já vale 1 | **Pequeno-médio** | 00, 01, 05, 06 |
| P10 | Solução de Wallace ao lado da de Dadda (cap. 8) | Só Dadda (`help::dadda_solution`) | **Pequeno-médio** | 03 |
| P11 | Tabela de alturas nível a nível (cap. 8) | As alturas aparecem por painel, não numa tabela | **Pequeno** | 02 |
| P12 | Entrada por alturas com perfil-alvo de saída: `{2,2,3; 1,1,1,1}`, `{3,3,3; 1,2,2,1}` (cap. 8) | A redução sempre para em 2 linhas + CPA. Na notação, depois do ";" vêm as alturas de saída por coluna | **Pequeno** | 01, 02 |
| P13 | Célula composta: contador 7:3, (5,5;4), compressor 4:2, AMM 2×2 (caps. 8 e 12) e multiplicador hierárquico (P3) | A célula é só `CellKind::{Fa, Ha}`, com duas saídas; um 7:3 tem 3 saídas em 3 colunas | **Grande** | 00, 02, 05, 06, 08 |
| P14 | Ponto invertido: Baugh-Wooley e recodificação com dígito −1 (cap. 9) | Sem sinal e sem NOT | **Médio-grande** | 00, 01, 04, 06 |
| P15 | Booth radix-2 e radix-4, com mux e múltiplos (caps. 9 e 10) | Sem sinal selecionado por mux | **Grande** | 00, 01, 02, 06 |
| P16 | Matriz módulo $2^n-1$ e depois $2^n+1$ (caps. 4 e 8) | Sem volta de colunas. A árvore com volta não fecha laço; o CPA modular segue o padrão de dois somadores e um MUX 2:1, sem laço. $2^n+1$ pede P14 | **Médio** ($2^n-1$) a **grande** | 01, 02, 04, 06 |
| P17 | Escolha do CPA final: CLA, prefixo, *carry-select* (caps. 6 e 7) | Só *ripple* | **Médio-grande** | 00, 02, 05, 06 |
| P18 | Variável derivada: múltiplos pré-computados ($7A$) e constante grande (cap. 9) | Literal até $2^{32}$ (EXP-14), 256 pontos | **Grande** | 01, 02 |
| P19 | Animação de *shift-add*, à esquerda e à direita (cap. 9) | Fora do modelo combinacional | **Médio** | nova |
| P20 | Comparação visual de soluções do mesmo problema | Métricas de uma solução por vez | **Pequeno-médio** (mínima) | 02, 03 |
| P21 | Bloco multiplicador por constantes (MCM), como o gerador do SPIRAL: Hcub com limite de profundidade (cap. 9) | Constante só expandida em pontos; sem subtração nem múltiplo pré-computado | **Médio** | 01, 02, 06, nova |

### Dependências

- P12 fecha os contadores generalizados **sem** célula composta; P13 só é preciso para
  **usar** esses blocos como células.
- P13 serve ao P3 (MT-27), ao P15 e ao P17.
- P14 precisa de P9 (a correção de sinal é constante); P15 precisa de P14 e de P13.
- P16 com $2^n+1$ precisa de P14 (volta invertida).
- P18 precisa de P1 (MT-24) e de P3 (MT-27).
- P20 fica completo com P10 (Wallace).
- P21 precisa de P14 (o Hcub subtrai) e de P18 (os múltiplos viram variáveis derivadas).

```mermaid
flowchart LR
  v01[v0.1.0] --> MT28[MT-28 constante]
  v01 --> MT30[MT-30 tabela de alturas]
  v01 --> MT31[MT-31 perfil-alvo]
  MT20[MT-20 aplicar solução] --> MT29[MT-29 Wallace]
  MT29 --> MT38[MT-38 comparação]
  MT28 --> MT33[MT-33 ponto invertido]
  v01 --> MT35[MT-35 módulo 2^n-1 e 2^n+1]
  MT33 --> MT35
  v01 --> MT32[MT-32 célula composta]
  MT32 --> MT27[MT-27 blocos hierárquicos]
  MT32 --> MT34[MT-34 Booth]
  MT33 --> MT34
  MT32 --> MT36[MT-36 escolha do CPA]
  MT27 --> MT37[MT-37 variável derivada]
  MT33 --> MT39[MT-39 multiplicação por constantes]
  MT37 --> MT39
```

## Tickets propostos (P9 a P21)

### MT-28: Constante aditiva (P9)
- **Objetivo:** aceitar termos constantes (`+36`, `3(A+1)`), combinados num só; seus bits em 1
  viram pontos fixos com cor própria, que o aluno comprime como os outros; VHDL com `'1'`.
- **Arquivos no escopo:** `app/core/src/{expr,matrix,netlist,vhdl,diagram}/**`,
  `app/web/src/**`, specs 00, 01, 05 e 06
- **Critério de aceite:** testes do núcleo; e2e com uma soma de produtos com constante;
  GHDL verde com a constante.
- **Feito (2026-11-09):** EXP-13 refeito (só recusa expressão sem variável) e EXP-15 novo.
  O sinal sem fatores, que a matriz já gerava como AND vazio, ganhou o nome `one`, `'1'` no
  VHDL e o rótulo 1 na tela. O e2e usa uma expressão própria, `3(A + 1) + B`; um caso
  maior (46 pontos, 2 deles fixos, $W = 14$) foi conferido localmente.

### MT-29: Solução de Wallace (P10)
- **Objetivo:** `help::wallace_solution` (em cada nível, o máximo de FA e depois HA), com o
  mesmo fluxo de revelação e aplicação do MT-20.
- **Critério de aceite:** testes do núcleo com R1 e R2 conferidos à mão; e2e de aplicar.
- **Depende de:** MT-20
- **Feito (2026-11-09):** AJU-10. A regra é a da fig. 8.10 do Parhami: alvo $2\lfloor h/3 \rfloor + (h \bmod 3)$, todos os FA que cabem e HA só se a
  coluna ainda passaria do alvo; reproduz a figura nível a nível (12, 6, 6, 4 + 1 HA).
  R1: 13 FA, 3 HA, 14,5 $A_{FA}$, 6 $T_{FA}$ (Dadda: 17 e 7). **Achado:** a fig. 8.14
  (Dadda, mesmos sete operandos) dá 6, 11, 7 e 4 FA + 1 HA, mas o Dadda do dotree dá
  5 FA + 1 HA, 10 + 1, 5 + 2, 6 + 1 (33 FA e 6 HA no total, contra 33 e 3): o livro usa FA
  também onde falta reduzir só 1, e AJU-05 manda usar HA. Mudar AJU-05 altera R1, R4 e a
  próxima jogada; fica para decisão (proposta: ticket próprio depois da v0.2).
  **Decidido (MT-29b, 2026-11-09):** manter o Dadda clássico. A figura não segue regra
  coluna a coluna (no 3.º nível põe FA em colunas já no alvo); a variante "FA sempre que
  passa do alvo" iguala os totais da figura (33 FA, 3 HA), mas não os níveis 2 e 3, e em R1
  dá 15,5 $A_{FA}$ e 7 $T_{FA}$, ainda atrás do Wallace (14,5 e 6). Spec 03 documenta a
  diferença; teste de regressão do Dadda clássico nos sete operandos.

### MT-30: Tabela de alturas nível a nível (P11)
- **Objetivo:** tabela com a altura de cada coluna em cada nível, exportável em Markdown.
- **Critério de aceite:** teste com as alturas do R2 (spec 05).
- **Feito (2026-11-09):** CMP-18 na spec 02 (não na 05: a tabela é da compressão), com a
  tabela de R2 calculada à mão e conferida pelo teste do núcleo e pelo arquivo baixado no
  teste de ponta a ponta. Forma tabular da fig. 8.11 do Parhami: linhas por nível, coluna
  mais alta à esquerda, FA e HA por nível. Só o circuito do aluno; as soluções de Dadda e
  Wallace ganham a tabela na comparação (MT-38).

### MT-31: Entrada por alturas com perfil-alvo de saída (P12)
- **Objetivo:** aceitar `{2,2,3; 1,1,1,1}` (alturas de entrada e de saída, do bit mais
  significativo ao menos), parar quando o perfil de saída for atingido e mostrar área e
  atraso do bloco; o nome do bloco conhecido aparece só como revelação opcional.
- **Critério de aceite:** a solução ótima reproduz as áreas e os atrasos de 11 perfis de
  referência do projeto, conferidos à mão e por uma busca exaustiva independente.
- **MT-31a, núcleo (feito em 2026-11-10):** EXP-16, EXP-17, CMP-19 e AJU-12. Módulo
  `dotree_core::profile`: leitura do perfil, matriz equivalente (uma variável de 1 bit por
  ponto), perfil atingido, circuito ótimo por aprofundamento iterativo na área (FA e HA
  sobre os pontos mais cedo prontos; poda por 1 meia-unidade de área por ponto excedente;
  limite de 1 milhão de níveis tentados) e classificação do bloco. Os 11 perfis batem; a
  leitura recusa os perfis que nenhum circuito atinge (coluna que nunca esvazia).
- **MT-31b, interface (feito em 2026-11-10):** o campo aceita a notação, sem larguras, com
  exemplo; painel do perfil (pedido, colunas acima, atingido com área e atraso); a solução
  ótima como terceiro método, no mesmo fluxo de Dadda e Wallace e na comparação; o nome
  do bloco como ajuda confirmada e contada; quatro contagens opcionais no arquivo
  (esquema 1).

### MT-32: Célula composta (P13)
- **Objetivo:** modelo de célula com entradas e saídas em várias colunas, custo e atraso
  vindos da rede interna; contadores, compressor 4:2 e AMM 2×2 como os primeiros tipos.
- **Decisão pendente:** ADR própria (modelo de célula composta), que vale também para o MT-27.
- **Dividido em 2026-11-13** (ver [v0.3](#v03-até-a-entrega-de-03122026)): MT-32a e MT-32b
  tratam os contadores de uma coluna (7:3, 15:4); o compressor 4:2 e o AMM 2×2, que
  ocupam várias colunas, ficam para depois da entrega.

### MT-33: Ponto invertido e números com sinal (P14)
- **Objetivo:** pontos negados e a constante de correção; Baugh-Wooley e recodificação com
  dígito −1 para constantes.
- **Depende de:** MT-28

### MT-34: Booth radix-2 e radix-4 (P15)
- **Depende de:** MT-32, MT-33

### MT-35: Matriz módulo $2^n-1$ e $2^n+1$ (P16)
- **Objetivo:** pesos com volta direta ($2^n-1$) e invertida ($2^n+1$); CPA modular com dois
  somadores e MUX 2:1. Começa por $2^n-1$.
- **Depende de:** MT-33 (só a parte $2^n+1$)

### MT-36: Escolha do CPA final (P17)
- **Objetivo:** *ripple*, *carry-select* e prefixo, com o modelo de custo do MUX.
- **Depende de:** MT-32

### MT-37: Variável derivada e constante grande (P18)
- **Depende de:** MT-24, MT-27

### MT-38: Comparação de soluções (P20)
- **Objetivo:** guardar soluções do mesmo problema (aluno, Dadda, Wallace, versões salvas)
  e compará-las lado a lado: área, atraso, FA, HA, AND, níveis, largura do CPA, caminhos
  críticos, área × atraso e área × atraso²; gráfico área × atraso com a fronteira das
  soluções não dominadas. Depois: perfis de alturas sobrepostos e números da síntese no
  Quartus.
- **Critério de aceite:** e2e com R1 (aluno × Dadda × Wallace) e os números conferidos
  contra as métricas de cada solução.
- **Depende de:** MT-29
- **Feito, versão mínima (2026-11-09):** AJU-11. Tabela lado a lado (aluno, Dadda clássico,
  Wallace) com todas as medidas do objetivo, menos o gráfico, e a linha "não dominada";
  tabela de alturas de cada solução cujos níveis foram revelados. Nada é revelado nem
  contado pela comparação. Em R1, o Wallace (14,5 $A_{FA}$, 6 $T_{FA}$) domina R2 e o
  Dadda. Falta: gráfico com a fronteira, versões salvas, perfis sobrepostos, Quartus.

### MT-39: Multiplicação por constantes, MCM (P21)
- **Objetivo:** dado $Y = c_1 A$ (ou várias constantes sobre a mesma variável), calcular o
  grafo de somadores do Hcub, com limite de profundidade opcional, e usar os múltiplos
  como variáveis derivadas; o aluno compara, no MT-38, a constante expandida em pontos (CSD)
  com os múltiplos pré-computados mais a árvore.
- **Fonte:** Y. Voronenko e M. Püschel, "Multiplierless multiple constant multiplication",
  *ACM Transactions on Algorithms*, 2007. Implementação a partir do artigo, sem consultar o
  código GPL do SPIRAL; RAG-n fica de fora (precisa da tabela pré-calculada deles) e o BHM
  fica para depois.
- **Critério de aceite:** número de somadores e profundidade iguais aos do gerador online
  num conjunto de casos anotados (só os números, com data e opções usadas); grafo e VHDL
  conferidos pelo GHDL.
- **Depende de:** MT-33, MT-37

A animação de *shift-add* (P19) fica sem ticket até haver espaço depois da v0.4.

## Antes da v0.2.0 (decisão do autor, 2026-11-10)

### MT-40a: Documentação pública e referências
- **Objetivo:** README da v0.2 (o que o app faz, passo a passo, limitações declaradas,
  metodologia e referências); ADR e spec onde faltarem.
- **Decisões do autor:** a spec é **uma só e viva**, atualizada a cada versão (não uma
  spec por versão); o histórico de cada versão fica no git e no CHANGELOG. O projeto é
  público: só se citam livros e artigos de acesso público (Parhami; Wallace, 1964; Dadda,
  1965), **nunca** material didático não publicado, nem por referência (ADR 0004). Inclui
  a varredura das menções que já existem no repositório.
- **Critério de aceite:** nenhuma menção a material didático não publicado nos arquivos
  versionados do projeto; cada limitação declarada aponta para a spec ou o ticket que a
  trataria; README conferido contra o app publicado.

### MT-40b: Ajuda dentro do app
- **Objetivo:** seção "Como usar", em português e inglês, aberta pelo cabeçalho: os
  passos, os atalhos, o que cada ajuda revela e como é contada, as limitações e as
  referências.
- **Critério de aceite:** testes de componente, de acessibilidade (GER-07) e de ponta a
  ponta; os textos não revelam solução de nenhum exercício.
- **Depende de:** MT-40a
- **Feito (2026-11-10):** GER-11 na spec 00. `Guide.svelte` no cabeçalho, com o texto
  montado em `guide.ts` a partir do catálogo (cinco partes, testadas nos dois idiomas);
  diálogo modal que devolve o foco ao botão mesmo quando o clique não o focou; `keys.ts`
  ignora atalhos dentro de diálogo aberto. E2e no meio de um exercício (o registro de
  ajudas salvo não muda, V não troca a visão), em 390 px e em inglês; axe com o guia
  aberto nos dois temas. 5 mutações pegas (uma só depois do teste do clique sem foco).

### MT-43: Publicar a v0.2.0
- **Objetivo:** versões em 0.2.0 (crates, pacote web, badge do README), seção `[0.2.0]` do
  CHANGELOG, aviso "Em construção" da página revisto, conferência manual do VHDL no
  ModelSim ASE 10.1d (estrutural, comportamental e topo da placa), *tag* `v0.2.0` criada
  pelo autor.
- **Critério de aceite:** `app/core/tests/release.rs` e o e2e de ENT-03 com 0.2.0; release
  do GitHub e imagem `0.2.0` no GHCR (ENT-05); site no ar com a versão.
- **Depende de:** MT-40b
- **Preparado (2026-11-10):** versões em 0.2.0 (`Cargo.toml`, `package.json`, badge e
  imagem do README), seção `[0.2.0]` do CHANGELOG (as notas da release saem dela, conferido
  com o `awk` do `release.yml`); o aviso "Em construção" virou uma nota que não envelhece,
  com o link da spec, conferida por e2e nos dois idiomas. ModelSim ASE 10.1d: os 11 casos
  de `vhdl_referencia` compilaram sem avisos e deram o veredito esperado (8 corretos, 3
  estragados acusados).
- **Feito (2026-11-12):** *tag* `v0.2.0` pelo autor (#51); workflow Release verde, release
  com a seção do CHANGELOG, imagem `ghcr.io/psiagoleal/dotree:0.2.0` lida sem login
  (ENT-05), site no ar com "versão 0.2.0" e a nota nova.

## Limitações da entrada por alturas (achadas no MT-31b, 2026-11-10)

### MT-41: Dica e próxima jogada que respeitam o perfil de saída
- **Objetivo:** num exercício de perfil, a dica e a próxima jogada (AJU-03, AJU-04) param
  quando o perfil é atingido e sugerem células que levam a ele, em vez de seguir o Dadda
  até a soma completa.
- **Situação hoje:** as duas seguem o Dadda; num perfil com saída redundante, sugerem
  reduzir além do pedido. A solução ótima (AJU-12) já respeita o perfil.
- **Critério de aceite:** testes do núcleo com perfis de saída redundante; a sugestão nunca
  passa do perfil.

### MT-42: Busca do ótimo fora da linha principal
- **Objetivo:** rodar a busca do circuito ótimo (AJU-12) num *worker*, como a verificação
  (VER), com indicação de progresso, para a página não travar nos perfis grandes.
- **Situação hoje:** a busca roda na linha principal na primeira vez que a ajuda abre; no
  pior caso medido (26 pontos), leva cerca de 0,5 s fora do navegador.
- **Critério de aceite:** e2e que interage com a página durante a busca; GER-06 (100 ms no
  p95) medido com o maior perfil aceito.
- **Passa a ser pré-requisito do MT-46** (otimizador), decidido em 2026-11-13.
- **Feito (2026-11-19):** medido antes, no navegador: montar `{6,7,7,6; 1,1,1,1,1,1,1}`
  levava 767 ms, quase tudo a busca. Ela foi para o *worker* da verificação; a sessão
  espera a resposta (`pending`), aceita só a que vale para os custos e o perfil em vigor e
  refaz o circuito pelas regras do arquivo do exercício. Montar passou a 56 ms, e 50
  operações de formar e desfazer, 6 rodadas delas durante a busca, deram p95 de 15 ms. A
  busca não tem etapas, então o progresso é indeterminado; o otimizador (MT-46) usa o
  mesmo caminho.

## v0.3: até a entrega de 03/12/2026

### Decisões do autor (2026-11-13)

Depois da conversa com o professor, que pediu um projeto "mais interessante" e deu ideias
sem fixar solução:

- **Terceiro método de solução para expressões, "Dadda (Parhami)":** a variante da
  fig. 8.14, com FA sempre que a coluna passa do alvo e tem 3 pontos ou mais. A decisão do
  MT-29b continua: o Dadda clássico segue como o método que a próxima jogada ensina; a
  variante entra **ao lado**, não no lugar.
- **Contadores de uma coluna:** 7:3 e 15:4 (o "15:6" da conversa era 15:4), além de FA
  (3:2) e HA (2:2).
- **Custos configuráveis:** área e atraso de cada componente, com o padrão de hoje (FA = 1
  e 1, HA = 0,5 e 0,5, em $A_{FA}$ e $T_{FA}$), em **múltiplos de 0,01**, para as contas
  continuarem exatas.
- **Otimizador:** apresenta opções otimizadas ao lado do circuito do aluno.
- **Vídeo:** um ou mais vídeos que mostram todas as funcionalidades, gerados de forma
  automatizada, no fim do fluxo.
- **Limites maiores (degrau 1):** 32 bits por variável, 64 bits de entrada, saída até
  128 bits e até 1024 pontos (um multiplicador 32 × 32), sem inteiro largo no núcleo: as
  entradas já cabem num `u64` e os valores num `u128`. O degrau 2 (64 × 64: 128 bits de
  entrada, 4096 pontos, MT-24 a MT-27) fica para depois da entrega.
- **Corte para caber o degrau 1:** o MT-46 entra com a busca exata em matrizes pequenas e
  uma heurística nas grandes; a comparação de várias heurísticas e o gráfico área × atraso
  ficam para depois. O MT-48 grava primeiro os vídeos por funcionalidade; o completo, se
  sobrar tempo.
- **Prazo:** entrega em 03/12/2026. A *tag* `v0.3.0` sai antes do vídeo, para o vídeo
  mostrar a versão marcada.

### Ordem e datas-meta

```mermaid
flowchart LR
  MT44[MT-44 Dadda Parhami] --> MT45[MT-45 custos configuráveis]
  MT45 --> MT32a[MT-32a contadores no núcleo]
  MT32a --> MT32b[MT-32b contadores na interface]
  MT32b --> MT25a[MT-25a limites até 64 bits de entrada]
  MT25a --> MT42[MT-42 busca num worker]
  MT42 --> MT46[MT-46 otimizador]
  MT46 --> MT47[MT-47 publicar a v0.3.0]
  MT47 --> MT48[MT-48 vídeos automatizados]
```

| Ticket | Tamanho | Meta | Specs |
|---|---|---|---|
| MT-44 | Pequeno | 14/11 | 03 |
| MT-45 | Médio | 17/11 | 02, 03, 07 (arquivo) |
| MT-32a | Grande | 21/11 | 00, 02, 04, 05, 06 + ADR |
| MT-32b | Médio | 23/11 | 02, 05 |
| MT-25a | Médio-grande | 26/11 | 00, 01, 02, 04, 06 |
| MT-42 | Pequeno-médio | 27/11 | 03 |
| MT-46 | Grande (com o corte) | 29/11 | 03 |
| MT-47 | Pequeno | 30/11 | 09 |
| MT-48 | Médio | 02/12 | — (fora do app) |

O dia 03/12 fica de folga. As datas são metas, não compromissos. Se o MT-32a atrasar mais
de dois dias, o MT-46 fica só com a busca exata em matrizes pequenas, sem a heurística.
Depois da entrega: MT-41 e a fila de "Depois da v0.2".

### MT-44: Solução "Dadda (Parhami)"
- **Objetivo:** terceiro método para expressões, no mesmo fluxo de Dadda e Wallace:
  métricas, níveis em duas etapas, "Usar esta solução", contagem própria no registro de
  ajudas e no arquivo (opcional, esquema 1) e uma coluna na comparação (AJU-11).
- **Regra:** os mesmos alvos do Dadda (2, 3, 4, 6, 9…); em cada coluna, FA enquanto ela
  passa do alvo e tem 3 pontos ou mais, HA só quando restam 2. Iguala os totais da
  fig. 8.14 (33 FA e 3 HA), mas não cada nível da figura; a spec diz isso.
- **Critério de aceite:** contagens calculadas à mão antes do código: sete operandos de
  6 bits → 6 FA, 11 FA, 5 FA e 5 FA + 2 HA por nível, CPA 6 FA + 1 HA, 33 FA e 3 HA, 34,5 $A_{FA}$;
  cinco operandos de 6 bits → 21 FA e 4 HA, 23 $A_{FA}$ (contra 24 do clássico); circuito
  verificado (VER-01); e2e de revelar e aplicar.
- **Feito (2026-11-13, #58):** AJU-13 na spec 03. `Method::DaddaParhami` no núcleo, terceira
  coluna da comparação, contagens próprias no registro e no arquivo; as contagens acima
  conferidas por teste. A próxima jogada segue no Dadda clássico (MT-29b).

### MT-45: Custos configuráveis
- **Objetivo:** painel com área e atraso de cada componente (FA, HA e, com o MT-32, os
  contadores), em múltiplos de 0,01, com o padrão de hoje e um botão para restaurá-lo. As
  métricas, a comparação, a solução ótima e o otimizador usam os valores escolhidos; o
  arquivo do exercício guarda os custos num campo opcional (esquema 1 mantido).
- **Núcleo:** área e atraso passam de meias unidades para centésimos inteiros; os
  testes com o padrão continuam dando os mesmos números.
- **Critério de aceite:** teste do núcleo com custos não padrão calculados à mão (o
  caminho crítico pode mudar de ramo); arquivo antigo abre com o padrão; e2e de mudar e
  restaurar.
- **Feito (2026-11-17):** GER-12 na spec 00 (D-2 revista), notas nas specs 02, 03, 06 e 08.
  `Costs` e `Time` em centésimos; a redução recalcula prontidão e ordem canônica de todo o
  histórico ao trocar os custos (proptest: montar com os custos = montar com o padrão e
  trocar). Caso à mão `A+B+C+2(D+E)`: o caminho crítico passa do FA para o HA com FA de
  atraso 0,4. A busca ótima percorre as áreas atingíveis em ordem; no perfil e) a ótima vira
  4 HA com HA de área 0,3. Arquivo: `costs` opcional, escrito só fora do padrão. Painel
  "Custos das células" abaixo das métricas; os custos passam para a próxima matriz. Os
  contadores do MT-32a entram no mesmo painel.

### MT-32a: Contadores no núcleo
- **Objetivo:** ADR do modelo de célula composta (vale para o MT-27); contadores de uma
  coluna m:n (7:3 e 15:4), com saídas em $\lceil \log_2(m+1) \rceil$ colunas; custo e
  atraso padrão tirados da rede interna de FA e HA, configuráveis pelo MT-45;
  verificação, netlist e VHDL (entidade do contador montada com FA e HA, conferida pelo
  GHDL e pelo ModelSim).
- **Critério de aceite:** testes com um 7:3 e um 15:4 isolados (todas as entradas) e numa
  redução de R1; GHDL verde.
- **Depende de:** MT-45
- **Feito (2026-11-17):** ADR 0005; CMP-20 na spec 02 e VHD-11 na spec 06, notas nas
  specs 00, 04, 05 e 08. Custo padrão da rede de FA, que segue o FA em vigor (o 15:4 é
  feito de dois 7:3 e 3 FA, não de FA e HA); custos próprios opcionais no núcleo. O módulo
  WebAssembly recusa contadores até o MT-32b. O GHDL achou nomes do testbench que
  escondiam as portas `N`, `V`, `I`, `J` e `W` (corrigido) e a colisão de `S` e `K` com
  `s<n>` e `k<n>` (MT-49). O ModelSim fica para o MT-47.

### MT-32b: Contadores na interface
- **Objetivo:** escolher o contador ao formar a célula (pelo mouse e pelo teclado), com a
  recusa explicada quando faltam pontos; diagrama de blocos, tabela de ligações e tabela de
  alturas com o contador.
- **Critério de aceite:** e2e que comprime um exercício usando 7:3; auditoria de
  acessibilidade.
- **Herdado do MT-32a:** tirar as duas travas do módulo WebAssembly (7 ou 15 pontos e
  arquivo com contador); campos de custo dos contadores no painel (o tipo `Costs` da web
  ganha os quatro opcionais); a tabela de ligações tem colunas fixas x, y, z, soma e
  vai-um, e precisa mostrar 7 ou 15 entradas e as saídas `k<n>_2` e `k<n>_3`; a origem
  `upper` dos pontos no snapshot.
- **Depende de:** MT-32a
- **Feito (2026-11-17):** a escolha é pela quantidade selecionada, como no FA e no HA: 7
  ou 15 pontos (mouse ou teclado) formam o contador, e a recusa de contagem cita os
  contadores (CMP-07). Borda dupla nos painéis; métricas, tabela de alturas e comparação
  com 7:3 e 15:4 só quando usados; tabela de ligações com "Entradas" e "Bits 2 e 3" num
  circuito com contador (DIA-04); bloco largo no diagrama (DIA-01); campos de custo dos
  contadores, em branco = rede de FA (GER-12); regra e "Como usar". Travas do MT-32a
  retiradas.

### MT-25a: Limites até 64 bits de entrada (P1, degrau 1)
- **Objetivo:** 32 bits por variável, 64 bits de entrada no total e até 1024 pontos, com a
  saída até 128 bits; matriz com zoom e rolagem; diagrama de blocos e tabelas legíveis
  com cerca de mil células. A verificação segue por amostra acima de 24 bits e o
  testbench, acima de 20.
- **Primeiro passo:** medir, num multiplicador 32 × 32 com a solução de Dadda aplicada,
  o tempo de cada ação na página. Se 1024 pontos não passarem no GER-06 (100 ms no p95),
  o limite de pontos fica no maior tamanho que passar, registrado na spec.
- **Critério de aceite:** testes do núcleo com 32 × 32 (matriz, Dadda, verificação por
  amostra, VHDL analisado pelo GHDL); e2e que monta o 32 × 32, aplica a solução e navega
  pela matriz; GER-06 medido.
- **Depende de:** MT-32b (a tela já com contadores)
- **Feito (2026-11-19):** a medição veio primeiro. No 32 × 32, formar e desfazer deram p95
  de 18 ms, então o limite de 1024 pontos ficou. Aplicar o Dadda leva cerca de 850 ms,
  desfazê-lo 270 ms e refazê-lo 700 ms, quase tudo para o navegador desenhar 44 mil
  elementos; isso ficou anotado no GER-06, fora do requisito. A matriz de 64 colunas era
  cortada em 21 colunas visíveis sem barra aparente: o zoom (VIS-05) e o do diagrama
  (DIA-08), que tinha 36 mil px de largura, resolvem a navegação, e a tabela de ligações
  (29 mil px de altura) rola na própria caixa. O núcleo já guardava valores em `u128`; só
  os limites mudaram. GHDL com o `mult32` (4096 casos).

### MT-46: Otimizador
- **Objetivo:** dado o exercício (expressão ou perfil), procurar circuitos com FA, HA e
  contadores, pelos custos do MT-45, e mostrar na comparação as opções não dominadas
  (área × atraso) ao lado do circuito do aluno, cada uma aplicável como as outras
  soluções e contada como ajuda. Estende a busca exata do AJU-12 às expressões; acima de
  um tamanho, usa uma heurística, que a tela nomeia como tal.
- **Critério de aceite:** nos perfis de referência, o otimizador acha o mesmo ótimo do
  AJU-12; em R1, nenhuma opção mostrada é dominada por Dadda, Dadda (Parhami) ou Wallace;
  a busca roda no *worker* sem travar a página (GER-06).
- **Depende de:** MT-25a, MT-42
- **Corte (2026-11-13):** busca exata em matrizes pequenas e uma heurística nas grandes;
  a comparação de várias heurísticas e o gráfico área × atraso ficam para depois.
- **Feito (2026-11-19):** módulo `optimize` no núcleo. A busca exata percorre a área com
  um limite inferior por coluna e, em cada área, procura o menor atraso abaixo do da opção
  anterior. Ela para na maior área da heurística ou no limite de tentativas do AJU-12, e
  então vale como exata até a última área terminada. A heurística são regras nível a nível
  (alvos de Dadda ou Wallace, três políticas, com e sem contadores) mais as três
  soluções; com o alvo e a política de cada método, reproduz a área e o atraso dele em R1.
  Resultados: R1 é exato até 15,5 $A_{FA}$, com (14,5; 6) e (15; 5,5); nos 11 perfis, a
  opção de menor área é o ótimo; o 32 × 32 e o perfil de 26 pontos vão pela heurística.
  Na tela, duas etapas contadas, comparação e "Usar a opção $n$". Roda no *worker* como o
  MT-42, com p95 de 15 ms durante a busca em R1. A primeira versão tinha dois cortes da
  busca (um limite de atraso e outro pelas opções da heurística); medidos, mudavam menos
  de 1% das tentativas e saíram.

### MT-47: Publicar a v0.3.0
- **Objetivo:** como o MT-43: versões, seção do CHANGELOG, ModelSim à mão (agora com os
  contadores), *tag* pelo autor, release, imagem e site conferidos.
- **Depende de:** MT-46
- **Preparado (2026-11-19):** versões em 0.3.0 (`Cargo.toml`, `package.json`, badge,
  "última versão" e imagem do README), README com Dadda (Parhami), contadores, custos,
  limites e otimizador, e as limitações revistas; seção `[0.3.0]` do CHANGELOG (as notas
  da release saem dela, conferido com o `awk` do `release.yml`). ModelSim ASE 10.1d: os 18
  casos de `vhdl_referencia` compilaram sem avisos e deram o veredito esperado (14
  corretos, 4 estragados acusados só na versão estragada). No ModelSim, `report` de
  severidade `error` não muda o código de saída do `vsim`; o veredito sai das mensagens.

### MT-48: Vídeos automatizados
- **Objetivo:** um vídeo por funcionalidade e um vídeo completo, gravados pelo Playwright
  sobre o site da v0.3.0, a partir de um roteiro versionado (cada cena: ações e uma
  legenda na tela, em português). Um comando gera tudo de novo; o `ffmpeg` converte para
  MP4. Os vídeos vão como anexos da release, não para o repositório.
- **Cenas:** expressão e matriz; perfil de alturas; compressão com FA, HA e contadores;
  ajudas em duas etapas; Dadda, Dadda (Parhami), Wallace e ótimo; custos configuráveis;
  otimizador e comparação; tabela de alturas; diagrama e tabela de ligações; verificação;
  VHDL e placa DE2; exportar e abrir; "Como usar"; inglês e tema escuro.
- **Em aberto:** narração por voz sintetizada fica fora, a menos que o autor peça.
- **Corte (2026-11-13):** primeiro os vídeos por funcionalidade; o completo, se sobrar
  tempo.
- **Critério de aceite:** o comando gera os vídeos do zero numa máquina limpa; cada cena
  termina numa verificação do Playwright, para o roteiro quebrar se o app mudar.
- **Depende de:** MT-47
- **Feito (2026-12-02):** suíte à parte (`playwright.videos.config.ts`, pasta `videos/`),
  sobre a build do `main`, que já traz o que veio depois da v0.3.0 (MT-50 a MT-58). São 13
  cenas, de 17 a 45 s, e o vídeo completo, que as encadeia com um título por cena; o app é
  limpo entre uma e outra. Legenda, título, ponteiro e destaque são camadas que ignoram o
  mouse e ficam fora da árvore de acessibilidade, então as cenas usam os seletores do e2e.
  Uma cena quebrada falha em até 20 s (`actionTimeout`). O `ffmpeg` do Playwright só grava
  WebM; o MP4 sai do `ffmpeg` do sistema, quando há. A cena de inglês mostrou que trocar o
  idioma recarrega a página e pede "Retomar": o roteiro retoma o exercício.

### MT-59: Publicar a v0.4.0
- **Objetivo:** marcar a v0.4.0 (pedido do autor, 2026-12-02), com o que entrou depois da
  v0.3.0 (MT-50 a MT-58), e anexar à release os vídeos do MT-48, gravados com o rodapé
  "versão 0.4.0".
- **Feito na árvore (2026-12-02):** versão 0.4.0 no `Cargo.toml`, no `Cargo.lock` e no
  `package.json`; seção `[0.4.0]` do CHANGELOG, de onde saem as notas da release; README
  (selo, "última versão marcada", estado e imagem Docker). Os vídeos foram regravados
  com a build 0.4.0 e convertidos para MP4.
- **Falta (autor):** mesclar, criar a *tag* `v0.4.0` no `main` e anexar os MP4 à release
  que o `release.yml` cria.

### MT-49: Nomes das variáveis S e K no VHDL
- **Problema:** o bit $j$ de uma variável `S` se chama `s<j>`, o mesmo nome da soma da
  célula $j$ (e `K` colide com o vai-um `k<j>`). Com $S$ de 2 bits e uma célula, o topo
  declara `s1` duas vezes e o GHDL recusa. Achado no MT-32a.
- **Objetivo:** dar aos bits de entrada de `S` e `K` (ou às saídas das células) nomes que
  não colidem, nos mesmos identificadores do diagrama, da tabela e do VHDL (spec 05).
- **Critério de aceite:** caso do GHDL com `S` e `K` de 2 bits verde; teste do núcleo
  de que nenhum identificador de entrada coincide com o de uma saída de célula.
- **Feito (2026-11-19):** o bit sozinho de `S` e `K` ganhou o sufixo `_in` (`s1_in`,
  `k1_in`), como a porta `R_IN`; as saídas das células e os produtos parciais não mudam.
  O GHDL simula `nomes_s_k` (`S + K + 2S + A`, 64 casos corretos) e acusa o caso quando a
  correção é desfeita.

## v0.3: pedidos depois da *tag* (reunião com o professor, 2026-11-26)

- **O que se viu:** o otimizador preferia FA a 15:4 mesmo podendo usar o 15:4 desde o
  início. Com os custos padrão isso está certo: o 15:4 custa a rede de 11 FA que o forma
  (5 de profundidade, ADR 0005) e só empata ou perde. Mas, com um 15:4 barato, as regras
  da heurística ainda o deixavam de fora: só o usavam quando a coluna precisava descer 14
  pontos de uma vez.
- **Pedidos:** escolher o tipo de compressão preferido (decisão do autor: **forçar** o tipo
  e marcar o circuito como dominado, não só desempatar); melhorar a comparação; interface
  em etapas; compressor 31:5 (padrão 26 $A_{FA}$ e 9 $T_{FA}$, dois 15:4 e uma soma de 4
  bits em *ripple*, trocável como os outros); limites maiores, se der tempo.
- **Valores de tecnologia** (ASIC, *full-custom*, FPGA) para os custos: perguntados ao
  professor; não entram sem fonte.
- **Ordem (autor, 2026-11-26):** MT-50 → MT-52 → MT-51 → MT-48, MT-53 enxuto e MT-54
  depois da entrega; o tempo é reavaliado entre uma etapa e outra.

### MT-50: Compressão preferida e maior compressor primeiro
- **Objetivo:** regra "maior compressor primeiro" na heurística do otimizador e seletor de
  compressão preferida (AJU-15), cujo circuito aparece mesmo quando é dominado.
- **Depende de:** MT-46
- **Critério de aceite:** com um 15:4 de 8 e 3, as colunas de 15 de `A+B+…+O` vão por um
  15:4 cada; com os custos padrão, as opções do otimizador não mudam; o circuito de cada
  preferência é completo, verificado e marcado; o 32 × 32 não segura a página por mais de
  100 ms.
- **Feito (2026-11-28):** política `Largest` na família da heurística: a fronteira com o
  15:4 barato foi de (24; 7) para (19; 6). Seletor "Compressão preferida" na etapa 1, com
  o circuito, a marca, a coluna na comparação, os níveis e "Usar o circuito da
  preferência" com a etapa 2. A sessão refaz só o circuito escolhido: refazer os três ao
  chegar a resposta levava a maior tarefa do 32 × 32 de 62 para 133 ms.

### MT-51: Comparação melhorada
- **Objetivo:** escolher as colunas, ordenar e destacar as diferenças (níveis, células por
  tipo, área, atraso).
- **Depende de:** MT-50
- **Feito (2026-12-01):** AJU-16. Caixas escolhem as soluções na tabela; um seletor as
  ordena por área, atraso, área × atraso ou níveis, com o circuito do aluno sempre
  primeiro. O menor valor de cada linha de custo sai em negrito, e uma caixa mostra a
  diferença de cada solução para o circuito do aluno. Não dominada continua calculada
  entre todas as soluções pedidas. Destacar só as linhas de custo: o número de células de
  um tipo não é melhor por ser menor.

### MT-52: Contador 31:5
- **Objetivo:** contador 31:5 no núcleo, no VHDL (GHDL e ModelSim), na interface e no
  otimizador; padrão de 26 $A_{FA}$ e 9 $T_{FA}$ na ADR 0005, trocável.
- **Depende de:** MT-50
- **Feito (2026-11-30):** tipo `C315` (31 entradas, 5 saídas) com a rede de dois 15:4 e
  quatro FA, `counter_31_5` no VHDL, código `c315` no arquivo, custo próprio no painel,
  coluna 31:5 nas tabelas só quando usada, e a preferência "até o 31:5" no otimizador,
  cujo modelo passou de quatro para cinco tipos. A verificação guardava só 4 bits por
  célula e passou a guardar 5. Como só há 26 letras, os 31 pontos de teste vêm de oito
  variáveis de 1 bit e 23 produtos de pares: 256 vetores que chegam à contagem 31. No
  GHDL, o 31:5 acerta os 256 e a versão com o último FA trocado erra 149. ModelSim fica
  para o autor conferir.

### MT-55: Contadores por tecnologia
- **Objetivo:** pedido do orientador (2026-12-01): 7:3 e 15:4 otimizados para ASIC e FPGA,
  sem FA por dentro. Números medidos e reproduzíveis, nunca informados (ADR 0006).
- **Depende de:** MT-52
- **Feito (2026-12-01):** estudo em `docs/estudos/contadores-por-tecnologia`.
  - Variantes: as redes de FA do dotree, um 7:3 sem FA por código termômetro (e o 15:4 e
    o 31:5 feitos dele) e a função pura.
  - Prova formal de todas contra a contagem, com um controle que falha.
  - Medidas: Yosys e ABC na sky130 hd, e LUTs em LUT6 e LUT4, divididas pelo FA do mesmo
    fluxo.
  - Resultado: no ASIC, o 7:3 rápido sai com 1,69 $T_{FA}$ e 6,2 $A_{FA}$; na LUT6,
    2,5 $A_{FA}$ e 2 $T_{FA}$; na LUT4, sem ganho.
  - O painel de custos ganhou três botões que aplicam esses conjuntos.
  - O VHDL gerado não mudou.

### MT-56: Origem dos custos e VHDL do conjunto medido
- **Objetivo:** pedido do autor (2026-12-01): conjuntos medidos como opções com a origem
  clara e links para a documentação, os valores livres como antes, e o VHDL certo para o
  conjunto escolhido; links e dicas na interface onde ajudarem.
- **Depende de:** MT-55
- **Feito (2026-12-01):**
  - Núcleo: `CostProfile` e `Costs.profile`, válido só com os valores do conjunto.
  - VHDL: o `counter_7_3` com `termometro` (ASIC) ou `funcional` (FPGA), com o conjunto e
    o endereço do estudo nos comentários (VHD-12).
  - Estudo: medidos o 15:4 e o 31:5 feitos do 7:3 funcional, que no FPGA ocupam menos LUTs;
    os conjuntos de FPGA foram refeitos com eles, e o `tabela.py` imprime os conjuntos.
  - Prova: 10 casos novos corretos no GHDL e no ModelSim e um estragado acusado.
  - Interface: a origem dos custos com links, dicas nos botões e nas colunas, a nota da
    arquitetura no painel do VHDL e links para as specs 06 e 03.

### MT-57: Custos da DE2 no Quartus
- **Objetivo:** pedido do orientador (2026-12-01): custos de área e tempo da síntese no
  Quartus para a DE2, ao lado dos já medidos (ADR 0007).
- **Depende de:** MT-56
- **Feito (2026-12-01):** `quartus.sh` compila as 13 variantes do estudo no Quartus II 13.0
  (EP2C35F672C6), sozinhas (LEs e atraso de pino a pino) e entre registradores (atraso da
  célula), com três sementes. Conjunto `quartusDe2` em LE e ns com o 7:3 funcional; casos
  `c73_de2`, `c154_de2` e `c315_de2` corretos no GHDL e no ModelSim. Contagem de portas e
  portas equivalentes do ASIC no `medir.sh`.

### MT-58: Custos em unidades absolutas
- **Objetivo:** pedido do orientador (2026-12-01): dar área e atraso relativos ao FA, como
  antes, ou em portas lógicas e ns, como a síntese responde (GER-13, ADR 0007).
- **Depende de:** MT-57
- **Feito (2026-12-01):** `Costs.units` (`gatesNs` ou `leNs`), teto de 10 000, seletor no
  painel sem conversão, a unidade em toda área e todo atraso mostrados e no VHDL.

### MT-53: Interface em etapas
- **Objetivo:** versão enxuta: uma barra de etapas (Expressão → Matriz → Redução →
  Soluções e otimizador → Comparação → Verificação e VHDL) que navega pela página atual.
- **Depende de:** MT-51, MT-52

### MT-54: Limites maiores
- **Objetivo:** o degrau 2 dos limites (64 × 64), depois da entrega.
