# Windows — preferência de GPU pela API do Rune: padrão na Intel, alto desempenho na RTX 3070

Revisão de código testada: `b11977c606e75b56ee344753a6ab7741052d43d1` (branch local `gpu-preferencia`, sem push; o código é o de `6bd04e3`, o commit seguinte só mexe em documentação). Rune: `a498c07e3aeb65e6c87ef7d656567aa9ada9ef72`. Escopo: a opção `RenderPlan::with_gpu_power(GpuPower::HighPerformance)`, que `bridge::render_policy` passa a `App::gpu_power_preference` do Rune, e o padrão `GpuPower::Default`, que não chama nada. Cenas dos IDs 84 e 85 e as dez cenas de preset de aparência, tema escuro, quatro políticas. Também é a prova nativa do pin `a498c07e` nesses IDs. Não altera a maturidade do catálogo nem promove aprovação global.

## Execução

Executável release construído com `cargo build --release --locked -j 1 -p sync_labs_ui_rune --example vitrine --features rune/tooling`, SHA-256 `5ef0439f2b4f35827e03a6a56753d29c07f30755d1298b56a0b4b394e5432287`. O mesmo executável rodou as duas matrizes. `test_qualify.py` passou 13/13 antes de cada uma. Uma chamada de `qualify.py` por cena, `--mode cpu --mode gpu --mode auto --mode hybrid --theme dark --native`, 1280×800, com `RUNE_GPU_LOG=1` no ambiente do coletor.

- **(a) Padrão:** sem `SYNC_UI_QUALIFICATION_GPU`. As 24 proveniências registram a mesma revisão, o mesmo executável, Windows 11 (10.0.26300) e nenhuma variável de sobreposição presente, `WGPU_POWER_PREF` e `WGPU_ADAPTER_NAME` incluídas. O log nativo traz `gpu_power: Default` no plano nas 96 execuções.
- **(b) Alto desempenho:** com `SYNC_UI_QUALIFICATION_GPU=high`. As 24 proveniências registram a mesma revisão e o mesmo executável, `SYNC_UI_QUALIFICATION_GPU` presente e todas as outras sobreposições ausentes, `WGPU_POWER_PREF` e `WGPU_ADAPTER_NAME` incluídas: nenhuma variável de ambiente escolheu a placa. O log nativo traz `gpu_power: HighPerformance` no plano nas 96 execuções.

Na matriz (a), duas cenas caíram por memória da máquina (outros processos) e foram repetidas uma vez, inteiras, com memória livre; as duas passaram. A tentativa falha está preservada nos brutos locais e não entra na contagem:

- `v2-85-code-block-wrap`: o coletor encerrou a janela Auto com `memory-pressure` e parou antes do Hybrid.
- `v2-theme-preset-tritan`: o Hybrid não abriu (`memory-pressure-before-launch`).

A matriz (b) passou na primeira tentativa.

## Resultado

Adaptador informado pelo Rune nas notas do log nativo, com o motivo impresso pelo próprio Rune:

| Matriz | Adaptador nas execuções GPU, Auto e Hybrid | Motivo |
|---|---|---|
| (a) padrão | **Intel(R) UHD Graphics** em 72/72 (24 + 24 + 24) | `Dx12, IntegratedGpu, 0000:00:02.0: the GPU driving the primary display` |
| (b) `HighPerformance` | **NVIDIA GeForce RTX 3070 Laptop GPU** em 72/72 (24 + 24 + 24) | `Dx12, DiscreteGpu, 0000:01:00.0: app power preference (HighPerformance)` |

CPU não cria adaptador (cpu-observed, sem nota de adaptador), nas duas matrizes. Em (b), o motivo é o da preferência do app, não o de `WGPU_POWER_PREF`, que aparecia na prova do contorno antigo ([windows-rtx-5064eb5](windows-rtx-5064eb5.md)).

Cada matriz: 24 cenas × 4 políticas = 96 coordenadas, **96 ok**, 0 falhas, 0 faltando. Cada janela própria saiu com exit 0, com o PID ligado ao registro e com marcadores de apresentação. Cada cena teve captura headless normal e composição Hybrid headless, com PNG e árvore válidos. A opção de alto desempenho vale só para a janela nativa (via `bridge::render_policy`): o headless e o offscreen continuam na Intel, como mostram os 48 `headless.log` de `prova-nativa-3/b`.

| Política pedida | Observação | (a) padrão | (b) alto desempenho |
|---|---|---:|---:|
| CPU | cpu-observed | 24/24 | 24/24 |
| GPU | gpu-observed | 24/24 | 24/24 |
| Auto | transition-observed | 24/24 | 24/24 |
| Hybrid | gpu-observed, coexistence-evidence-no-native-tile | 24/24 | 24/24 |

| ID | Cenas | (a) | (b) |
|---|---|---:|---:|
| 84 (D01 e M03) | v2-84-virtual-list, -passive, -disabled, -empty, -loading, -loading-rows, -messages | 28/28 | 28/28 |
| 85 (M05) | v2-85-code-block, -plain, -diff, -long, -wrap, -empty, -copied | 28/28 | 28/28 |
| theme | oito `v2-theme-preset-*`, `v2-theme-standard-high-contrast`, `v2-theme-sync-labs-high-contrast` | 40/40 | 40/40 |

O agregador `summarize.py` revalidou as 96 coordenadas de cada matriz contra revisão, executável e impressões das fontes, sem divergência.

Hybrid demonstra bytes CPU iniciais e atualizados exatos, imagem semântica headless e caminho wgpu observado; não demonstra tile nativo, atualização semântica do SO, upload fence nem rasterização CPU do componente.

Não é prova de consumo de energia, desempenho, troca de GPU em tempo de execução, outros backends (Vulkan), janela translúcida, pixel nativo, scanout, acessibilidade do SO, replay nativo, tema claro, outros tamanhos, outras plataformas ou aprovação humana. O checker não foi reexecutado nesta revisão no Windows; o gate Linux (`cargo xtask ci --parte check`, `--parte rune`, `--parte puro`, `catalog --check` e `icons --check`) passou no WSL na mesma revisão.

## Integridade local

SHA-256 dos artefatos preservados localmente (brutos não publicados):

- EXE release: 5ef0439f2b4f35827e03a6a56753d29c07f30755d1298b56a0b4b394e5432287
- Índice nativo revalidado, (a) padrão (summarize.py): 772b7f71d03c9381f91b38cce183f260cdb18a38b2aa10d48723af481d595bfb
- Índice nativo revalidado, (b) alto desempenho (summarize.py): d0c3058fa5ff43086e3159644dcea55ca2226582b4f5330f22928ce3279727c1
- Concatenação das 24 proveniências, (a): 3b796900debce82bb8ed4c2dd2ac8fbef5c1f609560bbe23d2c442bdf4fe2b38
- Concatenação das 24 proveniências, (b): 7bbe28ab4d588bd9554c00811fcc44c29f5f62c499c766272bc9c1da2fff3ab3
- Log test_qualify, (a): 4179fe8e8aac2daf17830794fcfbb274370c99419cc8c500878c9860cce78077
- Log test_qualify, (b): afcf38546ee25334d7f96dc989cb2c36d4e0c765e7a8de1705f7322e3789c3dd
- Log do build: 2c10a9cfe0f1cd880814a1ef53a1d93f97cacdca199b3ed5a489ace12adb4160

D01, M03 e M05 continuam parciais: acessibilidade do SO, replay nativo, outras plataformas e aprovação visual humana seguem pendentes.
