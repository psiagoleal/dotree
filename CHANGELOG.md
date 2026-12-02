<!-- Caminho relativo: CHANGELOG.md -->

# Changelog

Todos os registros notáveis deste projeto são documentados aqui.
O formato segue [Keep a Changelog](https://keepachangelog.com/pt-BR/1.1.0/)
e este projeto adere ao [Versionamento Semântico](https://semver.org/lang/pt-BR/).

## [Não lançado]

## [0.4.0] - 2026-12-02

Quarta versão, com os pedidos da reunião com o orientador depois da v0.3.0: compressão
preferida no otimizador, contador 31:5, comparação melhorada, custos medidos por síntese
(ASIC sky130, FPGA com LUT6 e LUT4, e a placa DE2 no Quartus II 13.0), a origem dos custos
com o VHDL do conjunto em vigor, custos em unidades absolutas (portas ou LE e ns) e os
vídeos de cada funcionalidade, gravados pelo Playwright e anexados a esta release.

### Adicionado
- **Compressão preferida no otimizador:** vista a etapa 1, um seletor oferece
  "Automática" ou "maior compressor primeiro" com FA e HA, até o 7:3 ou até o 15:4. O
  circuito da preferência forma, em cada coluna e desde o primeiro nível, o maior
  compressor que cabe; aparece mesmo quando é pior, marcado "Dominado" ou "Não
  dominado", entra na comparação e, com a etapa 2, mostra os níveis e pode substituir o
  circuito num passo de desfazer. Com os custos padrão o 15:4 custa a rede de 11 FA e só
  empata ou perde, e a marca mostra isso (AJU-15, MT-50).
- **Contador 31:5:** 31 pontos de uma coluna formam um contador 31:5, com a contagem em 5
  bits (`s<n>`, `k<n>`, `k<n>_2` a `k<n>_4`). O custo padrão é o da rede do VHDL, dois
  15:4 e uma soma de 4 bits em *ripple* com a 31ª entrada como vem-um: 26 $A_{FA}$ e 9
  $T_{FA}$, trocável nos custos das células. Entra nas métricas, nas tabelas (a coluna
  31:5 só aparece quando há um), na comparação, no diagrama, no arquivo (`c315`), no VHDL
  (`counter_31_5`, conferido no GHDL) e no otimizador, que ganha a preferência "até o
  31:5" e só o usa sozinho quando ele custa menos que a rede (CMP-20, VHD-11, AJU-14,
  AJU-15, ADR 0005, MT-52).
- **Custos medidos por síntese:** o painel de custos ganhou três botões, "ASIC sky130,
  rápido", "FPGA com LUT6" e "FPGA com LUT4", que aplicam área e atraso medidos com Yosys
  e ABC. Cada célula é sintetizada sozinha e dividida pelo FA do mesmo fluxo. O estudo em
  `docs/estudos/contadores-por-tecnologia` traz:
  - um 7:3 sem FA por dentro, por código termômetro, provado igual à contagem em todas as
    entradas, como o 15:4 e o 31:5 feitos dele;
  - as tabelas e o script que refaz tudo.

  No ASIC, o 7:3 rápido sai com 1,69 $T_{FA}$ (6,2 $A_{FA}$); na LUT6, com 2,5 $A_{FA}$ e
  2 $T_{FA}$ (GER-12, ADR 0006, MT-55).
- **Origem dos custos e VHDL do conjunto medido:** os custos dizem de onde vieram (o padrão,
  um conjunto medido ou valores seus), com link para a convenção de custo ou para o
  conjunto no estudo, dica com o método em cada botão e o conjunto em vigor marcado.
  - Editar um valor torna os custos seus. O conjunto vai no arquivo (`costs.profile`).
  - Com um conjunto medido, o `counter_7_3` do VHDL é a arquitetura que foi medida: por
    código termômetro, sem FA, para ASIC; só a soma para FPGA. O 15:4 e o 31:5 são feitos
    dele. O painel do VHDL diz qual sai e por quê.
  - Conferido no GHDL e no ModelSim ASE 10.1d, inclusive um termômetro estragado de
    propósito.
  - Com o 7:3 funcional por dentro, o 15:4 e o 31:5 do FPGA ficaram menores, e os
    conjuntos foram refeitos: LUT6 7,5 e 18,5 $A_{FA}$; LUT4 11,5 e 27.
  - Links para a documentação no painel de custos, no do VHDL (spec 06) e na ajuda do
    otimizador (spec 03) (GER-12, VHD-12, ADR 0006, MT-56).
- **Comparação melhorada:** caixas escolhem quais soluções aparecem na tabela, e um
  seletor as ordena por área, atraso, área × atraso ou níveis (o seu circuito fica
  sempre primeiro). O menor valor de cada linha de custo sai em negrito, e uma caixa
  mostra a diferença de cada solução para o seu circuito, como "17 (+2)". O que é não
  dominado continua calculado entre todas as soluções pedidas. Nada disso conta ajuda nem
  vai para o arquivo (AJU-16, MT-51).

- **Custos da DE2 medidos no Quartus:** um quarto botão, "Quartus, DE2", aplica os custos
  do Cyclone II EP2C35F672C6 medidos no Quartus II 13.0 Web Edition, em LE e ns, como o
  relatório do Quartus: FA e HA com 2 LE e 0,86 ns, 7:3 com 8 LE e 2,78 ns, 15:4 com 22 LE
  e 4,54 ns, 31:5 com 55 LE e 5,70 ns. Cada célula foi compilada entre registradores, com
  a mediana de três sementes do *fitter*. O estudo mostra também o atraso de pino a pino,
  dominado pelos pinos, e explica por que o app não o usa. Na DE2, o 7:3 sozinho não ganha
  da rede de FA, mas o 15:4 e o 31:5 feitos dele são 12% e 23% mais rápidos com a mesma
  área (GER-12, VHD-12, ADR 0007, MT-57).
- **Custos em unidades absolutas:** um seletor no painel de custos troca A_FA e T_FA por
  portas lógicas e ns ou por LE e ns, até 10 000. Métricas, soluções, otimizador, perfil,
  comparação e o cabeçalho do VHDL mostram a unidade em vigor, que vai no arquivo
  (`costs.units`). O estudo ganhou a contagem de portas (HA com 2, FA com 5, 7:3 com 20) e
  as portas equivalentes do ASIC, que respondem por que o HA custa o mesmo que o FA nos
  conjuntos de FPGA: numa LUT, os dois ocupam o mesmo (GER-13, ADR 0007, MT-58).
- **Vídeos gerados pelo Playwright:** `pnpm run videos` (em `app/web`) faz a build, grava
  13 vídeos de 1280 × 720, um por funcionalidade, e um completo, com legenda em português,
  o ponteiro do mouse à vista e o trecho comentado destacado. O roteiro (`videos/roteiro.ts`)
  usa os mesmos seletores do e2e, e cada cena termina em verificações, para quebrar se o
  app mudar. Os vídeos saem em WebM e, havendo `ffmpeg`, também em MP4; vão como anexos da
  release, não para o repositório (MT-48).

### Corrigido
- **A nota de arquitetura do VHDL quebrava com um conjunto novo.** O mapa dos nomes dos
  conjuntos aceitava qualquer chave e não acusou a falta da DE2; agora é tipado por
  conjunto, e um conjunto sem nome não compila (MT-57).
- **`medir.sh` às vezes deixava uma medida de ASIC vazia** quando todas as células rodavam
  em paralelo. Isolada, a medida é sempre a mesma; agora ela é repetida até 3 vezes quando
  vem vazia (MT-57).
- **Teste instável do otimizador num perfil.** No teste, a busca do otimizador era
  simulada e terminava antes da busca do ótimo, que rodava no *worker* de verdade. Quando
  o ótimo terminava com o diálogo aberto, o painel de soluções era recriado e o diálogo
  sumia. Agora o teste espera o ótimo, como acontece no app, onde as duas buscas usam o
  mesmo *worker* em ordem (MT-46).
- **O otimizador deixava de fora contadores baratos.** As regras da heurística só usavam
  um 15:4 quando a coluna precisava descer 14 pontos de uma vez. Com um 15:4 de 8
  $A_{FA}$ e 3 $T_{FA}$, as duas colunas de 15 pontos de `A+B+…+O` davam (24; 7) com um
  7:3 e FA; com a regra nova do maior compressor primeiro, dão (19; 6) com um 15:4 em
  cada coluna. Com os custos padrão, as opções não mudam (AJU-14, MT-50).

## [0.3.0] - 2026-11-19

Terceira versão, a da entrega do mestrado: ao exercício da v0.2 somam-se a solução Dadda
(Parhami), os contadores 7:3 e 15:4, os custos configuráveis de cada célula, limites de até
32 bits por variável, 64 bits de entrada e 1024 pontos (o multiplicador 32 × 32) com zoom
da matriz e do diagrama, a busca da solução ótima num *worker* e o otimizador, com as
opções não dominadas em área e atraso. O VHDL dos 18 casos de referência foi conferido à
mão no ModelSim ASE 10.1d: compilou sem avisos, os 14 casos corretos (entre eles os
contadores, os nomes `S` e `K` e o 32 × 32) deram todos os casos certos nas versões
estrutural, comportamental e da placa, e os 4 estragados de propósito acusaram erro só na
versão estragada.

### Adicionado
- **Otimizador**, em expressões e perfis de alturas: as opções não dominadas em área e
  atraso, com os custos em vigor, com FA, HA e os contadores que custam menos que a rede
  de FA. Ele segue o fluxo das soluções: métricas, níveis e "Usar a opção $n$", cada um
  confirmado e contado (`help.optimizer`, `help.optimizerPath`, `help.optimizerApplied`
  no arquivo, opcionais). As opções entram na comparação. A busca é exata enquanto cabe no
  limite de tentativas, e a tela diz até que área. Acima de 64 pontos roda uma
  heurística, que a tela nomeia, com regras nível a nível e as soluções de Dadda, Dadda
  (Parhami) e Wallace, e nenhuma opção é dominada por elas. Em R1, a busca é exata até
  15,5 $A_{FA}$ e dá (14,5; 6) e (15; 5,5). Nos 11 perfis de referência, a opção de
  menor área é o ótimo. A busca roda no *worker*, e formar e desfazer durante ela levam
  15 ms no percentil 95 (AJU-14, GER-06, MT-46).
- **Limites maiores:** até 32 bits por variável, 64 bits de entrada e 1024 pontos, o
  bastante para um multiplicador 32 × 32 (saída até 128 bits, sem inteiro largo). O
  Dadda do 32 × 32 (899 FA e 31 HA antes do CPA) é verificado pela amostra de $2^{20}$
  vetores, e o VHDL dele passa no GHDL. Formar e desfazer na matriz de 1024 pontos levam
  18 ms no percentil 95 (GER-06, EXP-06, EXP-08, MT-25a).
- **Zoom da matriz e do diagrama:** diminuir, aumentar e "Ajustar à largura" (25% a 150%),
  um para todos os níveis e soluções e outro para o diagrama; o que não cabe rola de lado.
  A tabela de ligações rola na própria caixa, com o cabeçalho à vista (VIS-05, DIA-08,
  MT-25a).
- Solução **Dadda (Parhami)**, ao lado de Dadda e Wallace, em expressões e perfis de
  alturas: as alturas-alvo de Dadda com um FA sempre que a coluna acima do alvo tem 3
  pontos livres, a variante da fig. 8.14 do Parhami. Mesmo fluxo das outras soluções
  (duas etapas, regra numa frase, "Usar a solução de Dadda (Parhami)"), contagem própria
  no registro de ajudas e no arquivo (`help.parhami`, `help.parhamiPath`,
  `help.parhamiApplied`, opcionais; esquema 1 mantido) e uma coluna na comparação. Em R1:
  13 FA, 5 HA, 15,5 $A_{FA}$ e 7 $T_{FA}$, contra 17 $A_{FA}$ do Dadda clássico. A
  próxima jogada e as dicas continuam sendo as do Dadda clássico (AJU-13, MT-44).
- **Custos das células** configuráveis: área e atraso do FA e do HA, cada um de 0,01 a
  100 em múltiplos de 0,01, num painel abaixo das métricas, com "Restaurar o padrão" (FA 1
  e 1, HA 0,5 e 0,5). Prontidão, métricas, caminho crítico, ordem dos pontos, soluções,
  solução ótima (refeita com os custos novos), comparação e cabeçalho do VHDL seguem os
  custos. Trocar não conta como ajuda nem entra no desfazer; os custos vão no arquivo
  (`costs`, opcional e só escrito quando difere do padrão; esquema 1 mantido) e passam
  para a próxima matriz (GER-12, MT-45).
- **Contadores 7:3 e 15:4** (ADR 0005): selecionar 7 ou 15 pontos de uma coluna (pelo
  mouse ou pelo teclado) forma um contador, que põe a contagem em 3 ou 4 colunas (`s<n>`,
  `k<n>`, `k<n>_2`, `k<n>_3`). Custo padrão tirado da rede de FA do VHDL (7:3: 4 $A_{FA}$
  e 3 $T_{FA}$; 15:4: 11 e 5), que segue o custo do FA, ou próprio, nos campos novos do
  painel de custos (em branco, a rede; `costs.c73Area` etc. no arquivo, opcionais). O
  contador aparece com borda dupla nos painéis, nas métricas, na tabela de alturas
  (colunas 7:3 e 15:4), na tabela de ligações (coluna "Entradas" e "Bits 2 e 3"), no
  diagrama (bloco `C73_<n>`), na comparação, na verificação e no VHDL
  (`counter_7_3.vhd`, `counter_15_4.vhd`, conferidos no GHDL). A recusa de contagem passa
  a citar os contadores. As soluções automáticas continuam com FA e HA (CMP-20, VHD-11,
  MT-32a, MT-32b).

### Corrigido
- Revelar o nome do bloco de um perfil (AJU-12) não regravava o exercício salvo
  automaticamente até a ação seguinte. Agora regrava na hora, como as outras ajudas.
- "Como usar": tirada a frase que dizia que a busca da solução ótima podia travar a página,
  o que deixou de ser verdade no MT-42; e a lista de células agora inclui os contadores.
- VHDL de expressões com as variáveis `N`, `V`, `I`, `J` ou `W`: o VHDL não distingue
  maiúsculas, e o laço, a variável e a função do testbench e a constante `W` da versão
  comportamental escondiam essas portas, então o testbench (ou a versão comportamental)
  não compilava. Os nomes locais agora têm mais de uma letra, e a constante se chama
  `R_WIDTH`.
- VHDL de expressões com a variável `S` ou `K` sozinha: o bit 1 de `S` se chamava `s1`,
  o mesmo nome da soma do FA1, e o topo declarava o sinal duas vezes. O bit sozinho de `S`
  e `K` agora se chama `s1_in` e `k1_in`, no diagrama, nas tabelas e no VHDL; os produtos
  parciais (`a0_s1`) não mudam (spec 05, MT-49).

### Alterado
- A busca da **solução ótima** de um perfil roda no *worker* da verificação, e não mais na
  página: abrir o maior perfil aceito (26 pontos) deixou de travar a tela por cerca de
  0,7 s (agora 56 ms), e formar e desfazer células durante a busca seguem abaixo de 100 ms.
  Enquanto ela roda, a tela diz "Buscando a solução ótima…"; a resposta só é aceita se
  ainda valer para os custos em vigor e se o circuito, refeito pelas regras, atingir o
  perfil. Sem o *worker*, a busca roda na página, como antes (AJU-12, GER-06, MT-42).
- O núcleo mede tempos e áreas em centésimos de $T_{FA}$ e $A_{FA}$, e não mais em meias
  unidades; com o padrão, todos os números continuam os mesmos (GER-04, MT-45).
- Decisão D-2: o custo deixa de ser fixo; a convenção da spec 00 vira o padrão (MT-45).

## [0.2.0] - 2026-11-12

Segunda versão: ao exercício da v0.1 somam-se a constante aditiva, as soluções de Dadda e
de Wallace aplicáveis, a tabela de alturas, a comparação de soluções, o topo para a placa
DE2, a versão comportamental do VHDL, a entrada por perfil de alturas com a solução ótima
e o guia "Como usar". O VHDL dos 11 casos de referência foi conferido à mão no ModelSim
ASE 10.1d: compilou sem avisos, os 8 casos corretos deram todos os casos certos nas
versões estrutural, comportamental e da placa, e os 3 estragados de propósito acusaram
erro.

### Adicionado
- "Como usar", no cabeçalho, em português e inglês: os passos (expressão ou perfil de
  alturas, largura, compressão, CPA, verificação e exportação), os atalhos de teclado, o
  que cada ajuda revela e como é contada, as limitações e as referências públicas. Abre
  sem confirmação, não conta ajuda e não depende do exercício aberto; Esc ou "Fechar"
  devolvem o foco ao botão. Os atalhos da página não agem com um diálogo aberto
  (GER-11, MT-40b).
- README da v0.2: o que o app faz, passo a passo, limitações (cada uma com o critério ou
  o ticket que a trataria), metodologia e referências públicas (Parhami, caps. 8, 11 e 12;
  Wallace, 1964; Dadda, 1965; manual da DE2). ADR 0004: uma spec só, viva, atualizada no
  mesmo PR que muda o app, e só referências de acesso público; a spec 00 passa a listar o
  fora de escopo da versão atual. Tickets MT-41 e MT-42 para as limitações da entrada por
  alturas (MT-40a).
- Entrada por alturas: o campo da expressão aceita `{2,2,3; 1,1,1,1}`, as alturas das
  colunas de entrada e, depois do `;`, as de saída, da mais significativa para a menos
  (a notação dos contadores paralelos generalizados do cap. 8 do Parhami, com a saída
  também por alturas). Cada ponto vira uma variável de 1 bit, sem larguras a informar, e
  há um exemplo pronto. Um painel mostra o perfil pedido, as colunas ainda acima dele e,
  quando atingido, a área e o atraso do circuito. Ao lado de Dadda e Wallace, a **solução
  ótima** (menor área, depois menor atraso), em duas etapas e aplicável, e o nome do
  bloco conhecido (FA, HA, somador, *carry-save*, contador ou compressor) são ajudas
  pedidas e contadas (`help.optimal`, `help.optimalPath`, `help.optimalApplied`,
  `help.block`, opcionais; esquema 1 mantido). Perfis que nenhum circuito atinge são
  recusados com a coluna. O ótimo reproduz os 11 perfis de referência do projeto,
  conferidos à mão e por uma busca exaustiva independente (EXP-16, EXP-17, CMP-19,
  AJU-12, MT-31).
- Comparação de soluções: o seu circuito ao lado das soluções de Dadda e de Wallace já
  pedidas, com área, atraso, FA, HA, AND, níveis, largura do CPA, células no caminho
  crítico, área × atraso, área × atraso² e quem é não dominada; a tabela de alturas de
  cada solução entra quando os níveis dela foram vistos. A comparação não revela nem conta
  ajuda (AJU-11, MT-38, versão mínima).
- Tabela de alturas: a altura de cada coluna em cada nível, com os FA e HA formados sobre
  ele, o nível atual e, no fim, o resultado; sempre visível e exportável em Markdown
  (`dotree-alturas.md`), na forma tabular da fig. 8.11 do Parhami (CMP-18, MT-30).
- Solução de Wallace ao lado da de Dadda, com o mesmo fluxo: métricas, depois os níveis
  com a regra do método numa frase, e "Usar a solução de Wallace". A regra é a da
  fig. 8.10 do Parhami: todos os FA que cabem em cada coluna, HA só
  quando ela ainda passaria do alvo $2\lfloor h/3 \rfloor + (h \bmod 3)$. Cada método
  tem a própria contagem no registro de ajudas e no arquivo do exercício
  (`help.wallace`, `help.wallacePath`, `help.wallaceApplied`, opcionais; esquema 1
  mantido) (AJU-10, MT-29).
- Constante somada: `A + 36` e `3(A + 1)` passam a valer. As constantes se juntam num termo
  só, com cor própria, e cada bit 1 vira um ponto fixo em 1 (`one`, mostrado como 1), que o
  aluno comprime como os outros; a constante entra em $W$, na verificação e no VHDL
  (`one <= '1'`). Uma expressão só com constantes é recusada (EXP-13, EXP-15, MT-28).
- Placa DE2: com até 18 bits de entrada, o VHDL traz um topo `<nome>_de2` que lê as
  variáveis das chaves `SW` e mostra o resultado nos LEDs `LEDR` e, em hexadecimal, nos
  displays `HEX0` a `HEX7`; um testbench próprio; e o projeto do Quartus II (`.qpf` e
  `.qsf`) com a EP2C35F672C6 e os 92 pinos da placa. O painel diz se esses arquivos vieram
  ou por que não. Compilado no Quartus II 13.0 e simulado no GHDL e no ModelSim (spec 10,
  MT-22).
- "Usar esta solução": depois de ver a solução de Dadda nível a nível, o aluno pode trocar
  o próprio circuito por ela, com confirmação. A troca é um só passo de desfazer, conta no
  registro de ajudas do resumo e vai para o arquivo do exercício (`help.solutionApplied`,
  opcional, esquema 1 mantido). Não aparece no modo leitura (AJU-09, MT-20).
- VHDL comportamental: `<nome>_comportamental.vhd` tem as mesmas portas do topo e calcula
  a expressão com `numeric_std`, sem células, para comparar no Quartus o circuito montado
  com o que o sintetizador escolhe. O testbench confere as duas versões e informa o
  resultado de cada uma; o CI e o ModelSim ASE 10.1d simulam as duas (VHD-10, MT-21).

### Alterado
- O aviso "Em construção" no pé da página deu lugar a uma nota que não envelhece: tudo
  roda no navegador, o exercício fica salvo e pode ser exportado, e cada regra está na
  especificação, com o link (MT-43).
- "Baixar tabela (Markdown)" virou "Baixar tabela de ligações (Markdown)", para não se
  confundir com a tabela de alturas.
- O botão "Solução automática" virou "Solução de Dadda", e os textos da solução (etapa 2,
  usar, registro de ajudas, aviso de aplicação) passaram a nomear o método.
- O código de erro `constantTerm` deu lugar a `noVariables` (expressão sem variável).
- Os nomes `dut`, `seg7`, `SW`, `LEDR` e `HEX0` a `HEX7` não servem mais como nome da
  entidade, porque o topo da placa os usa (PLA-07).
- O testbench gerado instancia também a versão comportamental: as mensagens finais passam
  a ser "ESTRUTURAL: …" e "COMPORTAMENTAL: …", e a simulação falha se qualquer uma errar.

### Segurança
- `minimatch` forçado para 11.0.1 (override do pnpm) por causa de GHSA-g3hv-75wg-m249
  (CVE-2026-118764, moderada, negação de serviço por padrão de glob). Só o lint usa o
  pacote, com os padrões da nossa configuração, e nada dele vai para o site. O override
  sai quando o ESLint e o typescript-eslint aceitarem a 11.

## [0.1.0] - 2026-11-05

Primeira versão de uso: da expressão à matriz de pontos, compressão feita pelo aluno com
FA, HA e CPA, ajuda sob demanda em duas etapas, diagrama de blocos, tabela de ligações,
verificação exaustiva no navegador e VHDL-93 com testbench, em português e inglês.

### Adicionado
- O exercício fica salvo neste navegador a cada ação e revelação, e a visita seguinte
  oferece retomá-lo ou descartá-lo. Com o armazenamento bloqueado ou cheio, o app funciona
  normalmente e avisa uma vez que o progresso não será lembrado. Um estado salvo
  corrompido ou de esquema antigo não é aberto: a página explica o motivo e oferece baixar
  o conteúdo antes de descartá-lo (MT-15b).
- Exportar e abrir o exercício como arquivo JSON com versão de esquema (expressão,
  larguras, células por nível, células pendentes, resposta do desafio da largura e
  registro de ajudas). Ao abrir, o núcleo refaz cada célula pelas regras; arquivo
  malformado, de outro tipo, de esquema antigo ou futuro, com expressão inválida ou célula
  inconsistente é recusado com o motivo, sem mexer no exercício aberto. O que já tinha sido
  revelado (W, a conta de W, limite inferior, solução) volta à tela sem pedir confirmação
  nem contar de novo. Novo módulo `state` no núcleo, que passou a depender de `serde` e
  `serde_json` (MT-15a).
- Interface: verificação do circuito completo num *worker* (o R2 dá "16.384 casos,
  exaustivo, 0 erros"), com barra de progresso depois de 0,5 s, cancelamento sem resultado
  parcial e, se algum caso falhar, o primeiro contraexemplo (entradas, esperado, obtido em
  decimal e binário, bits que diferem). Painel VHDL com nome da entidade validado pelo
  núcleo, cópia de cada arquivo e `.zip` com todos; verificação e VHDL desabilitados, com o
  motivo, enquanto o circuito está incompleto. A `Session` ganhou `netlist` e `vhdl`; a
  classe `Verification` roda no *worker* (MT-14b).
- Interface: diagrama de blocos em SVG (uma linha por nível, maior peso à esquerda, bloco
  de portas AND que se expande em portas, ligações rotuladas com o sinal, vai-um do CPA na
  horizontal, bits $R_j$ ao fim, células críticas destacadas pelo mesmo botão dos painéis)
  e tabela de ligações, ambos até o último nível concluído; exportações em SVG e Markdown
  só com o circuito completo (o Markdown sai igual à tabela de referência da spec 05). A
  `Session` ganhou `diagram`, `wiringTable` e `wiringTableMarkdown` (MT-14a).
- Interface: ajuda sob demanda. Regras sempre abertas; dica (em ciclo, sem citar pontos) e
  próxima jogada (pontos destacados, a célula só se forma com outro clique), ambas
  apagadas na ação seguinte; limite inferior e solução de Dadda em duas etapas (resultado,
  depois o caminho), a solução num painel à parte sem mexer no circuito do aluno. Cada
  pedido pergunta antes, com o foco em "vou tentar mais um pouco"; o resumo do circuito
  completo lista as ajudas usadas. O núcleo ganhou o contador `HelpLog`, e a `Session`, os
  métodos `hint`, `nextMove`, `lowerBound`, `solution` e `helpLog` (MT-13).
- Interface: compressão até o circuito completo. "Fechar com CPA" fica desabilitado com a
  condição que falta; o painel do CPA e o do resultado, com os bits $R_j$ em roxo e a coluna
  vazia como 0; destaque do caminho crítico a pedido; voltar a um nível anterior, com
  confirmação quando algo seria descartado; marca "vai-um sempre 0" com a explicação atrás
  de confirmação enquanto $W$ estiver oculto; confirmação antes de descartar a compressão ao
  montar outra matriz. A `Session` ganhou `closeWithCpa`, `goToLevel` e, no snapshot, o
  motivo do bloqueio do CPA, o resultado e as células críticas (MT-12b).
- Interface: compressão nível a nível. Selecionar pontos com o mouse ou o teclado, formar
  FA e HA (retângulos em volta dos pontos), recusas que citam a regra,
  concluir nível com um painel por nível, desfazer e refazer (botões e Ctrl+Z/Ctrl+Y),
  métricas ao vivo (FA, HA, AND, área, atraso) e altura de cada coluna. A ponte WASM ganhou
  a `Session`, que guarda o exercício no núcleo (MT-12a).
- Interface: alternância entre pontos e variáveis indexadas ($a_1 b_0$), pelos botões ou
  pela tecla V, lembrada entre visitas; desafio "quantos bits tem a saída?", que diz se o
  aluno acertou e revela $W$ (etapa 1) e, num segundo pedido, a conta de $v_{max}$ a $W$
  (etapa 2); diálogo de confirmação reutilizável, com o foco em "vou tentar mais um pouco".
  O núcleo passou a expor o máximo de cada entrada e de cada termo (MT-11b).
- Interface: formulário da expressão com uma largura por variável e os exemplos R1, R3 e R4;
  matriz de pontos colorida por termo, com legenda; erros e
  avisos do núcleo traduzidos nos dois idiomas. Ponte WASM `buildMatrix` (JSON com códigos)
  (MT-11a).
- Contrato visual (`docs/DESIGN.md`): cores dos pontos (um termo por cor,
  saídas de célula em preto, resultado em roxo), desenho de células e painéis, interação;
  paleta em *tokens* CSS conferida por teste de contraste e distância de cor (MT-0d).
- Núcleo: `help` com o método de Dadda (próxima jogada a partir do estado do aluno e solução
  automática, que é seguir a próxima jogada até o fim), catálogo de dicas e limite inferior
  de FA. O R4 do job `vhdl` passou a usar a solução Dadda (MT-8).
- Núcleo: `vhdl` gera `full_adder`, `half_adder`, o topo estrutural e o testbench (exaustivo
  até 20 bits, amostra de 4096 vetores acima), em VHDL-93 ASCII, com comentários e mensagens
  em pt-BR ou inglês. O CI ganhou o job `vhdl`, que simula os casos de referência no GHDL 6 e
  exige que um circuito estragado de propósito falhe (MT-10).
- Conferido à mão: o R2 gerado compila sem avisos no ModelSim ASE 10.1d e dá "TODOS OS 16384
  CASOS CORRETOS".
- Núcleo: `diagram` com o leiaute do diagrama de blocos em grade (linha por nível, coluna por
  peso), ligações rotuladas, saídas, células críticas recalculadas da netlist, tabela de
  ligações e sua exportação em Markdown com cabeçalhos vindos da interface (MT-9).
- Núcleo: `netlist` (o circuito como fios e células, com os identificadores de todos os
  artefatos) e `verify` (simulação bit-paralela, 64 vetores por vez; exaustiva até 24 bits de
  entrada, amostra xorshift64\* acima; contraexemplo; execução em blocos para progresso e
  cancelamento). R2: 16 384 casos corretos (MT-7).
- Núcleo: fechamento com CPA *ripple* (FA, HA ou fio por coluna, *carry-in* na primeira
  coluna), circuito completo com os bits do resultado, métricas (FA, HA, AND, área, atraso)
  e caminhos críticos. R2 reproduzido inteiro: 13 FA, 4 HA, 15 $A_{FA}$, 6 $T_{FA}$ (MT-6).
- Núcleo: compressão nível a nível (`dotree_core::reduce`). FA e HA com prontidão exata em
  meios $T_{FA}$, recusas por código, numeração das células, ordem canônica das entradas,
  vai-um além de $W$ descartado, voltar de nível, desfazer e refazer (MT-5).
- Núcleo: matriz de pontos (`dotree_core::matrix`). Decompõe coeficientes em cópias
  deslocadas, compartilha sinais entre cópias, conta portas AND, calcula $v_{max}$ e a
  largura de saída, e fixa a ordem canônica dos pontos (MT-4).
- Núcleo: linguagem da expressão (`dotree_core::expr`). Expande produtos de somas, combina
  termos iguais, valida larguras e o limite de 32 bits de entrada, e devolve erros como
  códigos com a coluna do problema (MT-3).
- Esqueleto do código: workspace Rust (`dotree-core`, `dotree-wasm`) e interface SvelteKit
  estática que carrega o núcleo em WebAssembly, com pt-BR e inglês (Paraglide).
- Testes de unidade e componente (Vitest) e de ponta a ponta (Playwright) contra a build com
  o caminho do GitHub Pages.
- `Dockerfile` em etapas e imagem servida por nginx sem privilégio na porta 8080.
- CI (Rust, interface, Docker, varredura de segredos), publicação no GitHub Pages, release
  por *tag* com imagem no GHCR, Dependabot.
- Spec v0.1 revisada: cores por termo, visão de variáveis indexadas, revelação em duas
  etapas, exemplos próprios, entrega (`docs/specs/09-entrega.md`).
- Governança do repositório público (ADR 0003): `main` só por PR com o check `CI ok`, só
  *squash*, tags `v*` só por admin, aprovação de workflows de fork, `SECURITY.md`, modelo de
  PR e `.github/governanca/aplicar.sh` para aplicar e conferir.
- ADR 0002 (entrega por GitHub Actions, Pages e GHCR); plano por tickets em `docs/plano.md`;
  mapa de arquitetura em `docs/architecture.md`.

### Alterado
- O VHDL fecha cada entidade com `end <nome>;` (antes `end entity <nome>;`), forma que o
  FPGAEmuWeb exige para ler as portas do topo; cada componente continua num arquivo
  próprio (VHD-09, MT-19).
- Conferido à mão para esta versão: o R2 gerado compila sem avisos no ModelSim ASE 10.1d e
  dá "TODOS OS 16384 CASOS CORRETOS"; o R2 estragado de propósito falha (MT-17).
- A verificação usa um único *worker*, carregado junto com a página; cancelar envia uma
  mensagem em vez de encerrar o *worker* (MT-16).
- Abaixo de 768 px o exercício fica em modo leitura, com aviso: matriz, ajuda, diagrama,
  verificação e VHDL continuam disponíveis, mas não se formam células (GER-10, MT-16).
- Casos de referência trocados por exemplos próprios do projeto.
- Wallace e exportação CSV saem da v0.1.

### Corrigido
- Sem rede depois de carregar a página, a verificação falhava, porque o *worker* e o WASM
  só eram buscados ao rodar; a mensagem de erro também saía vazia (GER-05, MT-16).
- Acessibilidade: na visão indexada, o nome do ponto agora é o texto visível (`a1b0`); o
  diagrama e a tabela de ligações, roláveis, recebem foco pelo teclado (GER-07, MT-16).
- Plurais: "1 ponto", "1 porta AND", "1 nível" (antes "1 pontos" etc.); a recusa do estado
  salvo diz "o conteúdo salvo" em vez de "o arquivo" (MT-16).
- Com os dados do site bloqueados no navegador, a página não montava: o layout lia
  `window.localStorage` direto ao escolher o idioma (MT-15b).
- Núcleo: voltar ao nível que o CPA fechou reabria as células do CPA como pendentes, com
  entradas de vai-um que não são pontos do nível; agora só remove o CPA (MT-12b).

## [0.0.0] - 2026-10-30

### Adicionado
- Estrutura inicial do repositório e regramento de agentes (perfil pessoal).
- Briefing, rascunho da spec v0.1 e ADR 0001 (núcleo Rust em WebAssembly).
