# Windows — ToggleGroup e InputOtp

Revisão de código: [c8ed0697c9dba04675dea0bcad3f678ace3307dc](https://github.com/sync-labs-team/sync_labs_ui/commit/c8ed0697c9dba04675dea0bcad3f678ace3307dc). O catálogo atual contém 83 entradas (tema + 82 IDs) e 112 estados catalogados. A matriz histórica de 81 entradas de ad83f8f não é reescrita.

## Contratos e testes

| ID | Cenas | Prova de interação no Harness |
|---|---|---|
| 81 ToggleGroup | v2-81-toggle-group; v2-81-toggle-group-disabled | Seleção independente por chave, estado do host, clique, Space/Enter e desabilitado. |
| 82 InputOtp | v2-82-input-otp; v2-82-input-otp-error | Digitação ASCII limitada, colagem distribuída, callback único, navegação, apagamento, foco, limites, erro e desabilitado. |

Asserções em [tests_controls.rs](../../crates/sync_labs_ui_rune/src/tests_controls.rs): `toggle_group_independent_host_state_and_keyboard`, `input_otp_paste_and_focus_are_host_owned` e `input_otp_bounds_and_disabled_error_are_explicit`. São editores reais por slot, não um textbox único; não há autenticação, armazenamento, rede, autofill ou prova de IME.

Na revisão exata: 602 testes passaram (462 unitários Rune, 42 de integração e 98 doctests), 3 ignorados, zero falhas, em configuração padrão. Clippy all-targets de Rune e fachada passou com `-D warnings`. O coletor passou 26 testes Python. O catálogo conserva o último ID esperado em manifesto explícito e rejeita IDs ausentes/duplicados; as novas entradas continuam `candidate` com prova e aprovação global pendentes.

## Checker headless

Quatro cenas, temas claro/escuro, 1280×800 e extensão diagnóstica 360×800 (somente a largura adicional na configuração): 20 capturas, zero falhas bloqueantes, zero indeterminações bloqueantes e zero aplicações de exceção. Quatro avisos (três exceções anteriores não aplicáveis às cenas e dependência local sem verificação automática da revisão), mais aviso de baixa cobertura no estado desabilitado. Cinco observações não bloqueantes indeterminadas; nenhuma observação não bloqueante com falha. As 20 imagens e 20 árvores foram idênticas byte a byte às capturas de fd14cca antes da refatoração interna de callbacks. Não é certificação de contraste, WCAG ou aprovação humana.

O executável foi construído a partir da revisão indicada, com o checker local pinado por hash; o relatório não carimba a revisão automaticamente em dependências locais.

## Janela nativa Windows

Cada uma das quatro cenas executou em janela própria no tema escuro, total 16 coordenadas, todas com exit 0, captura e árvore headless separadas:

| Política | Observação real | Coordenadas |
|---|---|---:|
| CPU | cpu-observed | 4 |
| GPU | gpu-observed | 4 |
| Auto | transition-observed (CPU→GPU) | 4 |
| Hybrid | gpu-observed + coexistence-evidence-no-native-tile | 4 |

Adapter Intel UHD observado. Hybrid usa uma superfície CPU explícita com bytes RGBA inicial/atualizado distintos, imagem semântica headless e caminho de composição wgpu observado; não prova o tile nativo, o upload GPU nem a rasterização integral do controle pela CPU. Não houve prova de UIA do SO, pixels nativos, scanout, replay nativo completo ou equivalência de hardware. As demais plataformas e estados não foram qualificadas para esta revisão.

## Reexecução e integridade

Use [o coletor](../../tools/qualification/README.md) e [o checker](../qualification.md), com os IDs 81/82 e todos seus estados, sem dados reais. Os arquivos brutos foram retidos localmente, não publicados. SHA-256:

- Vitrine release (`rune/tooling`): `C3A249DD4FCA855DC626527B145F78F6C0BF2D20A9B75AA9D6F9E5FB0A36B196`.
- Vitrine debug do checker: `60DB7137C23136F98D5662F5CEA5FD334651D512AA2F8018D5392D6F20BFE564`.
- Checker local: `C4F8E5EE61ECB171B699345FB63DDC1CC360E1352560D0D17134FFC45487BDB6`.
- Relatório checker: `48DA6DEF340CED2905B4AB6C892132618984F7C38E5381CA2268156D5109960F`.
- Proveniência coletor: `8D0A6AC609216CC6177FE7F2FB6F7DC049EC05D54D26EBF43E3B599C34B39A56`.
- Log testes padrão: `53FAEDA305924508AA56D01C63D8BFD682FFC13301B97A87E89D2A72DC798B91`.
- Log Clippy: `E9A129F3683BCE443496716F2B78C5160218A5726101826B7EA7ECFC4A6EA78B`.

C01 e C02 permanecem parciais no backlog. Esta prova não promove automaticamente o catálogo nem substitui aceite visual humano.
