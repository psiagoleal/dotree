<!-- Caminho relativo: docs/CURRENT-STATE.md -->

# Estado Corrente (Handoff)

> Opcional em projetos solo; recomendado em colaborações. Atualizado a cada commit.
> Não inclua segredos. Mantido conforme a skill `handoff-updater`.

## Último turno

- **Branch:** `main`
- **Data:** 2026-12-02
- **Commit:** `93569ba` (MT-57 e MT-58, #76) no `main`; MT-48 e MT-59 (v0.4.0) preparados
  na árvore de trabalho; última *tag* `v0.3.0`.

## Metas cumpridas / Em andamento / Próximo passo

- [x] Spec v0.1 revisada: crítica em contexto limpo tratada; cores por termo, visão indexada,
      revelação em duas etapas; exemplos próprios (R1/R2 novos, conferidos por simulação
      exaustiva: 13 FA, 4 HA, 15 $A_{FA}$, 6 $T_{FA}$, 16 384 casos).
- [x] Stack fechada e registrada nas ilhas do `AGENTS.md`; ADR 0002 (entrega).
- [x] MT-1: esqueleto (Rust core + wasm, SvelteKit estático, i18n, testes) com todos os
      comandos executados localmente.
- [x] MT-2: CI/CD, Pages e Docker. Imagem construída e testada localmente; workflows
      validados com actionlint. **Falta:** habilitar o Pages com origem "GitHub Actions",
      fazer o push e ver o CI verde.
- [x] Primeiro CI no GitHub falhou no lint: arquivos que o Paraglide gera em
      `project.inlang/` não estavam no `.prettierignore` (localmente passava porque um
      `format` anterior os tinha formatado). Corrigido e conferido numa cópia limpa.
      Dockerfile sem corepack; Dependabot agrupa minor/patch e isola major.
- [x] Segundo CI falhou em `pnpm run test`: com `BASE_PATH=/dotree` no job inteiro, o
      Vitest em modo navegador não acha a própria página ("Failed to connect to the browser
      session"). O `vite.config.ts` ignora o prefixo sob Vitest e o CI só aplica
      `BASE_PATH` na build e no e2e. Reproduzido antes e conferido depois da correção.
- [x] MT-2 concluído: CI verde no `main`, site no ar, PRs #11 e #12 do Dependabot mesclados.
- [x] MT-18: governança aplicada (`aplicar.sh --conferir` com 0 falhas). **Todo** trabalho
      entra por branch + PR: o `main` recusa push direto.
- [x] MT-0: spec v0.1 aprovada pelo autor.
- [x] MT-3: `dotree_core::expr` com 27 testes (verificados com 3 mutações). A spec ganhou
      EXP-13 (constantes recusadas) e EXP-14 (coeficiente grande demais).
- [x] MT-4: `dotree_core::matrix` com 15 testes (R1: 20 pontos, alturas 5,7,5,2,1, W = 7,
      13 AND). Ordem canônica de geração escrita na spec 01 (passo 5).
- [x] MT-5: `dotree_core::reduce` com 18 testes; reproduz R2 até o CPA igual à tabela da
      spec 05; 8 mutações pegas. Spec 02 ganhou CMP-17 e deixou CMP-03/CMP-04 explícitos.
- [x] MT-6: CPA, métricas e caminho crítico; R2 completo reproduzido (13 FA, 4 HA,
      15 $A_{FA}$, 6 $T_{FA}$, críticas 1, 2, 4, 6, 8, 9, 12–17); 6 mutações pegas.
- [x] MT-7: `netlist` + `verify`; R2 com 16 384 casos corretos; proptest de 64 reduções
      aleatórias; 6 mutações pegas (uma só depois de reforçar o teste com um simulador
      escalar independente). Pior caso exaustivo (2^24 vetores, 245 células): 1,6 s nativo.
- [x] MT-9: `diagram`; a tabela de R2 sai idêntica à da spec 05 (o teste lê a spec); o
      caminho crítico calculado pela netlist concorda com o da redução em R2 e em 64 casos
      aleatórios; 6 mutações pegas. A netlist ganhou nível, CPA, `W` e versão parcial.
- [x] MT-10: `vhdl` + job `vhdl` no CI. O GHDL achou dois defeitos que os testes de
      estrutura não viam (caractere fora do Latin-1 e células sem ligação por falta de
      `use work.all`). R2 deu 16 384 casos corretos no GHDL e no ModelSim ASE 10.1d.
- [x] MT-8: `help` (Dadda, próxima jogada, dicas, limite); R1 e R4 batem com as contas à
      mão; 6 mutações pegas. **O núcleo da v0.1 está completo (MT-3 a MT-10).**
- [x] Alertas do Dependabot (`minimatch`, `deepmerge`) dispensados pelo autor como risco
      tolerável (só ferramentas de desenvolvimento).
- [x] MT-0d: `docs/DESIGN.md` e paleta em `app.css`, conferida por `palette.spec.ts`.
- [x] MT-11a: ponte `buildMatrix`, formulário, exemplos, matriz colorida e legenda, erros
      traduzidos. A largura de saída fica oculta: a matriz só mostra colunas até a mais alta
      com ponto.
- [x] MT-11b: visão indexada (tecla V, lembrada), desafio de $W$ em duas etapas, diálogo
      de confirmação reutilizável; núcleo expõe `input_max` e `term_max`. 132 testes Rust,
      50 de unidade/componente, 13 e2e; mutação "revelar sem perguntar" pega.
- [x] MT-11b mesclado (#25).
- [x] MT-12a: `Session` na ponte (6 testes de contrato), `can_undo`/`can_redo` no núcleo,
      `LevelPanel` (substitui `DotMatrix`) e `Compression`; e2e monta a árvore do R2 (níveis
      0 e 1 pelo mouse, nível 2 só pelo teclado) com 9 FA, 2 HA, 10 $A_{FA}$, 3 $T_{FA}$.
      139 testes Rust, 64 de unidade/componente, 15 e2e; mutação "recusa engolida" pega.
- [x] MT-12a mesclado (#26).
- [x] MT-12b: CPA com o motivo do bloqueio, painel do resultado ($R_j$ em roxo), caminho
      crítico a pedido, voltar de nível com confirmação, vai-um descartado explicado atrás
      de confirmação, EXP-04. Correção no núcleo: voltar ao nível do CPA só remove o CPA.
      e2e completa o R2 só com Tab, Espaço, F e Enter (13 FA, 4 HA, 15 $A_{FA}$,
      6 $T_{FA}$, críticas 1, 2, 4, 6, 8, 9, 12–17). 145 testes Rust, 78 de
      unidade/componente, 19 e2e; 3 mutações pegas (volta sem confirmação, explicação sem
      confirmação, caminho crítico sem pedido).
- [x] MT-12b mesclado (#27).
- [x] MT-13: ajuda sob demanda (`Rules`, `Coach`, `SolutionHelp`, `help.ts`); `HelpLog` no
      núcleo; `hint`/`nextMove`/`lowerBound`/`solution`/`helpLog` na `Session` (cada chamada
      é uma revelação e é contada; a dica cicla pelo próprio contador). e2e
      `ajuda-nao-aparece-sem-pedido` e uma prova por linha de GER-03. A solução de Dadda de
      R1 tem atraso 7 $T_{FA}$, contra 6 da árvore de R2: Dadda minimiza células, não
      atraso. 152 testes Rust, 94 de unidade/componente, 22 e2e; 5 mutações pegas.
- [x] MT-13 mesclado (#28).
- [x] MT-14 dividido em 14a e 14b. MT-14a: `diagram`/`wiringTable`/`wiringTableMarkdown`
      na `Session`; `diagram.ts` (geometria e SVG únicos para a tela e o arquivo, cores por
      variável CSS com reserva fixa); `CircuitView` com diagrama, tabela e exportações. O e2e
      compara o Markdown baixado com a tabela da spec 05, caractere a caractere, e valida o
      SVG com `DOMParser`. 156 testes Rust, 106 de unidade/componente, 24 e2e; 5 mutações
      pegas. Fixture do R2 compartilhada: `src/lib/testing/r2.ts` (componentes),
      `e2e/r2.ts` (e2e), `app/wasm/tests/common` (ponte).
- [x] MT-14a mesclado (#29).
- [x] MT-14b: `Session.netlist` (JSON, `app/wasm/src/netcodec.rs`, com checagem de cada
      fio) e `Session.vhdl`; classe `Verification` em blocos. Na web: `verify.worker.ts`
      (núcleo próprio, blocos de $2^{16}$ vetores), `verification.ts` (inicia, segue e
      cancela; cancelar = `terminate`), `zip.ts` (zip sem compressão, CRC conferido contra
      `node:zlib`), `VerifyView` (recriado a cada snapshot, então o resultado some quando o
      circuito muda) e `VhdlView`. A prova de VER-04 passou a ser $A + B$ 12 + 12 ($2^{24}$
      casos, ~1,4 s no navegador); $A \times B$ 16 × 16 cai na amostra e termina antes de
      0,5 s. 165 testes Rust, 122 de unidade/componente, 28 e2e; 7 mutações pegas.
- [x] MT-14b mesclado (#30).
- [x] MT-15a (o MT-15 virou 15a e 15b): módulo `dotree_core::state` (o núcleo agora depende
      de `serde` e `serde_json`), com entradas das células por posição na ordem canônica do
      nível, porque `go_to_level` não reaproveita ids. Ao abrir, o núcleo refaz cada célula
      pelas regras. Na ponte: `exercise`, `restore`, `revealWidth`, `revealed` e
      `shownLowerBound`/`shownSolution`, que mostram o já revelado sem contar. Na web:
      exportar e abrir na página, `WidthChallenge` com `initial`/`onpath` e `SolutionHelp`
      lendo o já revelado. 181 testes Rust, 128 de unidade/componente, 31 e2e; 15 mutações
      pegas (uma só depois de reforçar o teste de trabalho após o CPA).
- [x] MT-15a mesclado (#31).
- [x] MT-15b: `persist.ts` (`autosaving` é um `Proxy` sobre a sessão que grava depois de
      cada chamada que muda estado ou revela), oferta de retomada, aviso único de
      armazenamento e estado corrompido com download. Corrigido o layout, que quebrava com
      o armazenamento bloqueado. Dois e2e antigos que recarregavam a página foram ajustados
      (a recarga agora oferece retomar). 181 testes Rust, 132 de unidade/componente, 37
      e2e; 6 mutações pegas.
- [x] Pedidos de uso com multiplicadores grandes avaliados em `docs/plano-pos-v0.1.md`
      (MT-19 a MT-27, aguardam decisão do autor).
- [x] MT-15b mesclado (#32). Decisões do autor sobre esses pedidos registradas
      em `docs/plano-pos-v0.1.md` (ordem aprovada; MT-19 antecipado; placa pelas portas
      padrão do FPGAEmuWeb).
- [x] MT-19: `end <nome>;` nas entidades (VHD-09). Conferido com o GHDL local (imagem do
      CI) e com a análise de portas do próprio FPGAEmuWeb, extraída do código público e
      rodada fora do repositório.
- [x] MT-16: `e2e/quality.e2e.ts` (axe nos dois temas, sem rede, p95, origem) e
      `e2e/narrow.e2e.ts`. *Worker* de verificação único e aguardado no carregamento
      (`Verifier`); nome acessível dos pontos na visão indexada; regiões roláveis
      focáveis; plurais com variantes do Paraglide (`campo=1` / `campo=*`); o Vitest em
      navegador roda com janela de 1280 px (abaixo de 768 px o exercício é só leitura).
      183 testes Rust, 136 de unidade/componente, 44 e2e; 5 mutações pegas.
- [x] MT-16 + MT-19 mesclados (#33).
- [x] MT-17: v0.1.0 publicada (#36). Versões conferidas por `app/core/tests/release.rs`;
      ModelSim ASE 10.1d conferido pelo agente (`~/altera/13.0/modelsim_ase/bin`); workflow
      Release verde, release com a seção do CHANGELOG, imagem `0.1.0` lida sem login no GHCR.
- [x] Plano dos capítulos 4 a 12 do Parhami aprovado pelo autor: P9 a P20 e MT-28 a
      MT-38 em `docs/plano-pos-v0.1.md`; na v0.2: MT-20, 21, 22, 28, 29, 30, 38 e, se der
      tempo, 31.
- [x] P21/MT-39 (2026-11-08): multiplicação por constantes como o gerador do SPIRAL,
      reimplementada a partir do artigo do Hcub (o código deles é GPL; o dotree segue MIT);
      depois do MT-33 e do MT-37, sem mexer na fila da v0.2.
- [x] MT-20: AJU-09 ("Usar esta solução"). `Reduction::adopt`, `Session.applySolution`,
      `HelpLog.solution_applied` (opcional no arquivo). 197 testes Rust, 139 de
      unidade/componente, 45 e2e; 3 mutações pegas (botão no modo leitura, aplicar sem a
      etapa 2, aplicar sem passo de desfazer).
- [x] MT-21: VHD-10. `<nome>_comportamental.vhd` com as portas do topo e a expressão em
      `numeric_std`; testbench confere as duas versões. GHDL (7 casos, 2 estragados de
      propósito) e ModelSim ASE 10.1d conferidos pelo agente.
- [x] MT-22: spec 10 (placa DE2). Topo `<nome>_de2`, testbench da placa, `.qpf`/`.qsf` com
      os 92 pinos; Quartus II 13.0 compilou o R2 (53 LE estrutural, 56 comportamental);
      GHDL e ModelSim conferidos. Falta conferir no FPGAEmuWeb e numa DE2 real.
- [x] MT-28: EXP-13 refeito e EXP-15 (constante aditiva). Ponto fixo `one`; GHDL e
      ModelSim com `5A + 3B + 6`; reduções aleatórias com constante verificadas.
      No CI, o e2e de VER-04 falhou de novo: com $A + B$, a verificação terminava antes
      de o teste ver a barra. Agora usa $AB$ 12 × 12 com a solução de Dadda e um
      MutationObserver desde o clique; uma mutação que esconde a barra é pega.
- [x] Segurança: `minimatch` forçado para 11.0.1 por override (GHSA-g3hv-75wg-m249, alerta
      Dependabot 3). Remover quando o ESLint e o typescript-eslint aceitarem a 11.
- [x] MT-29: AJU-10, solução de Wallace (regra da fig. 8.10 do Parhami, reproduzida nível
      a nível). Achado: o Dadda do dotree gasta 3 HA a mais que a fig. 8.14 do livro no
      mesmo exemplo (AJU-05 manda HA onde o livro usa FA): decidir com o usuário.
- [x] MT-30: CMP-18, tabela de alturas nível a nível com exportação em Markdown; R2
      conferido à mão contra a spec 02. No CI, o proptest do Wallace (MT-29) achou um
      circuito completo sem CPA (`A*B + 5C*D + C`, 1 bit); o defeito era do auxiliar de
      teste, que exigia o nível de CPA. Corrigido nos dois métodos, com o caso fixado.
- [x] MT-29b: Dadda mantido clássico (decisão do usuário); spec 03 documenta a diferença
      para a fig. 8.14 do Parhami; teste de regressão nos sete operandos.
- [x] MT-38 (mínimo): AJU-11, comparação lado a lado de aluno, Dadda clássico e Wallace,
      sem revelar nem contar ajuda; em R1 o Wallace domina.
- [x] MT-31a: EXP-16, EXP-17, CMP-19 e AJU-12 no núcleo (`dotree_core::profile`). O
      ótimo reproduz 11 perfis de referência do projeto; conferido também contra uma busca
      exaustiva em Python (141 perfis com solução, mesmos números). Corrigido o CMP-16
      repetido na spec 02: a tabela de alturas passou a CMP-18.
- [x] MT-31b: interface da entrada por alturas (EXP-16, EXP-17, CMP-19, AJU-12). Ótimo
      como terceiro método; nome do bloco como ajuda contada; 4 contagens opcionais no
      arquivo. 7 mutações pegas.
- [x] MT-31b mesclado (#48).
- [x] MT-40a: README da v0.2 (o que faz, passo a passo, limitações com ticket, metodologia,
      referências públicas); ADR 0004 (spec única e viva; só referências públicas); spec 00
      com o fora de escopo da versão atual; varredura das referências a material didático
      não publicado em docs, specs, ADR, CHANGELOG e `AGENTS.md`. MT-41 e MT-42 abertos
      para as duas limitações novas da entrada por alturas.
- [x] MT-40a mesclado (#49).
- [x] MT-40b: "Como usar" no cabeçalho (GER-11), `Guide.svelte` e `guide.ts`; atalhos
      ignorados com diálogo aberto. 180 testes de unidade/componente, 55 e2e; 5 mutações
      pegas.
- [x] MT-40b mesclado (#50).
- [x] MT-43 preparado: versões em 0.2.0, seção `[0.2.0]` do CHANGELOG, `wip_notice` trocado
      por `about_notice` (nota sem "Em construção", e2e nos dois idiomas). ModelSim ASE
      10.1d rodado pelo agente nos 11 casos de `vhdl_referencia`: sem avisos, vereditos
      esperados. 268 testes Rust, 180 de unidade/componente, 56 e2e.
- [x] v0.2.0 publicada (#51): workflow Release verde, release com a seção do CHANGELOG,
      imagem `0.2.0` lida sem login no GHCR, site com "versão 0.2.0".
- [x] Plano da v0.3 aprovado pelo autor (2026-11-13), entrega em 03/12/2026: MT-44
      (Dadda Parhami), MT-45 (custos em centésimos), MT-32a/b (contadores 7:3 e 15:4),
      MT-25a (64 bits de entrada, 1024 pontos), MT-42, MT-46 (otimizador), MT-47
      (v0.3.0) e MT-48 (vídeos pelo Playwright).
- [x] MT-44 mesclado (#58): solução Dadda (Parhami) ao lado de Dadda e Wallace (AJU-13).
- [x] MT-45 mesclado (#59): custos de FA e HA configuráveis em múltiplos de 0,01 (GER-12),
      núcleo em centésimos, busca ótima e arquivo com os custos, painel "Custos das
      células". 297 testes Rust, 192 de unidade/componente, 59 e2e; 12 mutações: 9 pegas
      de primeira, 2 sobreviventes que viraram testes (vai-um do CPA por último, desempate
      da busca pelo atraso do FA) e 1 que apontou uma dependência redundante, removida.
- [x] MT-32a mesclado (#60): contadores 7:3 e 15:4 no núcleo (ADR 0005, CMP-20, VHD-11),
      custo padrão da rede de FA, verificação pela contagem, arquivo e VHDL. O GHDL deu os
      17 casos com o veredito esperado (7:3 com 128, 15:4 com 32 768 e R1 com 7:3 com
      16 384 casos corretos; 7:3 estragado acusado). Achou também nomes do testbench que
      escondiam as portas `N`, `V`, `I`, `J` e `W` (corrigido) e a colisão de `S` e `K`
      com `s<n>`/`k<n>` (MT-49, aberto). 319 testes Rust; web sem mudança (192 e 59 e2e);
      16 mutações pegas (uma depois de um teste novo da tabela de alturas). A interface
      recusa contadores até o MT-32b.
- [x] MT-32b mesclado (#61): contadores na interface (7 ou 15 pontos pelo mouse ou teclado),
      borda dupla, métricas, tabela de alturas, tabela de ligações com "Entradas" e "Bits
      2 e 3", bloco largo no diagrama, custos próprios no painel, comparação; travas do
      MT-32a retiradas. 324 testes Rust, 199 de unidade/componente, 62 e2e (um 7:3 pelo
      teclado até a verificação e o VHDL; auditoria de acessibilidade nos dois temas);
      14 mutações pegas (uma depois de um teste da borda dupla).
- [x] MT-49 mesclado (#62): o bit sozinho de `S` e `K` se chama `s1_in` e `k1_in` (spec 05),
      sem colidir com as saídas `s<n>` e `k<n>`. 326 testes Rust; GHDL com os 17 casos de
      antes e o novo `nomes_s_k` no veredito esperado; 3 mutações pegas (sem a correção,
      o GHDL recusa `nomes_s_k`).
- [x] MT-25a mesclado (#63): 32 bits por variável, 64 de entrada, 1024 pontos (EXP-06, EXP-08);
      zoom da matriz (VIS-05) e do diagrama, tabela de ligações com rolagem própria
      (DIA-08). GER-06 no 32 × 32: p95 18 ms. Aplicar/desfazer/refazer o Dadda do 32 × 32:
      ~850/270/700 ms (anotado no GER-06). GHDL com `mult32`.
- [x] MT-42 mesclado (#64): a busca do ótimo de um perfil roda no *worker* da verificação
      (`optimalRequest` → `searchOptimal` → `adoptOptimal`, reserva síncrona
      `searchOptimal` na sessão); "Buscando a solução ótima…" enquanto roda. Montar o perfil
      de 26 pontos: 767 → 56 ms; GER-06 durante a busca p95 15 ms. 336 testes Rust, 213 de
      unidade/componente, 65 e2e; 10 mutações pegas (uma depois de um teste novo).
- [x] MT-46 mesclado (#65): otimizador (AJU-14), módulo `optimize` no núcleo. A busca exata
      percorre a área com um limite inferior por coluna. Ela vale como exata até a
      última área terminada, quando chega ao limite de tentativas. A heurística são regras
      nível a nível mais Dadda, Dadda (Parhami) e Wallace. Na tela, duas etapas contadas,
      comparação e "Usar a opção $n$"; roda no *worker*. Resultados:
      - R1: exato até 15,5 $A_{FA}$, com (14,5; 6) e (15; 5,5);
      - nos 11 perfis de referência, a opção de menor área é o ótimo;
      - o 32 × 32 vai pela heurística, com as opções em ~1,1 s;
      - GER-06 em R1 durante a busca: p95 15 ms.

      Correções no caminho:
      - o salvamento automático não regravava o nome do bloco;
      - o "Como usar" ainda dizia que a busca do ótimo travava a página e não citava os
        contadores;
      - a seção de ajuda não é mais recriada quando uma busca termina, então um diálogo
        aberto continua aberto.

      Verificação: 356 testes Rust, 222 de unidade/componente e 67 e2e; 16 mutações pegas
      (três depois de testes novos). Dois cortes da busca, medidos, mudavam menos de 1%
      das tentativas e foram removidos.
- [x] MT-47 preparado: versões em 0.3.0, README e seção `[0.3.0]` do CHANGELOG (notas
      da release conferidas com o `awk` do `release.yml`). ModelSim ASE 10.1d: os 18 casos
      de `vhdl_referencia` sem avisos e com o veredito esperado (14 corretos, 4 estragados
      acusados). 356 testes Rust, 222 de unidade/componente, 67 e2e.
- [x] MT-47 mesclado (#66) e *tag* `v0.3.0` criada pelo autor.
- [ ] Falta (autor): confirmar o workflow Release, a release, a imagem `0.3.0` no GHCR sem
      login e o site com "versão 0.3.0".
- [x] Reunião com o professor (2026-11-26): o otimizador preferia FA ao 15:4. Com os custos
      padrão está certo (o 15:4 é a rede de 11 FA, ADR 0005), mas um 15:4 barato ficava
      de fora. Novos tickets MT-50 a MT-54; valores de tecnologia perguntados ao professor.
- [x] MT-50 preparado: regra do maior compressor primeiro na heurística (15:4 barato nas
      colunas de 15: (24; 7) → (19; 6)) e compressão preferida forçada e marcada (AJU-15),
      com seletor, coluna na comparação, níveis e "Usar". A sessão refaz só o circuito
      escolhido (32 × 32: 62 ms de maior tarefa, contra 133 refazendo os três). 361
      testes Rust, 224 de unidade/componente, 67 e2e; 12 mutações pegas (uma depois de
      reforçar o teste).
- [x] MT-50 mesclado (#69). O limite de 100 ms da maior tarefa no e2e do 32 × 32 saiu:
      no CI ela já variava de 76 a 128 ms na `main` antes do MT-50; o refazer só quando
      escolhido segue provado no teste da ponte.
- [x] MT-52 mesclado (#70): contador 31:5 (26 $A_{FA}$ e 9 $T_{FA}$) no núcleo, na
      verificação (5 bits por célula), no VHDL (`counter_31_5`, 20 casos do GHDL com o
      veredito esperado), na ponte, na interface e no otimizador (cinco tipos; preferência
      "até o 31:5"). 372 testes Rust, 225 de unidade/componente, 68 e2e; 16 mutações
      pegas (três depois de testes novos).
- [x] `counter_31_5` conferido no ModelSim ASE 10.1d pelo agente (256 casos corretos, sem
      avisos), junto com os casos do MT-56.
- [x] MT-56 preparado: `Costs.profile` (o conjunto medido em vigor, válido só com os valores
      dele); `counter_7_3` com a arquitetura medida (`termometro` no ASIC, `funcional` no
      FPGA) e o estudo citado no VHDL (VHD-12); conjuntos de FPGA refeitos com o 15:4 e o
      31:5 feitos do 7:3 funcional; origem dos custos com links e dicas, nota da arquitetura
      no painel do VHDL, links para as specs 06 e 03. GHDL: 31 casos com o veredito
      esperado; ModelSim: os 10 novos e o estragado. 9 mutações pegas.
- [x] MT-55 mesclado (#71) (pedido do orientador em 2026-12-01: 7:3 e 15:4 sem FA, para ASIC e
      FPGA). O estudo está em `docs/estudos/contadores-por-tecnologia`:
      - imagem `hdlc/ghdl:yosys` e sky130 hd do OpenROAD-flow-scripts (a `.lib` fica fora do
        git);
      - 7:3 por código termômetro, provado por SAT, como o 15:4 e o 31:5 feitos dele, com
        um controle que falha;
      - no ASIC, 7:3 com 1,69 $T_{FA}$ e 6,2 $A_{FA}$; na LUT6, 2,5 e 2; na LUT4, sem ganho.
      O painel de custos ganhou três botões de custos medidos (ADR 0006). O VHDL gerado
      não mudou.
- [x] MT-56 mesclado (#73), depois de o autor refazer a branch sobre o squash do #71. O #72,
      um retrato intermediário do MT-55 com o `resultados.txt` vazio, foi fechado. O CI do
      `main` passou, e o Pages foi publicado.
- [x] Teste instável `a profile has options too` corrigido: a busca do ótimo, no *worker*
      de verdade, recriava o painel com o diálogo aberto. A causa foi reproduzida com um
      teste temporário que atrasa o ótimo, e esse teste foi apagado depois.
- [x] MT-51 preparado (AJU-16): colunas escolhidas, ordem por área, atraso, área × atraso
      ou níveis, o menor valor de cada linha de custo em negrito e a diferença para o
      circuito do aluno. 10 testes de unidade, 4 de componente e 1 trecho no e2e da
      comparação. 247 testes de unidade e componente, 69 e2e. 11 de 12 mutações pegas;
      a que sobreviveu é equivalente.
- [x] MT-51 mesclado no squash do #74 (`d9962a0`), junto com a correção do teste instável.
- [x] Relato do autor "o 7:3 manteve os 3:2" na R1: não reproduzido. A regra está certa: na
      R1 só uma coluna chega a 7 pontos, então sai um 7:3 e o resto são FA. Ficou um teste
      de regressão de que trocar a preferência redesenha os níveis.
- [x] MT-57 e MT-58 preparados (pedido do orientador): conjunto "Quartus, DE2" em LE e ns,
      medido no Quartus II 13.0 com três sementes; unidades absolutas nos custos (portas
      ou LE e ns); contagem de portas e portas equivalentes no estudo; ADR 0007, GER-13.
      385 testes Rust, 253 de unidade e componente, 70 e2e; GHDL com 34 casos e ModelSim
      com os 3 da DE2; 20 mutações pegas.
- [x] MT-57 e MT-58 mesclados (#76, `93569ba`).
- [x] MT-48 preparado: `pnpm --dir app/web run videos` grava 13 vídeos por funcionalidade e
      o completo, com legenda, a partir de `app/web/videos/roteiro.ts`; todas as cenas
      passam. Os vídeos vão como anexos de release, não para o repositório.
- [x] MT-59 preparado: versão 0.4.0 (Cargo, `package.json`, CHANGELOG, README); vídeos
      regravados com a build 0.4.0, em WebM e MP4. Falta o autor criar a *tag* `v0.4.0` e
      anexar os MP4 à release.
- [ ] Depois: MT-53 enxuto; MT-54 e MT-41 depois da entrega. O tempo é reavaliado entre uma
      etapa e outra.
- [ ] Dependabot (#68, #57, #56, #54, #35) congelado até depois da entrega de 03/12. O #68
      falha no lint; o #57 e o #56 estão contidos nele.
- Mensagens de commit antigas (a do MT-31a, `90df97e`, e outras) citam material não
  público; ficam no histórico, porque reescrevê-lo pede *force push* no `main` (ADR 0003).

## Observações para a próxima sessão

- A trava de worktree para sessões em segundo plano foi desligada neste repositório
  (`.claude/settings.json`, `worktree.bgIsolation = none`) a pedido do autor, porque o
  `AGENTS.md` proíbe o agente de rodar `git worktree`.
- O e2e usa o site em `app/web/build`: rode `pnpm run build` antes de `playwright test`
  quando a interface mudou, senão ele testa a versão anterior.
- Mutação à mão: ao devolver o arquivo original, toque nele (`touch`) ou o cargo usa o
  binário mutado, porque a cópia de volta tem data mais antiga que a última build.
- Não use `pkill -f` com um padrão que apareça na própria linha de comando: mata o shell
  da ferramenta (exit 144). Guarde o PID do servidor e use `kill`.
- Abaixo de 768 px o exercício é só leitura (GER-10): testes de componente precisam de
  janela larga (o `vite.config.ts` fixa 1280 px) e e2e com `setViewportSize` estreito
  não acham os botões de ação.
- O e2e de GER-05 dependia de uma corrida (rede cortada antes de o *worker* carregar);
  resolvido esperando o `ready` do *worker* no carregamento. Se voltar a falhar, é o
  primeiro suspeito.
- Testes e2e que recarregam a página encontram a oferta de retomada (SAL-01): retome, ou
  apague `dotree.exercise` antes de recarregar.
- O gateway OpenAI-compatível do ambiente não respondeu desta máquina em 2026-11-03
  (conexão expira) nem em 2026-11-04 (conexão recusada na porta configurada); as revisões
  independentes do MT-14a e do MT-14b ficaram sem ele. Conferir endereço e porta no
  ambiente antes de tentar de novo.
- O e2e de VER-04 cancela por volta de 0,7 s uma verificação de ~1,4 s; se ficar instável
  numa máquina mais rápida, é o primeiro suspeito. Em 2026-11-09 (PR do MT-21) falhou uma
  vez no CI sem a barra de progresso aparecer, com o runner tão rápido quanto esta máquina
  (GER-06: 11,4 ms nos dois) e sem reproduzir aqui (8 de 8, e a suíte com 2 workers). O
  teste agora diz, na falha, o texto de `verify-result` e os erros da página, e o CI guarda
  `test-results` com captura de tela: se voltar, a causa vem no artefato.
- SvelteKit 3 não tem `$lib`: use `#lib/...` com extensão.
- O Quartus II 13.0 está em `~/altera/13.0/quartus/bin` e compila o projeto gerado:
  `quartus_sh --flow compile <nome>` na pasta dos arquivos. Um arquivo de pinos da DE2 serve para `DE2_PINS_FILE=<caminho> cargo test -p dotree-core --test board`.
- A porta 4173 costuma estar ocupada nesta máquina; o e2e usa 4180 (`E2E_PORT`).
- Os testes de propriedade não gravam `*.proptest-regressions` (`failure_persistence: None`):
  as mutações deixavam ali casos que só falham no código mutado (MT-7, MT-9, MT-8).
- O exercício que originou o projeto não vem para cá (material de terceiros; ADR 0004).

---

## Histórico (mais recente no topo)

| Data | Commit | Resumo | MT |
|------|--------|--------|----|
| 2026-12-01 | `32918dc` | contadores por tecnologia mesclados (#71); origem dos custos e VHDL do conjunto | MT-55, MT-56 |
| 2026-12-01 | `e8b7d16` | contador 31:5 mesclado (#70); contadores por tecnologia | MT-52, MT-55 |
| 2026-11-30 | `2a428b7` | compressão preferida mesclada (#69); contador 31:5 | MT-50, MT-52 |
| 2026-11-28 | `3455ec1` | v0.3.0 (#66); compressão preferida e maior compressor primeiro | MT-47, MT-50 |
| 2026-11-19 | `77be642` | otimizador (#65); preparação da v0.3.0 | MT-46, MT-47 |
| 2026-11-19 | `19ad5c3` | busca do ótimo no *worker* (#64); otimizador | MT-42, MT-46 |
| 2026-11-19 | `86a94c5` | limites e zoom (#63); busca do ótimo no *worker* | MT-25a, MT-42 |
| 2026-11-19 | `daa45aa` | nomes de `S` e `K` (#62); limites e zoom | MT-49, MT-25a |
| 2026-11-19 | `615bc97` | contadores na interface (#61); nomes de `S` e `K` | MT-32b, MT-49 |
| 2026-11-17 | `396d373` | contadores no núcleo (#60); contadores na interface | MT-32a, MT-32b |
| 2026-11-17 | `76ae246` | custos configuráveis (#59); contadores no núcleo | MT-45, MT-32a |
| 2026-11-17 | `a6eaf5f` | Dadda (Parhami) (#58); custos configuráveis | MT-44, MT-45 |
| 2026-11-13 | `dde1251` | plano da v0.3 (#55); Dadda (Parhami) | MT-44 |
| 2026-11-12 | `4dd6493` | v0.2.0 publicada (#51) | MT-43 |
| 2026-11-10 | `fc928bf` | "Como usar" no app (#50); preparação da v0.2.0 | MT-43 |
| 2026-11-10 | `35b13e2` | Documentação pública, ADR 0004 (#49); "Como usar" no app | MT-40b |
| 2026-11-10 | `4772336` | Interface da entrada por alturas (#48); documentação pública, ADR 0004 | MT-40a |
| 2026-11-10 | `90df97e` | Núcleo da entrada por alturas (#47); interface da entrada por alturas | MT-31b |
| 2026-11-10 | `6049fa4` | Comparação de soluções (#46); núcleo da entrada por alturas | MT-31a |
| 2026-11-09 | `7ee1cc3` | Dadda clássico documentado (#45); comparação de soluções | MT-38 |
| 2026-11-09 | `c7fe552` | tabela de alturas (#44); Dadda clássico documentado | MT-29b |
| 2026-11-09 | `2e099f7` | solução de Wallace (#43); tabela de alturas | MT-30 |
| 2026-11-09 | `b22bbc0` | override do `minimatch` (#41); solução de Wallace | MT-29 |
| 2026-11-09 | `48cb595` | constante aditiva (#40); override do `minimatch` | MT-28 |
| 2026-11-09 | `15a1b9b` | placa DE2 e Quartus (#39); constante aditiva | MT-22, MT-28 |
| 2026-11-09 | `afa4bbd` | VHDL comportamental (#38); placa DE2 e projeto do Quartus | MT-21, MT-22 |
| 2026-11-09 | `86233eb` | usar a solução e plano dos caps. 4 a 12 (#37); VHDL comportamental | MT-20, MT-21 |
| 2026-11-06 | `ce19784` | v0.1.0 publicada (#36); plano dos caps. 4 a 12; usar a solução | MT-17, MT-20 |
| 2026-11-05 | `9f07dd2` | qualidade e FPGAEmuWeb (#33); preparação da v0.1.0 | MT-16, MT-19, MT-17 |
| 2026-11-05 | `76654f4` | salvamento automático (#32); acessibilidade, rede, desempenho, tela pequena; VHDL para o FPGAEmuWeb | MT-15b, MT-16, MT-19 |
| 2026-11-05 | `e0bad41` | exportar e abrir (#31); salvamento automático e retomada; plano pós-v0.1 | MT-15a, MT-15b |
| 2026-11-04 | `98e1f38` | verificação e VHDL (#30); exportar e abrir o exercício | MT-14b, MT-15a |
| 2026-11-04 | `5f9ce8a` | diagrama, tabela e exportações (#29); verificação e VHDL na interface | MT-14a, MT-14b |
| 2026-11-03 | `2a53fcd` | ajuda sob demanda (#28); diagrama, tabela e exportações | MT-13, MT-14a |
| 2026-11-01 | `b46fcff` | CPA e resultado (#27); ajuda sob demanda na interface | MT-12b, MT-13 |
| 2026-11-01 | `109697f` | compressão até o CPA (#26); CPA, resultado e caminho crítico na interface | MT-12a, MT-12b |
| 2026-11-01 | `8b15e7d` | visão indexada e desafio de W (#25); compressão na interface até o CPA | MT-11b, MT-12a |
| 2026-11-01 | `dca3ca6` | matriz colorida na interface; depois, visão indexada e desafio de W | MT-11a, MT-11b |
| 2026-10-30 | — | spec revisada, esqueleto, CI/CD, plano e tickets | MT-1, MT-2 |
| 2026-10-30 | `44c96dd` | inicialização: framework, briefing, spec v0.1 (rascunho), ADR 0001 | — |
