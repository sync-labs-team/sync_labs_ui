# Roadmap de componentes

O recorte abaixo registra a comparação funcional com catálogos públicos em 05/12/2026, tendo como base a revisão 2a95aeb745af70289269a8da7716c876942adeb6 e seu catálogo de 81 IDs. Não é uma promessa de paridade de API, cópia visual ou implementação de produtos comerciais. Os componentes atuais mantêm seus estados de maturidade e provas próprias; consulte [qualificação](qualification.md).

## Inventário e critérios

- [Referência funcional em TSV](component-reference.tsv): 150 entradas/famílias documentadas no recorte (59 Material UI core, 2 Lab, 22 MUI X, 66 shadcn/ui e 1 família separada AI Elements). O recorte não conta variantes de todas as APIs ou edições comerciais.
- [Backlog deduplicado em TSV](component-backlog.tsv): 41 famílias ou decisões, incluindo composição já possível, melhorias, novas peças, arquitetura e exclusões fundamentadas. Não são 40 componentes novos. Cada linha tem referências, equivalentes atuais, estratégia e aceite observável.

E = equivalente funcional básico; P = parcial; F = lacuna; C = composição com primitivas existentes; N = específico de plataforma/não aplicável à API portátil; X = especialização ou produto, dependente de uso concreto. Combinações registram a nuance. A coluna gap_id liga a entrada à decisão deduplicada (ou baseline existente). A coluna de IDs aponta para [o catálogo da biblioteca](../components.json) na revisão de referência; uma lacuna planejada não está entregue até implementar e verificar sua prova.

## Acompanhamento das decisões

O mesmo [backlog](component-backlog.tsv) registra `delivery_status`, `evidence` e `remaining_scope` para os 41 IDs, sem alterar a classificação comparativa da revisão de referência. Nesta atualização: 24 `pending` (nenhuma nova entrega registrada), 5 `scope-decision` (decisão de escopo, não uma implementação), 12 `partial-published` (D01, D02, D03, D04, C01, C02, C03, C04, M02, M03, M05, P01). Um futuro `published` exigirá prova do aceite aplicável, revisão e publicação identificáveis. `Pending` não quer dizer que a biblioteca não tenha estruturas reutilizáveis; a coluna de aceite permanece o plano de cada decisão. Nenhum estado é promovido automaticamente no catálogo.

### D02 — avanço publicado, ainda parcial

- [b3db3a8](https://github.com/sync-labs-team/sync_labs_ui/commit/b3db3a8bc725501af712725764adb22687e13cd6): virtualização vertical opt-in de DataTable. O fixture [tests_datatable_virtual.rs](../crates/sync_labs_ui_rune/src/tests_datatable_virtual.rs) exercita 10.000 registros, janela de 320pt, 12 linhas montadas na posição inicial e 16 no salto distante, contagem/índices lógicos, teclado, seleção, fixação, ordenação e atualização com a mesma chave; cena `v2-39-data-table-virtual`. Não é medição de FPS nem de todo o custo de processamento.
- [4afeac29](https://github.com/sync-labs-team/sync_labs_ui/commit/4afeac29f1403bd4e925d38fb99667a208622d73): filtro explícito aplicado pelo host, composição de filtro por coluna e editor de texto inline, sessão por endereço/revisão, validação/Salvar/Cancelar/Enter/Escape, retorno à célula fora da janela, sem autosave. [tests_datatable_filter_edit.rs](../crates/sync_labs_ui_rune/src/tests_datatable_filter_edit.rs) e cenas `v2-39-data-table-filter-edit` / `v2-39-data-table-filter-edit-active`. Os gates locais dessa revisão passaram 459 testes unitários Rune (1 ignorado), 42 de integração e 96 doctests (2 ignorados); checker de quatro estados, 20 capturas, zero bloqueantes após corrigir alvos de 24pt, nove avisos e observações de contraste/viewport ainda indeterminadas. Os arquivos de captura e logs não foram incluídos no repositório; os testes e cenas publicados permitem reexecutar a prova.

A sonda histórica baseada em `scroll_x` e `on_layout_tx` (1.000 colunas de 80pt, viewport 320pt) encontrou um frame intermediário de 320pt inteiramente vazio após salto de roda em X. A janela nativa do Rune fixado `a498c07` permite usar `virtual_cols` no mesmo viewport de `virtual_rows`. A prova exploratória e a falha antiga permanecem documentadas em [rune.md](rune.md).

A entrega local opt-in `DataTable::virtual_cells::<S>(body_height)` usa um viewport XY compartilhado, cabeçalho fixado ao topo e janelas nativas independentes de linhas e colunas, com extensões conhecidas da apresentação validada. O modo usa uma linha de texto por célula, truncada visualmente quando necessário, com valor integral na árvore de acessibilidade. A altura uniforme considera densidade e tamanho da fonte. Aplicar filtro, ordenar, selecionar, reordenar colunas e alterar larguras/visibilidade continuam sendo ações do host. A ordem das linhas fornecidas não é modificada pela biblioteca. As teclas de navegação preservam o outro eixo; o foco e a seleção são distintos. Cabeçalho e células mantêm índices lógicos, e as chaves de célula usam endereço com comprimento de ID de linha em bytes em um namespace separado quando o ID de coluna contém como sufixo outra coluna do esquema (separada por hífen). As demais chaves preservam o formato simples, inclusive as colunas padrão de EventTape. A decisão usa o esquema completo, incluindo colunas ocultas; uma mudança estrutural de esquema que introduza uma ambiguidade pode alterar a chave afetada.

Em `tests_datatable_virtual.rs`, uma DataTable real de 1.000 × 1.000 células sintéticas montou 8 linhas e no máximo 6 colunas por janela no primeiro frame, chegando a 11 linhas e 10 colunas por janela nos maiores movimentos. Cobertura contínua dos frames amostrados, alinhamento do cabeçalho e corpo dentro de 0,5pt, roda separada em X (64.000pt) e Y (26.400pt), salto XY instantâneo, resize e retorno ao início; larguras distintas e alterações de ordem/visibilidade, fonte e densidade também foram verificadas. O teste da cena `v2-39-data-table-windowed` executa salto distante, seleção, filtro por Return, limpeza e ordenação local sobre a matriz fictícia. São provas funcionais e de montagem no runtime, com contagens/índices/valores na árvore de acessibilidade.

Os modos existentes `DataTable::new` e `virtual_rows` preservam a apresentação com quebra de texto. A solicitação de fixar coluna, edição inline ou linhas decoradas/especiais suspende a janela horizontal de forma explícita e mantém o caminho de linhas virtuais anterior. Controles de apresentação seguem fora da janela; as interações avançadas de filtro, edição multicélula, fixação com janela horizontal ativa e qualificação do foco durante rolagem manual para fora da janela permanecem em aberto. O teste exercitou rodas separadas, não gesto diagonal. A qualificação nativa e em outras plataformas, publicação e aceite visual desta nova cena continuam pendentes; D02 mantém escopo parcial.

Na revisão fixada `a498c07`, novos testes de viabilidade em `tests_column_window_probe.rs` exercitam `virtual_cols` nativo com um viewport de 320pt e 1.000 colunas de 80pt, quatro fontes horizontais independentes (cabeçalho e três linhas). Sem lacuna acima de 0,25pt nem divergência dos identificadores e posições X a cada frame amostrado de wheel de 64.000pt, salto instantâneo, resize e retorno ao início. A roda não reconstrói a view; o teste montou inicialmente 6 e no máximo 32 colunas por fonte. `virtual_grid` de 1.000 colunas fixas por 20 linhas montou 5.000 células inicialmente e 7.000 após salto XY, por janelar linhas completas. Uma segunda sonda aninhou `virtual_rows` e `virtual_cols` no mesmo `scroll_xy` com cabeçalho fixado ao topo, em 1.000 × 1.000 células sintéticas: inicialmente 9 janelas de linha (incluindo cabeçalho) e até 6 colunas por linha, máximo 26 janelas de linha e 20 colunas por linha durante as rodas separadas nos eixos X e Y. Cobertura geométrica e alinhamento se mantiveram a cada frame amostrado, inclusive no primeiro frame de salto XY, resize e retorno ao início. Uma célula focada e ainda visível preservou sua chave e foco após resize. São sondas com medidas fixas usando o runtime real, sem alteração na DataTable. Gestos diagonais, colunas fixadas e variáveis, edição/filtro/sort/seleção, foco fora da janela e qualificação nativa continuam por provar.

### D03 - Combobox agrupado e multipla escolha

Os commits publicados `b223762` e `eac0f1d` ja oferecem `Combobox::from_choices` com `ComboChoice`, grupos, IDs estaveis, selecao do host e callbacks explicitos, valores repetidos com identidades distintas, modo unico/multiplo, estados de carga/vazio/indisponibilidade e guarda de geracao/consulta para resultados assincronos. `Tags` continua sendo composicao distinta para representar/remover escolhas. Seis testes em `tests_combobox_groups.rs` e cinco cenas `v2-10-select-combobox-grouped-*` (single/multi/loading/stale/disabled). Qualificacao local 20/12/2026: codigo D03 identico entre `77786e2`, `be0ec44` e `e008d56`; seis testes Windows e Linux headless no primeiro produto, teste da vitrine central, checker Windows 0 bloqueantes/0 indeterminados/3 avisos, 20 capturas light/dark em 360/1280 e replays de selecao multipla e resolucao da geracao stale no produto `e008d56`. Nao houve reimplementacao. AX nativo, outras plataformas e aceite visual especifico permanecem gates separados.

### D04 — avanço publicado, ainda parcial

- [e0f54105](https://github.com/sync-labs-team/sync_labs_ui/commit/e0f54105fe9bb48f789dbdc189ee1ec091d09a22): árvore virtual opt-in com foco no contêiner, seleção lógica do app, montagem limitada e estados de carga controlados pelo host. Sete testes dedicados; novas cenas no ID34, sem novo componente. [Provas Windows e limites](qualification/windows-tree-e0f5410.md): checker 55 capturas, regressão histórica 12 arquivos, três replays e 16 coordenadas nativas. Os achados observadores e a falta de associação completa de ancestrais do trace virtual permanecem explícitos.
- Edição/renomeação, reordenação/drag, qualificação das outras plataformas, acessibilidade do SO e aprovação visual ainda pendentes; não há I/O da biblioteca.

### C01/C02 — controles com prova delimitada

[Revisão c8ed069](qualification/windows-controls-c8ed069.md): ToggleGroup com seleção independente pelo host (81), e InputOtp com um editor real por slot (82). Naquela revisão, o aceite original de C02 com textbox único ainda não tinha sido implementado. Os testes e a qualificação Windows cobrem os quatro estados históricos. A evolução local de C02 usa um único textbox numérico nomeado, slots visuais e uma dica de preenchimento automático de código de uso único do Rune. O host mantém o rascunho e recebe as alterações. Entrega de autofill pelo sistema, IME real, AX nativa e outras plataformas ainda precisam de qualificação; não há autenticação.

### P01 — arquitetura e plataformas com prova delimitada

[Comandos CPU e composição offscreen Windows, d184295](qualification/windows-display-list-d184295.md) e [gates puros Linux local WSL2, 62000574](qualification/linux-wsl-62000574.md) ampliam o registro sem afirmar motor completo, execução de janela Linux local ou qualificação global de plataformas. Os critérios originais e provas independentes permanecem.

### M02 — mensagem com conteúdo e ações do host

[Revisão fc32a85](qualification/windows-message-fc32a85.md), ID83, adiciona agrupamento semântico de mensagem/autor/hora/status e conteúdo arbitrário com ações explícitas. Provas Windows delimitadas: 617 testes, 15 capturas, cinco replays headless e 12 coordenadas nativas. Scroll ancorado/virtualização de mensagens, anexos, composer e demais plataformas permanecem escopo próprio; sem backend ou promessa de paridade de produtos.

### D01 e M03 — lista virtual e rolagem ancorada

D01 (ID84, lista virtual de altura fixa) e M03 (ancoragem de anexar/inserir sobre a lista de altura variável) constam como `partial-published` no [backlog](component-backlog.tsv); evidências, cenas e prova nativa Windows em [windows-native-88219f8.md](qualification/windows-native-88219f8.md). AX nativo do SO, replay, outras plataformas e aprovação visual humana seguem pendentes.

### M05 — bloco de código

ID85, `partial-published` no [backlog](component-backlog.tsv) (4fe5bf9; [tests_code_block.rs](../crates/sync_labs_ui_rune/src/tests_code_block.rs); cenas `v2-85-code-block*`). Documentos acima de 1000 linhas usam uma janela virtual de 320 pontos, com todas as linhas lógicas acessíveis por rolagem, teclado e seleção entre janelas. A sintaxe continua calculada sobre o texto desenhado completo, com marcas e numeração preservadas. Ctrl+C copia o texto selecionado desenhado, inclusive separadores em branco internos; o botão Copiar entrega o texto original completo ao host. A cena `v2-85-code-block-virtual` exercita 1200 linhas. Até 1000 linhas permanece a apresentação anterior. Pendentes: rolagem horizontal pelo teclado em blocos menores sem quebra, Ctrl+C real com linhas finais em branco, anúncio do live region, OS AX, outras plataformas e aprovação visual humana.

### N02 — composição local de SpeedDial

A receita executável em `vitrine_v2/b.rs` usa o estado expandido pertencente ao app, `Button::accent_round` como acionador com `expanded`, e ações nomeadas com `Button::row` em um grupo. O app monta as ações ao expandir e as desmonta ao fechar. `Node::on_escape` atua quando o foco está dentro da composição e permite consumir Escape. Selecionar uma ação ou fechar por Escape retorna o foco ao acionador com `Tx::focus`. As cenas `v2-01-button-speed-dial` e `v2-01-button-speed-dial-open` pertencem ao ID 01. O teste de composição comprova teclado, ponteiro e estado do host.
### T01 — composição local de data e hora

A receita executável em `vitrine_v2/c.rs` combina `DatePicker` e `TimePicker` com uma tupla de `CivilDate` e `CivilTime` mantida pelo app. Os limites de data são repassados ao calendário. O app compara a tupla completa com os limites inclusivos, mostra o erro de intervalo e desativa Aplicar quando o rascunho está incompleto ou fora dos limites. Limpar limpa o rascunho; Aplicar registra somente o valor válido. O calendário gregoriano usa DD/MM/AAAA e a hora civil tem precisão de minutos em 24h, sem fuso horário ou conversão para instantes. As cenas `v2-14-date-picker-date-time`, `-invalid` e `-empty` pertencem ao ID 14.
### T02 — intervalos civis por composição

As receitas em `vitrine_v2/c.rs` usam dois `DatePicker` ou dois `TimePicker` com rótulos inicial/final e estado do host. Os dois limites devem estar dentro da faixa inclusiva, com início menor ou igual ao fim. O app mostra erro de ordem/limite, desativa Aplicar quando inválido e permite limpar apenas o rascunho. O exemplo de horas usa um único dia civil em 24h; não interpreta passagem da meia-noite nem fuso. Cenas `v2-14-date-picker-range` e `v2-15-time-picker-range` (e estados `-invalid`) usam os IDs existentes 14 e 15.
### M04 - Composer por composição

A receita executável em `vitrine_v2/b.rs` combina `InputGroup::multiline`, `TextEdit`, `Upload` e `Button`. O host mantém o texto, a lista de anexos e os envios aceitos. Nesta política de exemplo, o envio exige texto não branco ou anexo preparado; todos os anexos devem estar em `UploadStatus::Completed` com identificadores válidos e distintos. Anexos aguardando, em progresso, cancelados ou com erro impedem o envio até o host resolver ou remover a entrada. O host pode rejeitar uma tentativa e preservar o rascunho integralmente; aceitar registra o texto e os IDs e limpa o rascunho. Cancelar limpa apenas o rascunho. Enter e o botão Enviar passam pelo mesmo guarda; Shift+Enter insere uma quebra de linha. A escolha e a conclusão de anexos são simuladas pelo host, sem leitura de arquivos, rede ou agente. As cenas `v2-87-input-group-composer`, `-pending` e `-rejected` pertencem ao ID 87 existente.

### M02/M03 - conversa por composição

A cena `v2-84-virtual-list-composer` do exemplo `vitrine_v2/b.rs` usa `MessageBubble` (ID 83), `VirtualList::auto_height().follow_end(true)` (ID 84) e a receita M04. O host guarda a ordem do histórico, IDs estáveis, texto, anexos e recibos aceitos. Um envio aceito acrescenta uma mensagem própria com o texto e IDs dos anexos; recusa e cancelamento não acrescentam. Mensagens anteriores são inseridas antes das atuais e novas mensagens recebidas depois delas. A lista mantém a âncora durante a leitura e segue o fim quando o leitor está lá. Neste exemplo, o contador de não lidas conta chegadas remotas até a ação explícita de marcar lidas e ir ao fim; a visibilidade parcial de uma linha não determina leitura. Ações das mensagens são do host; o foco de uma ação montada continua na mesma linha durante inserções. Ao sair da janela virtual, não existe promessa de reter o foco individual. Dados e entregas são fictícios, sem transporte ou agente.

### N01 - menu hierarquico e popover local

A fachada `Menubar` (ID98) recebe `MenuTreeItem` com IDs estaveis, caminho aberto e callbacks explicitos do app; submenus usam o toolkit nativo fixado, com navegacao por setas, fechamento por Escape e retorno de foco. `Popover` amplia o ID63 para conteudo arbitrario e estado de abertura do host, com rotulo, ancora e dismiss. `ContextMenu` e `ChipMenu` existentes preservam sua API. Cenas `v2-98-menubar`, `v2-98-menubar-open`, `v2-98-menubar-nested`, `v2-63-popover-menu-arbitrary` e `-open`; nenhuma acao de dominio ou I/O. Qualificacao local e aprovacao humana/publicacao permanecem fluxos separados.

### G05 - SankeyChart

O host fornece nós com colunas explícitas e conexões direcionadas com pesos opcionais. Apenas conexões positivas, finitas, entre nós conhecidos e em colunas crescentes produzem fitas. A ordem das colunas é crescente; a ordem dos nós e o empilhamento seguem o host. A espessura global é normalizada pelo maior peso antes da soma, e cada fita tem a mesma espessura nas duas pontas. Identificadores duplicados ou vazios, destinos inválidos, conexões reversas, pesos ausentes e zero ficam explícitos na lista passiva de conexões. Rótulos dos nós e pesos permanecem visíveis em texto, inclusive em telas estreitas com rolagem horizontal do gráfico. Pesos positivos abaixo da precisão gráfica mantêm o valor original e uma indicação textual. O componente não infere topologia nem balanço de fluxo. A cena interativa é `v2-99-sankey-chart`.


### G06 - RadialChart

O host fornece eixos ordenados, séries e uma faixa radial finita crescente. O modo linha liga observações adjacentes válidas, preserva lacunas e mantém a sequência aberta. O modo barra agrupa séries por setor angular e usa zero como base quando pertence à faixa; caso contrário usa o mínimo explícito da faixa. Modo, rótulos (com numeração para rótulos vazios), valores originais, base e faixa estão visíveis em texto, com valores ausentes, inválidos e fora da faixa sem projeção falsa. A cena canônica é `v2-100-radial-chart`, com alternância local entre linha e barras e amostras normais, limites e vazias.
### M07 - rastro de eventos por composição

As cenas `v2-45-timeline-trace` e `v2-45-timeline-trace-empty` compõem `Timeline` (ID45), `Accordion` e `CodeBlock`. O host fornece IDs, ordem, horários, títulos, estados e dados de cada evento, com referências opcionais. Selecionar um evento abre os detalhes mantidos pelo host; fechar, reabrir e Escape seguem o comportamento do Accordion, incluindo retorno de foco. Eventos novos de exemplo são acrescentados ao fim sem selecionar ou executar uma ação externa. Se a seleção não está presente no fluxo atual, os detalhes não aparecem. Copiar registra somente os dados originais no host fictício; o estado Copiado exige o mesmo ID e o mesmo payload atual. O exemplo não infere topologia, não executa dados nem coleta telemetria.

### M06 - Questionário por composição

A cena `v2-11-field-form-questionnaire` do ID11 compõe Form, Stepper (ID30), RadioGroup, CheckBox e TextField. O host mantém as respostas, o progresso e o recibo fictício. A escolha de projeto e a observação são obrigatórias; as preferências são opcionais e escolhas desativadas não são aceitas. Avançar e concluir validam os requisitos, mostram o erro e focam o primeiro controle que precisa de atenção. Voltar e revisitar etapas concluídas preservam o rascunho. A conclusão guarda uma única cópia das respostas originais e exibe o recibo. A receita é local e inteiramente fictícia, sem transporte, coleta ou armazenamento.
### P03 - fundação por composição

A cena `v2-37-fit-grid-foundation` do ID37 compõe os recursos públicos já existentes. Node row/col organiza títulos e controles, tokens TYPE/SPACE/RADIUS definem a apresentação, Surface agrupa o conteúdo e FitGrid distribui cartões com quebra responsiva. Uma região nomeada de rolagem permite chegar aos cartões inferiores. A dica textual descreve os comandos reais Tab, Enter e Espaço; os botões atualizam a seleção do host, com marcador explícito e status acessível. Cada cartão tem título e ação nomeada. A composição usa somente dados fictícios e nenhuma ação externa.
### D04 - renomear e reordenar por composição

A cena `v2-34-tree-edit-reorder` do ID34 compõe Tree virtual, TextField e Button. O host mantém nós, IDs, seleção, expansões e o rascunho de um nome vinculado ao ID original: mudar a seleção não altera o alvo nem confirma o rascunho. Enter ou Salvar aplica um nome não branco ao item ainda existente; Cancelar ou Escape preserva o nome anterior. O editor usa a ponte Rune com preview de teclado restrito ao seu grupo para receber Escape mesmo no campo nativo. A composição IME mantém precedência. Mover acima/abaixo troca somente irmãos do mesmo pai dentro de limites, mantendo ID, subárvore e seleção. Após salvar, cancelar ou mover, o foco volta ao contêner da árvore. O fluxo de carga de um ramo permanece explícito e local. A receita não inclui arrastar diretamente linhas da árvore nem mover entre pais; esses gestos e a qualificação nativa continuam pendentes.

### O01 - qualificação do OrgConnector

As cenas existentes `v2-88-org-connector` e `v2-88-org-connector-working` demonstram o conector decorativo ID88. A área do organograma permite rolagem horizontal em tela estreita e os cartões dos agentes informam o estado do host em texto. A geometria rejeita coordenadas não finitas, distâncias ou parâmetros de tracejado não representáveis e limites explícitos de 16.384 pontos lógicos, 4.097 amostras e 4.096 intervalos de tracejado (até 4.097 peças contando a primeira parcial); uma geometria vazia não monta canvas ou limites inválidos. O traço sólido, a curva válida, o tracejado animado e a retenção da primeira fase em movimento reduzido continuam com o comportamento existente. A prova anterior de políticas nativas corresponde à revisão histórica `d6ba5cd`; a qualificação corrente permanece vinculada à revisão local.

### ID77 - InteractiveSeriesChart, série e volume em painel

O escopo deferido de SYN-47 e P7fix passa a incluir volume nos modos linha e área da cena `v2-77-interactive-series-chart`. A API `series_volume` recebe um mapa opcional do host por ID estável de `SeriesPoint`. A janela usa esse mapa sem associar barras OHLC por índice ou horário. Volume zero tem marca na base e valor textual, enquanto valores ausentes, negativos ou não finitos ficam sem marca e com indicação de indisponibilidade. A primeira ocorrência de um ID ocupa a identidade acionável em todo o conjunto de dados, inclusive após rolagem da janela. O painel é controlado por `volume`; o texto continua descrevendo as observações fornecidas. Aplicações que usam linha ou área sem o mapa preservam a apresentação anterior, e candles mantêm seus próprios volumes. A qualificação das cenas e a aprovação visual humana são gates separados.

## Decisões de escopo de 20/12/2026

Kayo decidiu literalmente "Sim, manter o escopo portátil e adiar as especializações" para D05 (agrupamento/agregação especializada de grid), D06 (servidor/pivot/fórmula/IA/export), M08 (elementos de IA especializados), G07 (mapas) e P02 (utilidades específicas de DOM). As cinco entradas ficam fora do escopo atual até uma demanda genérica concreta ou contrato de plataforma aplicável. São decisões de escopo, sem promoção de implementação ou publicação.

Para D02, Kayo decidiu "Implementar na DataTable real". A prova de viabilidade do pin Rune a498c07 permite avançar a virtualização bidimensional com janela de colunas e linhas, mantendo interação e contratos de estado do host. Os testes sintéticos de viabilidade não constituem implementação da DataTable. A implementação opt-in local `DataTable::virtual_cells` foi concluída em 270588a, com a prova descrita acima; aceite humano, qualificação nativa e limitações do escopo permanecem separados.

## Ondas de evolução

| Onda | Famílias | Escopo |
|---|---|---|
| Controles e navegação | C01–C05, N01–N02 | Toggles independentes, código em slots, grupos/adornos via composição, menus, transferência |
| Dados | D01–D06 | Listas/tabelas virtualizadas, filtro/edição host, árvore, combobox; especializações só por demanda |
| Calendário | T01–T03 | Data/hora, intervalos, agenda dia/semana; eventos preparados pelo app |
| Conversação e IA | M01–M08 | Anexos, mensagens, scroll, composer, código, questionário, traces neutros; sem backend de IA |
| Layout e mídia | L01–L06 | Split-pane, proporção, galeria, carrossel, masonry, direção RTL |
| Gráficos | G01–G07 | Verificar equivalentes e estender apenas necessidades reais; dados preparados pelo app |
| Arquitetura e plataforma | P01–P03 | Validação por plataforma, composição pública, não duplicar ferramentas específicas de DOM |

Cada nova peça deve ter estado e callbacks pertencentes ao app, sem dependência em operações de domínio; nome, papel, valor/estado e teclado/foco adequados; exemplo de API, testes, cena própria e checker; revisão independente. Novas entradas são candidatas até evidência específica. Onde a composição pública atende, documentar o exemplo é preferível a adicionar uma peça duplicada. Onde o produto de referência é especializado ou comercial, avaliar a real necessidade genérica, sem copiar implementação, identidade visual ou prometer recursos que não foram testados.

## Referências oficiais

- [Material UI — componentes](https://mui.com/components/)
- [MUI X — visão geral](https://mui.com/x/introduction/), [Data Grid](https://mui.com/x/react-data-grid/), [data e hora](https://mui.com/x/react-date-pickers/), [gráficos](https://mui.com/x/react-charts/) e [Scheduler](https://mui.com/x/react-scheduler/). MUI X é separado de Material UI core; recursos Community, Pro, Premium e previews não são requisitos equivalentes.
- [shadcn/ui — componentes](https://ui.shadcn.com/docs/components). AI Elements é uma família separada, não uma promessa de paridade com todos os seus recursos.

Este registro é um mapa técnico de escopo, não um relatório de conclusão nem um substituto para a qualificação revisada.
