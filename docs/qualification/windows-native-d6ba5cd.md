# Windows — janela nativa de ButtonGroup, InputGroup e OrgConnector

Revisão de código `d6ba5cda9f5002b1ad2c941fb4fe1476a900defc`. Escopo: só a matriz nativa das quatro políticas para C03 ButtonGroup (ID 86), C04 InputGroup (ID 87) e O01 OrgConnector (ID 88), nos temas escuro e claro. Não altera a maturidade do catálogo nem promove aprovação global.

## Execução

Executável release construído com `cargo build --release --locked --offline -j 1 -p sync_labs_ui_rune --example vitrine --features rune/tooling` (12m49s, pelo `sync_gate`), SHA-256 `2e0318ee51e9e4ad3c4d4de4ece3d52fa42a5519afce5c993850781b48d9a9e7`. O teste do coletor (`test_qualify.py`) saiu 0 antes de cada matriz. Uma chamada de `qualify.py` por cena, `--state <cena> --mode cpu --mode gpu --mode auto --mode hybrid --theme <tema> --native`, tamanho padrão 1280×800, sem `--capture-owned`. Sem `WGPU_POWER_PREF`, `WGPU_ADAPTER_NAME` nem `SYNC_UI_QUALIFICATION_GPU`: as 26 proveniências registram a mesma revisão, o mesmo executável, Windows 11 (10.0.26300) e nenhuma variável de sobreposição presente.

Adaptador informado pelo Rune: **Intel(R) UHD Graphics** (Dx12, IntegratedGpu), motivo "the GPU driving the primary display", em todas as 39 execuções GPU, Auto e Hybrid de cada tema (78 no total). A NVIDIA não foi exercitada.

## Resultado

13 cenas × 4 políticas × 2 temas = 104 coordenadas, contadas pelos brutos (`native_observation` em cada jsonl, exit 0 por cena, nenhum `failed` nem `stopped`), sem repetição e sem falha: **104/104**. O `summarize.py` revalidou 52 coordenadas por tema contra revisão, executável e impressões das fontes, sem divergência.

| Política pedida | Observação | Escuro | Claro |
|---|---|---:|---:|
| CPU | cpu-observed | 13/13 | 13/13 |
| GPU | gpu-observed | 13/13 | 13/13 |
| Auto | transition-observed | 13/13 | 13/13 |
| Hybrid | gpu-observed | 13/13 | 13/13 |

| ID | Cenas | Coordenadas (2 temas) |
|---|---|---:|
| 86 (C03) | v2-86-button-group, -disabled, -split, -vertical | 32/32 |
| 87 (C04) | v2-87-input-group, -disabled, -error, -error-disabled, -error-pending, -multiline, -pending | 56/56 |
| 88 (O01) | v2-88-org-connector, v2-88-org-connector-working | 16/16 |

Não é prova de pixel nativo, scanout, acessibilidade do SO, replay nativo, desempenho, outros tamanhos, a GPU NVIDIA, outras plataformas ou aprovação humana. O checker não foi reexecutado.

## Integridade local

SHA-256 dos artefatos preservados localmente (brutos não publicados):

- EXE release: 2e0318ee51e9e4ad3c4d4de4ece3d52fa42a5519afce5c993850781b48d9a9e7
- Índice nativo escuro (summarize.py): f89dc0285f4c488809b9de9715426e69e195168d0880031f7652394019ae5fc4
- Índice nativo claro (summarize.py): 337e858f8fd53565d883f71ae5d6a38ae9cb62396f572213e507a84e95ab9852
- Concatenação das 13 proveniências, escuro: 154c5c739509a3f301076b2ce176b964d1a1003f3ae0d985cbeb21f8dd286cba
- Concatenação das 13 proveniências, claro: c1a8848c48b4cd28ae30ed5f87bc52505eb12bf9df9602e358f110ee2bc587a7
- Log test_qualify: 82b3aabbda989af968045c062c8194aba1a8df35d3b05a96aeca6b297d8958f0
- Log do build: ca15753dbd275cfd9b38c21c7d90323f9e9d203eb6bddf2c32a7299a65115b93
