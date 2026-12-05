# Evidências de qualificação — Windows, revisão ad83f8f

[Registro por componente, estado e política (JSON)](windows-ad83f8f.json) · [Como repetir as provas](../../tools/qualification/README.md) · [Contrato de renderização](../rendering.md)

Revisão exata de runtime: `ad83f8f0031bd7584200d4d7e4605c188d7bd58e`. Rune: `cb90d9e3a243fa0f8fe30c0d2792fa10e3351c73`. O registro lista o resultado observado em cada coordenada, os hashes da evidência e as ações/asserções testadas. As revisões posteriores `5d8454a` (testes) e `3fe0c34` (ferramenta xtask) não alteraram o runtime exercitado; os resultados nativos e do checker continuam ligados à revisão realmente executada, sem atribuí-los a outra revisão. Os artefatos brutos foram preservados localmente; não são arquivos publicados nem links públicos. O JSON usa referências lógicas relativas e SHA-256, sem caminhos locais ou dados de usuário.

Hash do executável Windows de prova: `783fc560125b21292b4a401590f9df0a1d8924e78b4fc57f3cd06e8119e026aa`. Hash do índice nativo revalidado: `98fe5e4fec730afc789fb9c68d5bd39176b0a8717f27d744a7a8d619ab579246`. Hash do registro JSON publicado: `9dd94ec1edeb12e7a52b2c9aa6a95804edee98c25a3436ed903bd221b5817379`.

## Janelas nativas — Windows

81 IDs; 105 cenas/estados únicos (incluindo as primárias); 420 execuções sequenciais de janela real opaca, tema escuro, 1280×800 pontos. Cada execução terminou com código 0, PID do executável ligado ao registro e marcadores de apresentação. O adaptador observado foi Intel UHD Graphics, caminho wgpu DX12 integrado. Não foi uma medição de FPS, latência de pintura, consumo ou scanout.

| Política pedida | Caminho observado | Coordenadas |
|---|---|---:|
| CPU | CpuPainter | 105/105 |
| GPU | wgpu direto | 105/105 |
| Auto | CPU inicial → wgpu após handover explícito | 105/105 |
| Hybrid | wgpu com superfície CPU explícita; bytes iniciais/atualizados exatos | 105/105 |

Hybrid adiciona uma imagem CPU de 64×24 pontos ao cenário, sem afirmar que a própria peça foi rasterizada em CPU. Em 100 estados, a imagem também consta na árvore headless; nos cinco estados modais (CommandPalette, Sheet, Dialog, BottomSheet, ConfirmDestructive) a imagem subjacente permanece no elemento de desenho mas está inerte e corretamente ausente da árvore acessível do modal. A classificação derivada revalida o registro, a árvore, o modal ativo e seus hashes, sem alterar o resultado original.

O piloto Button observou quatro árvores **do sistema operacional** (uma por política), incluindo o rótulo atualizado da imagem Hybrid. O método PrintWindow produziu pixels não uniformes em CPU e Auto (Auto não atribuível com segurança ao caminho GPU) e imagem uniforme não confiável em GPU/Hybrid. Não há prova de pixel nativo da imagem Hybrid nem árvore do SO por todos os estados. Capturas headless e seus hashes permanecem independentes: 105 cenas normais e 105 composições Hybrid, não 420 imagens distintas.

## Checker e regressão

Checker compilado e executado no checkout limpo exato: cabeçalho da revisão `ad83f8f`, 129 cenas, 399 capturas, **0 achados bloqueantes e 0 indeterminados bloqueantes**. O exemplo com defeitos plantados falhou exatamente nos três defeitos esperados; ambos os self-tests passaram. O relatório tem 49 avisos (48 exclusões de movimento/instabilidade e um aviso de configuração), 14 aplicações de três exceções e 5.887 achados em regras de observação: 80 falhas não bloqueantes (35 movimento, 35 contraste de texto, 10 foco visível), 5.807 indeterminados. Não são aprovação estética, conformidade WCAG total ou cobertura integral de acessibilidade. O JSON preserva contagens e falhas observacionais por estado.

Cobertura baixa declarada pelo checker: forma, ícones, identidade, paleta, tema Sync Labs, tipografia, Markdown (38) e Divider (52). A dependência local do próprio workspace não fornece `library_rev` de consumo Git no relatório; o checkout real e o cabeçalho exato do checker foram conferidos separadamente.

Regressão contra a base C5 publicada `709aa4c5a3a25127083fc6757a2d54ee9c3c45d9`: **396 PNGs iguais byte a byte e 396 árvores JSON iguais byte a byte**, nas mesmas cenas, tema, tamanho e variante de captura. Nenhuma captura comum ausente. As três novas capturas pertencem ao novo estado delimitado do DockableWorkspace (76): normal escuro/claro e Tab escuro. Isso comprova preservação das capturas anteriores sob a mesma configuração, não uma nova aprovação humana.

## Interações e semântica

Os 81 IDs têm asserções selecionadas e resultados verificáveis: 134 referências a testes exatos (125 nomes únicos), com log/revisão/hash no JSON. Incluem callbacks e estado do host, teclado, alvos semânticos, dados, geometria e fases determinísticas; para peças passivas, a ação de ponteiro intrínseca não se aplica. A revisão de testes `5d8454a1e4e40aba2b2ffa5a2a1818556ce5063d` completou os cinco contratos parciais identificados, com 444 testes Rune unitários aprovados e um ignorado preexistente. O teste de rolagem delimitada também foi repetido após integração. Não equivale a 81 replays físicos no SO ou todos os estados opcionais.

## Outras provas delimitadas

- **Web, revisão ad83f8f:** aplicação fictícia com composição de fachada e Rune, Edge real em modo headless, execução de teclado/AX observada. CPU teve canvas CPU visível; GPU e Auto tiveram canvas gráfico visível (em Auto, a fase inicial não foi amostrada). A observação da biblioteca no Web permanece `Unknown`, o DOM foi medido separadamente. Hybrid usou superfície CPU de 120×60, dois buffers RGBA exatos e dois estados reais da imagem no canvas gráfico; 7.200 pixels RGB comparados em cada captura, zero divergências. Não identifica hardware/WebGPU versus WebGL, não prova outros navegadores ou dispositivos.
- **macOS arm64, revisão ad83f8f:** [execução hospedada](https://github.com/sync-labs-team/sync_labs_ui/actions/runs/47566750473), dois self-tests aprovados, relatório 129 cenas/399 capturas, 0 bloqueantes/indeterminados bloqueantes, 49 avisos, 14 aplicações de exceção e 6.033 achados observacionais. É prova headless do checker no macOS, não janela nativa por política, hardware, OS AX ou mobile.
- **MCP do checker, revisão b26bc869:** protocolo stdio real `initialize`, `scenes`, `check`, `view`, erro de cena inválida. Diagnóstico de três defeitos bloqueantes e um contraste observacional, correção de fixture fictícia e rechecagem sem achados. O loop completo por cliente agente não foi provado: Codex sem aprovação interativa em execução não interativa e Claude sem autenticação vigente; nenhuma permissão foi relaxada.
- **Sync Desk, consumidor descartável com biblioteca ad83f8f:** uma única revisão de Rune/RuneKit no lock, dois testes e build aprovados. Checker do próprio commit e da biblioteca consumida conferidos: cinco cenas, 25 capturas, zero bloqueantes/indeterminados/avisos/exceções. Janela real com replay restrito à aplicação fictícia: Auto escuro observou CpuPainter→wgpu; GPU claro observou wgpu solicitado, ambos terminaram com código 0 e estado final esperado de tarefas, quadro, projeto e comentário. A integração ficou em ramo local descartável, sem alteração/publicação do produto real, sem prova de pixels nativos/AX do SO. Hash do relatório: `ffcc0ae5153f9aa95c8bcd973ad93cc9b644031af210979031d7963cd13d205d`.
- **Mobile e outras plataformas:** não há prova equivalente em dispositivo Android/iOS ou janela nativa Linux/macOS nesta revisão. Compilação e provas headless não substituem operação real.

## Estado do catálogo

`candidate` e `runtime_proof: pending` continuam representando a maturidade e a aprovação completas do catálogo. A presente prova de execução nativa Windows cobre as coordenadas listadas, não converte automaticamente a entrada em verificada globalmente. Permanecem separados: lacunas de observação do checker, pixels nativos por backend, AX do SO, replay integral, outras plataformas e aprovação visual humana.
