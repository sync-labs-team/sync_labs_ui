# Windows — janela nativa de VirtualList, MessageScroller e presets de aparência

Revisão de código [88219f825d5bae08131cac1d67bf3016b7aa637f](https://github.com/sync-labs-team/sync_labs_ui/commit/88219f825d5bae08131cac1d67bf3016b7aa637f). Rune: `cb90d9e3a243fa0f8fe30c0d2792fa10e3351c73`. Escopo: só a matriz nativa das quatro políticas para D01 VirtualList (ID 84), M03 MessageScroller (sem ID próprio; ancoragem integrada ao ID 84, cena `v2-84-virtual-list-messages`) e os presets de aparência da linha `theme`. Não altera a maturidade do catálogo nem promove aprovação global.

## Execução

Executável release construído com `cargo build --release --locked --offline -j 1 -p sync_labs_ui_rune --example vitrine --features rune/tooling`, SHA-256 `4df205ca6fc3095fee79b53ef18149329e8e1fa1dd6ae8f481123e273ed62a89`. O teste do coletor (`test_qualify.py`) passou 13/13 antes da matriz. Uma chamada de `qualify.py` por cena, `--state <cena> --mode cpu --mode gpu --mode auto --mode hybrid --theme dark --native`, tamanho padrão 1280×800, sem `--capture-owned`. As 17 proveniências registram a mesma revisão, o mesmo executável, as mesmas impressões das fontes, Windows 11 (10.0.26300) e nenhuma variável de ambiente de sobreposição presente.

Adaptador informado pelo Rune nas notas do log nativo: **Intel(R) UHD Graphics** em todas as 51 execuções GPU, Auto e Hybrid. O coletor não informa driver nem backend. Fora do coletor, o WMI do Windows listou o driver Intel `32.0.101.7088` e uma segunda placa, NVIDIA GeForce RTX 3070 Laptop GPU (driver `32.0.16.2147`), que não foi a escolhida pelo wgpu e não foi exercitada.

## Resultado

17 cenas × 4 políticas, tema escuro: 68 janelas próprias, todas com exit 0, PID do processo ligado ao registro e marcadores de apresentação, mais 17 capturas headless normais e 17 composições Hybrid headless, todas com PNG e árvore válidos. O agregador `summarize.py` revalidou as 68 coordenadas contra revisão, executável e impressões das fontes, sem divergência.

| Política pedida | Observação | Coordenadas |
|---|---|---:|
| CPU | cpu-observed | 17/17 |
| GPU | gpu-observed | 17/17 |
| Auto | transition-observed | 17/17 |
| Hybrid | gpu-observed, coexistence-evidence-no-native-tile | 17/17 |

| ID | Cenas | Coordenadas |
|---|---|---:|
| 84 (D01) | v2-84-virtual-list, -passive, -disabled, -empty, -loading, -loading-rows | 24/24 |
| 84 (M03) | v2-84-virtual-list-messages | 4/4 |
| theme | v2-theme-preset-default, -dimmed, -dimmed-high-contrast, -high-contrast, -protan-deutan, -protan-deutan-high-contrast, -tritan, -tritan-high-contrast; v2-theme-standard-high-contrast; v2-theme-sync-labs-high-contrast | 40/40 |

As cenas `theme` são as dez acrescentadas ao catálogo com os presets de aparência (835e9d5). As demais variantes `v2-theme*` (destaques, ícones, forma, tipo, movimento, paleta) não foram reexecutadas aqui.

Hybrid demonstra bytes CPU iniciais e atualizados exatos, imagem semântica headless e caminho wgpu observado; não demonstra tile nativo, atualização semântica do SO, upload fence nem rasterização CPU do componente.

Não é prova de pixel nativo, scanout, acessibilidade do SO, replay nativo, desempenho, tema claro, outros tamanhos, a GPU NVIDIA, outras plataformas ou aprovação humana. O checker não foi reexecutado nesta revisão.

## Integridade local

SHA-256 dos artefatos preservados localmente (brutos não publicados):

- EXE release: 4df205ca6fc3095fee79b53ef18149329e8e1fa1dd6ae8f481123e273ed62a89
- Índice nativo revalidado (summarize.py): 1352e331fbdc9c6378eaf90f12a767eb0f01bd63875ce64da942960df37c46f4
- Concatenação das 17 proveniências: 933e9f6d678209787e459e82a1dcef9602c3317e65907e62de44a80ac0ff62fe
- Log test_qualify: 17984bcdd36a72d37c23ba67171acc09fe53182823c92df595c8e9fc604b4d09
- Log do build: 5a0dd044b42ac643adfbf3c64caa5173a503e44f997d3d32c8855a843661b119

D01 e M03 continuam parciais: acessibilidade do SO, replay nativo, outras plataformas e aprovação visual humana seguem pendentes. O M05 (CodeBlock) não está nesta revisão e fica fora.
