<!-- Caminho relativo: docs/specs/08-salvar.md -->

# 08 — Salvar, abrir e retomar

## Resultado

O usuário não perde o exercício ao fechar a aba e pode guardar ou trocar um exercício como
arquivo.

## Critérios

- **SAL-01** — O sistema DEVE salvar o exercício em andamento no armazenamento local do
  navegador a cada mudança e oferecer a retomada na visita seguinte.
  *Prova:* teste de ponta a ponta (recarrega a página no meio da compressão).
- **SAL-02** — O sistema DEVE exportar o exercício como arquivo JSON com versão de esquema,
  contendo expressão, larguras, células por nível, revelações já feitas e registro de ajudas.
  *Prova:* teste do núcleo (exportar → importar devolve o mesmo estado).
- **SAL-03** — SE o arquivo importado for inválido ou de versão de esquema desconhecida, ENTÃO
  o sistema DEVE recusá-lo explicando o motivo, sem alterar o exercício aberto.
  *Prova:* testes do núcleo com JSON malformado, esquema futuro e célula inconsistente.
- **SAL-04** — SE o armazenamento local estiver indisponível ou cheio, ENTÃO o sistema DEVE
  funcionar normalmente e avisar uma vez que o progresso não será lembrado.
  *Prova:* teste de ponta a ponta com o armazenamento bloqueado.
- **SAL-05** — SE o estado salvo localmente estiver corrompido ou for de esquema antigo
  incompatível, ENTÃO o sistema DEVE abrir sem ele, avisar e oferecer baixar o conteúdo
  salvo como arquivo antes de descartá-lo.
  *Prova:* teste de ponta a ponta com estado salvo adulterado.

## Notas de implementação

- **Formato (esquema 1, MT-15a).** Objeto JSON com `format: "dotree-exercise"`, `schema`,
  `expression`, `widths`, `levels` (cada um com `cpa` e `cells`), `pending` (células do
  nível atual, na ordem em que foram formadas), `reveals.width` (resposta dada, ou `null`
  para quem desistiu, e se a conta foi aberta) e `help` (o registro de ajudas, AJU-07).
  Cada célula guarda `kind` (`fa`, `ha` e, no núcleo, `c73` e `c154`), `column` e `inputs`. As entradas são **posições na ordem
  canônica dos pontos do nível**, e não ids internos, porque voltar de nível gera ids
  novos. O nível do CPA não lista células: elas decorrem dos pontos do nível.
- **Revelações.** O limite inferior e a solução revelados (etapa 1 ou 2) decorrem do
  registro de ajudas, por isso não se repetem em `reveals`. Ao reabrir, a tela mostra de
  novo tudo o que já foi revelado sem pedir confirmação nem contar outra vez. Dica e
  próxima jogada valem só para o estado em que foram pedidas, então ficam apenas na
  contagem.
- **Abrir = refazer.** O núcleo refaz cada célula pelas regras da compressão, e qualquer
  recusa vira "célula inconsistente", com nível e posição. O histórico de desfazer volta
  como a sequência das células salvas. Arquivos acima de 1 MB são recusados sem leitura.
- **Solução aplicada (AJU-09, MT-20).** `help.solutionApplied` conta as aplicações; é
  opcional (arquivos sem ele valem 0), então o esquema continua 1. Aplicar sem a etapa 2
  da solução registrada é revelação inconsistente. Depois de reabrir, o circuito salvo é o
  da solução, e o desfazer percorre as células dela, não o circuito anterior à aplicação.
- **Solução de Wallace (AJU-10, MT-29).** `help.wallace`, `help.wallacePath` e
  `help.wallaceApplied` contam as etapas e as aplicações da solução de Wallace, à parte das
  de Dadda. São opcionais (valem 0 em arquivos da v0.1), então o esquema continua 1. Etapa
  2 sem a 1, ou aplicação sem a etapa 2 de Wallace, é revelação inconsistente.
- **Solução Dadda (Parhami) (AJU-13, MT-44).** `help.parhami`, `help.parhamiPath` e
  `help.parhamiApplied`, com as mesmas regras das de Wallace; opcionais (valem 0 em
  arquivos da v0.2), então o esquema continua 1.
- **Custos (GER-12, MT-45).** `costs` guarda `faArea`, `faDelay`, `haArea` e `haDelay` em
  centésimos de $A_{FA}$ e $T_{FA}$ (inteiros de 1 a 10 000). É opcional e só é escrito
  quando difere do padrão, então os arquivos da v0.2 abrem com o padrão e um exercício com
  o padrão gera o mesmo arquivo de antes; o esquema continua 1. As posições das entradas
  são as da ordem canônica sob esses custos, por isso o núcleo refaz o arquivo com eles.
  Custo fora da faixa, campo a mais ou a menos e número não inteiro tornam o arquivo
  malformado. Com um conjunto medido (MT-56), `costs.profile` guarda o nome dele
  (`asicSky130`, `fpgaLut6`, `fpgaLut4` ou `quartusDe2`); um arquivo com o nome de um
  conjunto e um valor diferente do dele é recusado. Com unidades absolutas (MT-58, GER-13),
  `costs.units` guarda `gatesNs` (portas e ns) ou `leNs` (LE e ns), e os valores são
  centésimos dessas unidades, de 1 a 1 000 000; sem `units`, são centésimos de $A_{FA}$ e
  $T_{FA}$, como antes. O `quartusDe2` só vale com `leNs`.
- **Perfil de alturas (EXP-16, AJU-12, MT-31).** Um exercício aberto com um perfil guarda
  o texto do perfil em `expression` e nenhuma largura. `help.optimal`,
  `help.optimalPath`, `help.optimalApplied` e `help.block` contam as etapas e as
  aplicações da solução ótima e o nome do bloco; são opcionais, então o esquema continua
  1. As regras de inconsistência são as de Wallace, e ótimo ou bloco num exercício sem
  perfil também é revelação inconsistente.
- **Otimizador (AJU-14, MT-46).** `help.optimizer`, `help.optimizerPath` e
  `help.optimizerApplied` contam as duas etapas e as aplicações de qualquer opção, numa
  expressão ou num perfil; opcionais (valem 0 em arquivos anteriores), então o esquema
  continua 1. As regras de inconsistência são as de Wallace. As opções não vão para o
  arquivo: ao reabrir, a busca roda de novo, e o que já foi revelado volta sem contar.

- **Salvamento automático (MT-15b).** O que vai para o armazenamento local é o mesmo
  arquivo do exercício, sob a chave `dotree.exercise`, gravado depois de cada ação e de
  cada revelação. Na visita seguinte, a página oferece retomar ou descartar. Enquanto a
  escolha não é feita, nada sobrescreve o salvo: montar outra matriz ou abrir um arquivo
  pede confirmação para descartá-lo. Descartar, tanto o exercício salvo quanto o estado
  corrompido, também pede confirmação. O aviso de armazenamento indisponível aparece uma
  vez, na leitura inicial ou no primeiro salvamento que falhar, e sugere exportar o
  exercício.

## Fora de escopo

Compartilhamento por link (D-6); sincronização entre dispositivos; histórico de versões;
contas.
