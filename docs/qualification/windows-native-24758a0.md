# Windows — janela nativa do CodeBlock e tema claro de VirtualList, MessageScroller e CodeBlock

Revisão de código [24758a00dd2fbce5b338d258110e3d40e9212d9b](https://github.com/sync-labs-team/sync_labs_ui/commit/24758a00dd2fbce5b338d258110e3d40e9212d9b). Rune: `cb90d9e3a243fa0f8fe30c0d2792fa10e3351c73`. Escopo: só a matriz nativa das quatro políticas para M05 CodeBlock (ID 85) em tema escuro, e para D01 VirtualList e M03 MessageScroller (ID 84) e o CodeBlock (ID 85) em tema claro. Não altera a maturidade do catálogo nem promove aprovação global.

## Execução

Executável release construído com `cargo build --release --locked --offline -j 1 -p sync_labs_ui_rune --example vitrine --features rune/tooling`, SHA-256 `a1caa9ccf1c1bb53b08000f7fc98f67547e0e76aa5b1f41564b947ea9c6eaae2`. O teste do coletor (`test_qualify.py`) passou 13/13 antes da matriz. Uma chamada de `qualify.py` por cena e tema, `--state <cena> --mode cpu --mode gpu --mode auto --mode hybrid --theme dark|light --native`, tamanho padrão 1280×800, sem `--capture-owned`. As 21 proveniências registram a mesma revisão, o mesmo executável, as mesmas impressões das fontes, Windows 11 (10.0.26300) e nenhuma variável de ambiente de sobreposição presente; `WGPU_POWER_PREF` também estava ausente.

Na primeira tentativa, a cena `v2-85-code-block` (escuro) parou na enumeração de cenas, antes de abrir janela, com a memória da máquina abaixo do limite do coletor por causa de outros processos. Ela foi repetida depois, com memória livre, e passou; a tentativa falha está preservada nos brutos locais e não entra na contagem.

Adaptador informado pelo Rune nas notas do log nativo: **Intel(R) UHD Graphics** em todas as 63 execuções GPU, Auto e Hybrid, com o motivo impresso pelo próprio Rune: `Dx12, IntegratedGpu, 0000:00:02.0: the GPU driving the primary display`. A NVIDIA GeForce RTX 3070 Laptop GPU presente na máquina não foi exercitada aqui.

## Resultado

21 execuções de cena × 4 políticas: 84 janelas próprias, todas com exit 0, PID do processo ligado ao registro e marcadores de apresentação, mais 21 capturas headless normais e 21 composições Hybrid headless, todas com PNG e árvore válidos. O agregador `summarize.py` revalidou as 28 coordenadas do tema escuro e as 56 do tema claro contra revisão, executável e impressões das fontes, sem divergência.

| Política pedida | Observação | Escuro | Claro |
|---|---|---:|---:|
| CPU | cpu-observed | 7/7 | 14/14 |
| GPU | gpu-observed | 7/7 | 14/14 |
| Auto | transition-observed | 7/7 | 14/14 |
| Hybrid | gpu-observed, coexistence-evidence-no-native-tile | 7/7 | 14/14 |

| ID | Tema | Cenas | Coordenadas |
|---|---|---|---:|
| 85 (M05) | escuro | v2-85-code-block, -plain, -diff, -long, -wrap, -empty, -copied | 28/28 |
| 84 (D01) | claro | v2-84-virtual-list, -passive, -disabled, -empty, -loading, -loading-rows | 24/24 |
| 84 (M03) | claro | v2-84-virtual-list-messages | 4/4 |
| 85 (M05) | claro | v2-85-code-block, -plain, -diff, -long, -wrap, -empty, -copied | 28/28 |

Hybrid demonstra bytes CPU iniciais e atualizados exatos, imagem semântica headless e caminho wgpu observado; não demonstra tile nativo, atualização semântica do SO, upload fence nem rasterização CPU do componente.

Não é prova de pixel nativo, scanout, acessibilidade do SO, replay nativo, desempenho, outros tamanhos, a GPU NVIDIA, outras plataformas ou aprovação humana. O ID 84 em tema escuro está em [windows-native-88219f8](windows-native-88219f8.md). Os presets de aparência não foram reexecutados em tema claro. O checker não foi reexecutado nesta revisão.

## Integridade local

SHA-256 dos artefatos preservados localmente (brutos não publicados):

- EXE release: a1caa9ccf1c1bb53b08000f7fc98f67547e0e76aa5b1f41564b947ea9c6eaae2
- Índice nativo revalidado, escuro (summarize.py): 6b4fc5bb3850555892dfa384de782a0effe871b6a04b830bdd821f8441c97308
- Índice nativo revalidado, claro (summarize.py): 5032cbfffb5282ed5554f2895d828f9268fb573b65ff7c5f95e26b567e666c7a
- Concatenação das 21 proveniências: f0660bcc182f11fe63b97468bc11201eaef5313381aad251b92acc493fe6d5f4
- Log test_qualify: 3adbe2206585d3c6ef6910fc89b287dc9407156d81104d87790d866286fa148c
- Log do build: 15c6668cdd85cdb42ffd0ca463b700acff3263c06f552a0fe9893751cee76642

D01, M03 e M05 continuam parciais: acessibilidade do SO, replay nativo, outras plataformas e aprovação visual humana seguem pendentes.
