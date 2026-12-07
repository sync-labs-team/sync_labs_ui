# Windows — opção da placa de alto desempenho na RTX 3070 (contorno antigo, substituída)

**Substituída por [windows-native-b11977c](windows-native-b11977c.md)**, que prova a API nativa do Rune (`App::gpu_power_preference`, pin `a498c07e`): a Intel no padrão e a RTX 3070 com `HighPerformance`, 96/96 coordenadas em cada matriz. Este registro fica como evidência do contorno antigo e fora do índice.

**Esta prova é do contorno antigo.** Ela mediu o commit `5064eb5` (Rune `cb90d9e3a`), em que a vitrine gravava `WGPU_POWER_PREF` com `unsafe set_var`. A bridge agora chama `App::gpu_power_preference` e o contorno saiu sem chegar à main. Nada abaixo vale para a API nova.

Revisão de código testada: `5064eb5cdb1b1a29cd7811afae83880950423167` (branch local `gpu-preferencia`, sem push). Rune: `cb90d9e3a243fa0f8fe30c0d2792fa10e3351c73`. Escopo: a opção `RenderPlan::with_gpu_power(GpuPower::HighPerformance)` ligada na vitrine por `SYNC_UI_QUALIFICATION_GPU=high`, nas cenas dos IDs 84 e 85 e nas dez cenas de preset de aparência, tema escuro, quatro políticas. O padrão (`GpuPower::Default`) não muda: a prova [windows-native-24758a0](windows-native-24758a0.md) mostra a Intel com o motivo `the GPU driving the primary display`.

## Como a opção chegava ao adaptador (contorno antigo, `5064eb5`)

O Rune `cb90d9e3a`, fixado na época, não tinha API para a preferência de energia (a `a498c07e` tem; falta 37 do [docs/rune.md](../rune.md)); ele lê `WGPU_POWER_PREF` ao escolher o adaptador e, no Windows com DX12, escolhe por `EnumAdapterByGpuPreference` do DXGI. `bridge::gpu_env(plan)` devolve `("WGPU_POWER_PREF", "high")` só para `HighPerformance`. A vitrine grava a variável no início do `main`, antes de qualquer janela ou thread, e só se nem ela nem `WGPU_ADAPTER_NAME` já existirem. A biblioteca proíbe `unsafe` e `std::env::set_var` é `unsafe` na edição 2024, por isso quem grava é o app.

## Execução

Executável release construído com `cargo build --release --locked --offline -j 1 -p sync_labs_ui_rune --example vitrine --features rune/tooling`, SHA-256 `417622c49fbf081a64264930e14c300158c14a223ee0d200cad0418e35d60700`. `test_qualify.py` passou 13/13. Uma chamada de `qualify.py` por cena, `--mode cpu --mode gpu --mode auto --mode hybrid --theme dark --native`, 1280×800, com `SYNC_UI_QUALIFICATION_GPU=high` e `RUNE_GPU_LOG=1` no ambiente do coletor. As 23 proveniências registram a mesma revisão e o mesmo executável, `SYNC_UI_QUALIFICATION_GPU` presente e `WGPU_POWER_PREF` ausente no ambiente do coletor: a variável que o Rune leu foi gravada pela vitrine. O log nativo traz `gpu_power: HighPerformance` no plano.

## Resultado

Adaptador informado pelo Rune nas notas do log nativo: **NVIDIA GeForce RTX 3070 Laptop GPU** em todas as 66 execuções GPU, Auto e Hybrid que abriram janela (22 + 22 + 22). O motivo impresso pelo Rune (`Dx12, DiscreteGpu, 0000:01:00.0: WGPU_POWER_PREF`) aparece em 67 logs: as 66 janelas e o log da execução GPU que falhou. CPU não cria adaptador (cpu-observed, sem nota de adaptador).

Medido: 96 coordenadas pedidas, 90 presentes, **89 ok e 1 falha**, **7 faltando** (4 de `v2-theme-sync-labs-high-contrast` e 3 de `v2-theme-standard-high-contrast`).

| Política pedida | Observação | Coordenadas ok |
|---|---|---:|
| CPU | cpu-observed | 23 |
| GPU | gpu-observed | 22 (mais 1 falha) |
| Auto | transition-observed | 22 |
| Hybrid | gpu-observed, coexistence-evidence-no-native-tile | 22 |

Os 89 ok somam 23 + 22 + 22 + 22. Cada política tinha 24 coordenadas pedidas (96 no total).

| ID | Cenas | Coordenadas ok |
|---|---|---:|
| 84 (D01 e M03) | v2-84-virtual-list, -passive, -disabled, -empty, -loading, -loading-rows, -messages | 28/28 |
| 85 (M05) | v2-85-code-block, -plain, -diff, -long, -wrap, -empty, -copied | 28/28 |
| theme | oito `v2-theme-preset-*` | 32/32 |
| theme | v2-theme-standard-high-contrast | 1/4: só a CPU passou; a GPU falhou; Auto e Hybrid não rodaram |
| theme | v2-theme-sync-labs-high-contrast | 0/4, não executada |

Falhas registradas, sem relação com o renderizador:

- `v2-theme-standard-high-contrast`, GPU: o próprio coletor encerrou a janela com `memory-pressure` (memória livre da máquina abaixo de 1024 MiB por causa de outros processos); sem nota de adaptador. Auto e Hybrid desta cena não rodaram depois dessa falha.
- `v2-theme-sync-labs-high-contrast`: não rodou. O processo da matriz foi encerrado pelo ambiente de execução por falta de memória enquanto esperava memória livre para esta cena.

O agregador `summarize.py` revalidou as 90 coordenadas presentes (89 ok e 1 falha) contra revisão, executável e impressões das fontes, sem divergência.

Não é prova de consumo de energia, desempenho, troca de GPU em tempo de execução, outros backends (Vulkan), pixel nativo, scanout, acessibilidade do SO, tema claro, outros tamanhos, outras plataformas ou aprovação humana.

## Integridade local

- EXE release: 417622c49fbf081a64264930e14c300158c14a223ee0d200cad0418e35d60700
- Índice nativo revalidado (summarize.py): 7e841835e45df00944a89d41b047c855b0c104e23dd2462d76b001fb62aa612a
- Concatenação das 23 proveniências: bb051b86c7a7eae29feff23c0c51a1b1e5588f328c976ade7c80dc5004c4d967
- Log test_qualify: cfc8967effa190cd4b029eaa8920dd4eb0ab29579b065bd9e9f08fa7d68072ee
- Log do build: 74b61588d5c2c9fbf6bb1a159676ebcbd1aff6aad0c72e209693306b313bf639
