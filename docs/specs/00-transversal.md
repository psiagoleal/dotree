<!-- Caminho relativo: docs/specs/00-transversal.md -->

# 00 — Requisitos transversais

## Problema

Quem estuda árvores de redução (Wallace, Dadda, AMM) resolve tudo à mão: monta a matriz de
pontos, escolhe os contadores nível a nível, conta área e atraso, desenha o diagrama e
escreve o VHDL. Cada tentativa custa uma folha inteira, então se tenta pouco, e a intuição
de **por que** uma escolha é melhor que outra demora a se formar.

## Resultado esperado

Uma aplicação web em que o estudante:

1. digita uma expressão aritmética sem sinal e vê a matriz de pontos correspondente, em
   pontos coloridos por termo ou em variáveis indexadas ($a_i b_j$);
2. comprime a matriz **ele mesmo**, escolhendo cada FA, HA e o CPA final, e vê na hora o
   efeito de cada escolha sobre a altura das colunas, a área e o atraso;
3. obtém o diagrama de blocos, a tabela de ligações e um VHDL estrutural de modelo do
   circuito que **ele** montou;
4. recebe dica ou resposta **apenas quando pede**, e a resposta chega em duas etapas:
   primeiro o resultado, depois o caminho.

**Fracasso** seria: um app que resolve o exercício pelo aluno ao primeiro clique, ou um
desenho que não corresponde ao circuito (contagem, atraso ou VHDL errados).

## Público

Estudantes de graduação e pós em Circuitos Aritméticos e quem os ensina. O app tem de
funcionar sem instalação, num navegador comum.

## Princípio didático

> O app mostra **as consequências** das escolhas do usuário o tempo todo e **as respostas**
> só quando pedidas, em duas etapas.

| Sempre visível (é retorno sobre o próprio trabalho) | Só sob pedido explícito e confirmação (é resposta) |
|---|---|
| Regras da notação (o que um FA e um HA fazem) | Largura da saída $W$ e $v_{max}$ (D-1) |
| Altura de cada coluna no nível atual | Dica sobre o estado atual |
| Contagem de FA, HA e AND do circuito montado | Próxima jogada sugerida |
| Área e atraso do circuito montado (D-3) | Solução automática (Dadda ou Wallace) |
| Recusa de seleção inválida, com a regra que ela viola | Limite inferior de FA |

- **GER-01** — O sistema DEVE exibir $W$, $v_{max}$, dica, próxima jogada, solução
  automática ou limite inferior somente depois de um pedido explícito do usuário seguido de
  confirmação. Responder ao desafio da largura (EXP-09) também revela $W$.
  *Prova:* teste de ponta a ponta `ajuda-nao-aparece-sem-pedido` (detalhado em `AJU-02`).
- **GER-02** — SE o usuário fizer uma seleção inválida, ENTÃO o sistema DEVE recusá-la
  citando a regra violada, sem indicar qual seria a seleção correta.
  *Prova:* teste do núcleo (cada recusa devolve o código da regra e nenhum identificador de
  ponto além dos selecionados); teste de componente da mensagem.

### Revelação em duas etapas

Quando uma resposta tem um resultado e um caminho até ele, o app revela **primeiro o
resultado** e, num segundo pedido, **o caminho**. O resultado dá ao aluno um alvo para
conferir o próprio raciocínio e tentar de novo; o caminho fica para quando ele ainda não
chegou lá.

| Resposta | Etapa 1: resultado | Etapa 2: caminho |
|---|---|---|
| Largura da saída | $W$ | $v_{max}$ com as entradas no máximo e $W = \lceil \log_2(v_{max}+1) \rceil$, com a substituição |
| Limite inferior | O número | A fórmula (pontos − $W$) e o porquê (cada FA elimina 1 ponto, HA nenhum) |
| Solução automática (cada método) | Métricas finais: níveis, FA, HA, área, atraso | A solução nível a nível |

- **GER-03** — ONDE uma resposta constar da tabela acima, o sistema DEVE revelá-la em duas
  etapas, cada uma com pedido e confirmação próprios, na ordem resultado → caminho.
  *Prova:* teste de ponta a ponta para cada linha da tabela: após a etapa 1, o caminho não
  está renderizado; após a etapa 2, está.

## Glossário (modelo de domínio)

Os mesmos nomes valem na interface, no núcleo, nos testes e no VHDL gerado.

| Termo | Definição |
|---|---|
| **Ponto** | Um bit numa coluna. Tem identidade própria, coluna $j$ (peso $2^j$), **sinal** que carrega, origem e instante de prontidão $t$. Dois pontos podem carregar o mesmo sinal (ver EXP-02). |
| **Sinal** | O fio lógico: um bit de entrada (`e0`), um produto parcial (`a1_b0`), uma saída de célula (`s3`, `k3`) ou um bit do resultado (`R(j)`). |
| **Coluna** | Conjunto de pontos de mesmo peso. Coluna $j$ ↔ $2^j$. |
| **Matriz de pontos** | Os pontos de um nível, organizados por coluna. |
| **Nível** | Uma etapa da compressão. O nível 0 é a matriz inicial; o nível $n+1$ contém os pontos não usados no nível $n$ mais as saídas das células do nível $n$. O CPA é o último nível. |
| **Produto parcial** | Sinal de entrada formado pelo AND dos bits de um monômio com 2 ou mais variáveis. Cada produto parcial distinto é **uma** porta AND de $n$ entradas. |
| **FA** | Somador completo: consome 3 pontos da coluna $j$, produz soma em $j$ e vai-um em $j+1$. Elimina 1 ponto no total. |
| **HA** | Meio-somador: consome 2 pontos da coluna $j$, produz soma em $j$ e vai-um em $j+1$. Não elimina pontos; desloca um para a coluna seguinte. |
| **Contador 7:3, 15:4 e 31:5** | Célula de uma coluna (ADR 0005): consome 7, 15 ou 31 pontos da coluna $j$ e produz a contagem dos que valem 1 em 3, 4 ou 5 bits, o bit $i$ na coluna $j+i$. Elimina 4, 11 ou 26 pontos. (CMP-20) |
| **Vai-um descartado** | Vai-um que cairia numa coluna $\ge W$. Vale sempre 0 (CMP-09) e não vira ponto; elimina 1 ponto. |
| **CPA** | Somador de propagação de vai-um (*ripple*) que fecha a compressão. Aceita colunas com no máximo 2 pontos, exceto a primeira coluna do CPA, que pode ter 3 (o terceiro faz o papel de *carry-in*). É formado por células FA e HA encadeadas (CMP-11). |
| **Largura da saída $W$** | $W = \lceil \log_2(v_{max}+1) \rceil$, com $v_{max}$ o valor da expressão com todas as entradas no máximo. |
| **Circuito completo** | Todas as colunas com no máximo 1 ponto. É o que encerra o exercício. |

## Convenção de custo

| Célula | Área | Atraso |
|---|---|---|
| FA | $1\,A_{FA}$ | $1\,T_{FA}$ |
| HA | $0{,}5\,A_{FA}$ | $0{,}5\,T_{FA}$ |
| Contador 7:3 | $4\,A_{FA}$ (4 FA) | $3\,T_{FA}$ (3 FA em série) |
| Contador 15:4 | $11\,A_{FA}$ (2 contadores 7:3 e 3 FA) | $5\,T_{FA}$ |
| Contador 31:5 | $26\,A_{FA}$ (2 contadores 15:4 e 4 FA) | $9\,T_{FA}$ |
| AND (produto parcial) | contada à parte, fora da área em $A_{FA}$ | $0$ |

A prontidão de cada saída é a maior prontidão entre as entradas mais o atraso da célula;
todas as saídas de uma célula ficam prontas juntas, inclusive as do contador. Sem custo
próprio, o contador custa o que custa a sua rede de FA, com o custo do FA em vigor.
Todo ponto de entrada nasce em $t = 0$. O atraso do circuito é a maior prontidão entre os
bits do resultado. A tabela acima é o **padrão**; desde a v0.3 o usuário pode trocar os
quatro custos de FA e HA (D-2, GER-12). Os números da spec, dos casos de referência e das
soluções de exemplo são todos com o padrão.

- **GER-04** — O sistema DEVE calcular área e atraso pela convenção acima, com os custos em
  vigor.
  *Prova:* casos de referência R2, R3 e R4 no núcleo, com o padrão.
- **GER-12** — O sistema DEVE permitir trocar a área e o atraso do FA e do HA, cada um em
  múltiplos de 0,01 de 0,01 a 100 (em $A_{FA}$ e $T_{FA}$), e restaurar o padrão com um
  botão. Com os custos novos, o sistema DEVE recalcular a prontidão de todos os pontos, as
  métricas, o caminho crítico, a ordem canônica dos pontos, as soluções automáticas, a
  solução ótima e a comparação. Trocar os custos NÃO DEVE contar como ajuda nem entrar no
  desfazer; o desfazer continua percorrendo as células, já com os custos novos. Os custos
  vão no arquivo do exercício (SAL-02) e passam para a próxima matriz montada. SE um custo
  estiver fora da faixa ou tiver mais de duas casas decimais, ENTÃO o sistema DEVE
  recusá-lo nomeando o campo, sem mudar nada. A AND continua fora da área. Os contadores
  aceitam área e atraso próprios na mesma faixa (`c73Area`, `c73Delay`, `c154Area`,
  `c154Delay`, opcionais); em branco, o contador custa a sua rede de FA, que o campo mostra
  como dica. Três botões aplicam de uma vez os **custos medidos por síntese** (MT-55, ADR
  0006): ASIC sky130 rápido, FPGA com LUT6 e FPGA com LUT4, com os números de
  `docs/estudos/contadores-por-tecnologia`. Os custos DEVEM dizer de onde vieram (MT-56):
  o padrão, um conjunto medido ou valores do usuário. O painel DEVE mostrar essa origem com
  link para a convenção de custo ou para o conjunto no estudo, uma dica com o método em cada
  botão e o botão do conjunto em vigor marcado. O conjunto fica só enquanto os valores são
  os dele: editar um valor torna os custos do usuário. O conjunto escolhe a arquitetura do
  7:3 no VHDL (VHD-12). Um quarto botão, **Quartus, DE2** (MT-57, ADR 0007), aplica os
  custos medidos no Quartus II 13.0 para a DE2, em LE e ns (GER-13), com texto de origem
  próprio.
  *Prova:* teste do núcleo com um caso calculado à mão em que o caminho crítico muda de
  ramo (`A+B+C+2(D+E)`, larguras 1: com o padrão, 2 $T_{FA}$ pelas células 1, 3 e 4; com
  FA de atraso 0,4, 1,5 $T_{FA}$ pelas células 2, 3 e 4; com FA 1,2 e HA 0,7 de área,
  3,3 $A_{FA}$); proptest: montar com uns custos é igual a montar com o padrão e trocar
  depois, em todo passo do desfazer; teste da busca ótima com custos (ver AJU-12); testes
  do arquivo (sem custos abre com o padrão; com custos, ida e volta); testes de componente
  e de ponta a ponta de mudar, recarregar, passar para outra matriz e restaurar; testes
  de componente do custo próprio do contador (aplicar, resumo, restaurar, recusa); testes
  de unidade dos três conjuntos medidos (valores do estudo, na faixa) e de componente dos
  botões (aplicam, mostram no resumo, descartam o que foi digitado, voltam ao padrão,
  desligados abaixo de 768 px); as provas formais e o controle do estudo (`medir.sh`).

- **GER-13** — O sistema DEVE permitir dar os custos em **unidades absolutas** (MT-58, ADR
  0007), além das relativas ao FA: "Portas lógicas de 2 entradas e ns" ou "Elementos lógicos
  (LE) e ns, como no Quartus", escolhidas num seletor do painel de custos. Nas unidades
  absolutas, cada custo vai de 0,01 a 10 000; nas relativas, de 0,01 a 100, como antes.
  Trocar a unidade NÃO DEVE converter os valores, e uma nota DEVE dizer isso. As métricas
  continuam sendo somas das células, nas mesmas unidades, e TODA área e TODO atraso
  mostrados (métricas, painéis de solução, otimizador, perfil, comparação, cabeçalhos do
  painel de custos e do VHDL) DEVEM levar a unidade em vigor. As unidades vão no arquivo
  (`costs.units`, SAL-02), e restaurar o padrão volta às unidades relativas.
  *Prova:* testes do núcleo `cost_units` (sem unidades por padrão, nome no JSON, teto
  absoluto, soma em LE, cabeçalho do VHDL em portas, LE e ns, nos dois idiomas) e
  `cost_profiles` (a DE2 só vale com LE e ns); testes de unidade de `unitNames` e de
  `parseCost` com o teto absoluto; testes de componente do seletor (portas e ns somam
  73 portas em R2, valor acima de 100, recusa ao voltar às relativas, LE nos cabeçalhos,
  restaurar) e do botão da DE2 (aplica, LE e ns nas métricas, origem e link); teste de
  ponta a ponta da DE2 e das unidades.

## Requisitos não-funcionais

- **GER-05** — O sistema DEVE executar todo o processamento no navegador, sem servidor de
  aplicação e sem enviar a expressão ou o circuito para fora do dispositivo.
  *Prova:* o artefato de produção é um site estático; teste de ponta a ponta que bloqueia a
  rede após o carregamento e completa R2.
- **GER-06** — QUANDO o usuário formar ou desfizer uma célula numa matriz de até 1024
  pontos, o sistema DEVE atualizar matriz e métricas em menos de 100 ms (percentil 95).
  *Prova:* teste de ponta a ponta no Chromium do CI, com 50 operações sobre a matriz de
  32 × 32 bits (medido no MT-25a: mediana 15,6 ms, p95 18 ms); e, com o maior perfil
  aceito (26 pontos, `{6,7,7,6; 1,1,1,1,1,1,1}`), durante a busca da solução ótima no
  *worker* (MT-42: montar o perfil 56 ms, contra cerca de 770 ms antes; p95 15 ms); e
  com R1 durante a busca do otimizador no *worker* (MT-46: montar 51 ms, p95 15 ms). No
  32 × 32, as opções da heurística chegam em cerca de 1,1 s, e a tarefa mais longa da
  página enquanto isso, a de refazer as opções pelas regras, leva cerca de 65 ms.
  *Nota (MT-25a):* aplicar, desfazer e refazer uma solução inteira não é formar uma célula
  e fica fora do GER-06. No 32 × 32 com o Dadda (930 células antes do CPA), aplicar levou
  cerca de 850 ms, desfazer 270 ms e refazer 700 ms; o tempo vai quase todo para o
  navegador desenhar cerca de 44 mil elementos (níveis, diagrama e tabela de ligações),
  não para o núcleo.
- **GER-07** — O sistema DEVE permitir selecionar pontos e formar células pelo teclado, e a
  visão de variáveis indexadas (VIS-01) DEVE distinguir os termos sem depender de cor.
  *Prova:* teste de ponta a ponta só com teclado completando R2; auditoria automática de
  acessibilidade (axe) sem violação grave ou crítica.
- **GER-08** — O sistema NÃO DEVE coletar telemetria nem exigir conta.
  *Prova:* teste de ponta a ponta que registra as requisições e confere que todas vão para a
  própria origem do site.
- **GER-09** — SE o módulo WebAssembly não carregar, ENTÃO o sistema DEVE mostrar uma tela de
  erro com o motivo e um link para abrir *issue*, em vez de uma interface quebrada.
  *Prova:* teste de ponta a ponta com o arquivo `.wasm` bloqueado.
- **GER-10** — ENQUANTO a largura da janela for menor que 768 px, o sistema DEVE manter
  matriz, diagrama e VHDL visíveis em modo leitura e desabilitar a formação de células, com
  um aviso (D-4).
  *Prova:* teste de ponta a ponta com janela de 390 px.
- **GER-11** — O sistema DEVE oferecer no cabeçalho, a qualquer momento e em qualquer
  largura de janela, a seção "Como usar", com os passos, os atalhos de teclado, o que cada
  ajuda revela e como é contada, as limitações e as referências (só públicas, ADR 0004).
  Abri-la NÃO DEVE pedir confirmação nem contar ajuda, e o texto NÃO DEVE depender do
  exercício aberto, para não revelar resposta de nenhum. Fechá-la (botão ou Esc) DEVE
  devolver o foco ao botão que a abriu, e os atalhos da página não agem enquanto ela está
  aberta.
  *Prova:* teste de componente (abre sem diálogo de confirmação, mostra as cinco partes nos
  dois idiomas, fecha pelo botão e por Esc e devolve o foco); teste de unidade dos atalhos
  dentro de um diálogo; teste de ponta a ponta que abre a seção no meio de um exercício,
  em janela larga e de 390 px, e confere que o registro de ajudas não mudou; auditoria axe
  com a seção aberta nos dois temas (GER-07).

## Casos de referência

Exemplos **próprios do projeto**, conferidos por simulação exaustiva antes do código. Viram
testes do núcleo e não podem regredir.

**R1 — soma de produtos com coeficiente 3.**
$R = A \times B + C \times D + 3(E+F) + G$, com $A$ e $B$ de 3 bits, $C$, $D$ e $E$ de
2 bits, $F$ e $G$ de 1 bit.

| Grandeza | Valor |
|---|---|
| Monômios após expandir e decompor | $AB$, $CD$, $E$, $2E$, $F$, $2F$, $G$ |
| Pontos na matriz inicial | 20 (9 de $AB$ + 4 de $CD$ + 4 de $E$ + 2 de $F$ + 1 de $G$) |
| Altura das colunas $2^0..2^6$ | 5, 7, 5, 2, 1, 0, 0 |
| Portas AND | 13 |
| $v_{max}$ e $W$ | 71 e 7 |
| Limite inferior de FA | $20 - 7 = 13$ |
| Combinações de entrada | $2^{14} = 16\,384$ |

**R2 — uma solução de R1** (o teste a reproduz célula a célula; a tabela de ligações
completa está em `05-diagrama.md`):

| Células formadas sobre o nível | Células |
|---|---|
| 0 | FA1 e FA2 em $2^1$; HA3 em $2^2$ |
| 1 | FA4 em $2^1$; FA5 e FA6 em $2^2$; FA7 em $2^3$ |
| 2 | FA8 em $2^0$; FA9 em $2^2$; FA10 em $2^3$; HA11 em $2^4$ |
| 3 (CPA) | de $2^0$ a $2^5$: FA12, FA13, HA14, FA15, FA16, HA17 (a coluna $2^0$ entra com 3 pontos) |

Resultado: **13 FA, 4 HA, 13 AND, área 15 $A_{FA}$, atraso 6 $T_{FA}$, 16 384 casos
corretos.** Existe outra solução com 13 FA e 3 HA (14,5 $A_{FA}$) e atraso 6,5 $T_{FA}$: o
exemplo tem um compromisso real entre área e atraso.

**R3 — trivial.** $R = A$ com $A$ de 4 bits: 4 pontos, um por coluna, nenhuma célula,
$W = 4$, atraso 0.

**R4 — multiplicador 4×4.** $R = A \times B$, 4 bits cada: 16 pontos, alturas
1, 2, 3, 4, 3, 2, 1, 16 AND, $W = 8$, limite inferior de 8 FA.

## Fora de escopo da versão atual (vale para todas as specs)

A lista acompanha o `main` (ADR 0004): o que sai dela vira critério numa spec e entra no
`CHANGELOG.md`. Cada item aponta para o ticket que o trataria, em
[`plano-pos-v0.1.md`](../plano-pos-v0.1.md).

- Números com sinal (complemento de dois, Baugh-Wooley), subtração e Booth (MT-33, MT-34).
- Células compostas além dos contadores 7:3, 15:4 e 31:5: compressor 4:2, blocos AMM e
  multiplicadores hierárquicos (MT-32, MT-27). Contadores nas soluções automáticas. Na entrada por alturas, o nome do bloco
  conhecido aparece só como ajuda (AJU-12).
- CPA que não seja *ripple* (MT-36).
- Mais de 32 bits por variável, 64 bits de entrada ou 1024 pontos (MT-24, MT-25); fatias de
  variáveis (MT-26); múltiplos pré-computados e multiplicação por constantes (MT-37,
  MT-39).
- Matriz módulo $2^n \pm 1$ (MT-35).
- Exportação em CSV.
- Contas de usuário, servidor, compartilhamento por link (D-6).
- Síntese para FPGA dentro do app: área e atraso seguem o modelo unitário acima, não
  números de síntese.
- Medir se o app de fato melhora o aprendizado (estudo com alunos): desejável, fora do
  software.
