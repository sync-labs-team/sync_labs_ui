# Windows — árvore virtual e carga controlada pelo app

Código: [e0f54105](https://github.com/sync-labs-team/sync_labs_ui/commit/e0f54105fe9bb48f789dbdc189ee1ec091d09a22). As provas foram executadas sobre o conteúdo dessa alteração antes do commit local. Base de integração `b642044`, sem alteração de dependências ou do pin Rune. Mantêm-se os IDs 27 (TreeBranch) e 34 (Tree), sem promoção do estado de maturidade do catálogo.

## Contrato e testes

- `Tree::virtual_rows::<S>(height)` é opt-in, com linhas de 44pt e janela limitada. O modelo fica no app; apenas a montagem visual/semântica é virtualizada. No [fixture de 10.002 nós lógicos](../../crates/sync_labs_ui_rune/src/tests_tree_virtual_lazy.rs), foram montadas 8 linhas inicialmente e 12 após a rolagem distante. Isso não mede o custo total de preparar os dados, FPS ou latência.
- A tentativa de reter foco na linha virtual fora da janela falhou de fato: após rolar, não havia linha focada, e End não acionava o callback. O modo virtual corrigido mantém o foco no contêiner, usa a seleção do host como cursor lógico e associa o descendente ativo apenas a um item existente. Home/End e setas revelam o destino; a mudança de seleção aciona uma vez o callback. O mesmo extremo pode ser revelado sem pick duplicado; Enter/Space acionam explicitamente o item. O chevron de outro ramo alterna somente aquele ramo, sem selecionar. A árvore não virtual conserva o comportamento anterior.
- `Tree::lazy_branch` representa estado local do host (não carregado, carregando, erro); o app decide expandir/carregar, deduplicar, entregar os filhos ou resolver vazio. Não há requisição, timer, armazenamento ou execução automática da biblioteca. O resultado tardio não reabre um ramo fechado; filhos válidos têm prioridade sobre metadado antigo.
- Sete testes específicos de Harness passam, incluindo ponteiro, teclado, foco estável, AX headless, seleção, atualização com mesma chave, retry/erro/resultados tardios e ausência de reconstruções contínuas da view em repouso.
- Gate Rune/fachada final: 614 testes passaram (471 unitários, 42 integração, 101 doctests), três ignorados, zero falhas; Clippy all-targets com `-D warnings` passou.
- O gerador do catálogo ganhou testes RED/GREEN para strings e tuplas aninhadas, marcadores ambíguos/em comentários, separadores e campo ausente. São 83 IDs e 115 cenas/estados (antes 112); só o ID34 ganha `TreeLoadState` e as cenas `v2-34-tree-virtual`, `v2-34-tree-lazy-loading`, `v2-34-tree-lazy-error`. Na prova do parser, 68 testes xtask e Clippy passaram; o coletor Python, que não mudou, passou 26 testes. `cargo xtask catalog --check` passou novamente sobre o código final.

## Checker e replays

Na configuração legada, cinco cenas (as duas primárias 27/34 e as três variantes novas), dois temas, cinco tamanhos de 360×800 a 1920×1080, mais um Tab escuro por cena: 55 capturas, zero falhas bloqueantes, zero indeterminadas bloqueantes, quatro avisos (três exceções de outras cenas não usadas neste recorte e dependência por caminho local sem verificação Git do pin da aplicação), zero exceções aplicadas. O arquivo de configuração temporário só ampliou os tamanhos.

Uma revisão visual revelou múltiplas bordas de foco internas na árvore virtual, embora o checker bloqueante não reclamasse. A correção mantém um só indicador externo: comparação real normal/Tab teve 50.678→9.180 pixels alterados, 37.320→0 no interior da árvore. O texto de erro selecionado em tema claro também tinha contraste 4,31:1 (cinco tamanhos); a correção usa a cor textual existente sobre o fundo selecionado, mantendo a palavra Falha. Os cinco achados desapareceram; apenas os cinco pares PNG/árvore de erro claro mudaram (100 dos 110 arquivos idênticos); mudanças de pixels restritas ao texto de 85×9 em cada tamanho. Todos os 12 PNG/árvore históricos das cenas primárias coincidem byte a byte com a referência publicada [d552390](https://github.com/sync-labs-team/sync_labs_ui/commit/d5523909ae47a43c348764a5d839e6e70976f00d), que já continha a correção de contraste de seleção clara.

Os achados **não bloqueantes permanecem explícitos**: 130 `unfocusable-control` em treeitems clicáveis não focáveis individualmente (o contêiner possui a navegação e o foco, com provas de teclado separadas), e 10 `viewport-overflow` indeterminados por falta de prova de recorte na captura legada. Não foram adicionados limiares, exclusões ou isenções. Qualificar o padrão composto no checker exige uma revisão própria, não uma supressão genérica.

Com `visibility_trace=true`, as mesmas 55 capturas tiveram todos os 110 PNG/árvore idênticos ao legado e os 55 trios de hashes PNG/árvore/trace verificados. A prova permanece incompleta: a metadata do trace não emite o nó de layout da lista virtual nem o pai de cada linha virtual; a cadeia exigida pelo checker não pode ser ligada. O relatório estrito conserva os 130 achados de foco e apresenta 470 overflow e 180 contraste **indeterminados** por visibilidade do mesmo frame não verificada. Não se atribui aprovação a essa ausência de prova, nem se infere recorte de um retângulo lógico de 440.088pt.

Três replays reais headless no EXE final, em 1280×800 escuro: End/Up revela e seleciona o registro 09999 (posição lógica 10.000/10.000); Left/Right no erro representa retry local e mostra Carregando; Tab/Enter conclui a amostra, monta o filho e retira o status e a ação antigos, mantendo o ID selecionado. Os três scripts terminaram com foco real no contêiner e descendente ativo válido. Árvore e pixels headless foram inspecionados separadamente do SO.

## Janela nativa, escopo delimitado

ID34, quatro cenas × quatro políticas solicitadas, tema escuro, 1280×800: 16 janelas próprias e 16 capturas headless correlatas, todas com exit 0. Observações de runtime: quatro CPU, quatro GPU, quatro transições em Auto e quatro GPU em Hybrid. No contexto Hybrid houve bytes CPU produzidos e atualizados e imagem semântica headless; não houve prova de tile ou atualização semântica do SO nativo. Não é benchmark, prova de GPU física/scanout, acessibilidade nativa, todas as plataformas, aprovação visual humana ou equivalência comercial.

## Integridade local

SHA-256 (artefatos brutos preservados localmente, não publicados):

- EXE final: `0427cad7d2be86580c412e7b6b3bba64344aca39582b54cd52426df636408096`.
- Patch de código: `991303c324d86b12cd19f7e16b6503675a76c2fbd28bd1ecc2d781825d0a982e`.
- Log gate Rune/fachada: `151e0b56ccf103d33bc4c0266754ea54979fbb84d6d8ba8f8264095cd38a73c8`.
- Relatório checker legado: `12fb53408356c7c2cf3ea958fb28094c393815abe0838035bf293347936d113a`.
- Relatório checker trace: `f0a2298f069f70baadb17bb4dac27e7bceb672986c4d978ec583ade688634aab`.
- Manifesto regressão histórica: `0458e4e084d7de72a85f7d54eeadc91b7e3d9b9650c0189c690dd080da14f700`.
- Proveniência do coletor nativo: `66f510c1ab254896364c2c79efea4f049421c8d87e9e626672f1806617a2518b`.
- Verificador dos três replays: `e4d8ffb0619e00101f5b34d03837dd6106c4359afcfeb5e376498ef6072bf0d7`.

D04 continua parcial: edição/renomeação, ordenação/reorganização de nós, drag explícito, outras plataformas e aprovação visual ainda exigem escopo e provas próprios.
