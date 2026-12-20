# Linux local WSL2 - revisão 6ee00bb

Prova local de 20/12/2026 no produto aprovado `6ee00bb3526c0be5467c5a6ddb65a898e59726a5`, Rune `a498c07e3aeb65e6c87ef7d656567aa9ada9ef72`, Ubuntu 24.04 WSL2 (kernel 6.18.58.1), Rust 1.100.0, target isolado ext4, dependências offline/locked, `RUNE_SYSTEM_FONTS=off`, um job. `cargo test -p sync_labs_ui_rune --lib` 646 passaram, 0 falharam, 3 ignorados (649; testes 111,16 s). ELF de testes SHA-256 `53e3f73e48bb8470836aefdfb878b1b5c9fd6d186c75bbdda9d5f04bb4b99243`.

Build `cargo build --offline --locked -p sync_labs_ui_rune --example vitrine --features rune/tooling` exit 0, ELF SHA-256 `ad48bdbac9498ef972c60a52aa769711bc68a36678fc06c12d97d04206ae2f6c`. A qualificação `tools/qualification/qualify.py --native --id 01` usou Xvfb 1280 x 1024, janela dark 1280 x 800 e Vulkan Mesa llvmpipe por software, processos isolados. A primeira execução herdou `WAYLAND_DISPLAY` do WSLg: GPU/Hybrid passaram, CPU/Auto saíram com erro 1 (`Broken pipe`, conexão do display) após ready. Na repetição limitada, mesmo ELF, o ambiente da tarefa removeu `WAYLAND_DISPLAY` e `WAYLAND_SOCKET` e usou XDG/DBus isolados, sem alteração global ou de produto.

| Política solicitada | Resultado da repetição X11 |
|---|---|
| CPU | exit 0; cpu-observed, primeira apresentação CPU |
| GPU | exit 0; gpu-observed, adaptador llvmpipe |
| Auto | exit 0; cpu-observed-no-handover, dispositivo por software preparado, handover adiado no intervalo de cinco segundos |
| Hybrid | exit 0; gpu-observed, coexistence-evidence-no-native-tile; superfície CPU 6144 bytes inicial e atualizada |

Headless separado exit 0, PNG e árvore presentes; Hybrid também apresentou imagem semântica e bytes CPU headless. Não houve prova de pixel nativo da superfície Hybrid, GPU física ou transição Auto. A falha inicial de transporte fica registrada.

## AT-SPI do sistema

Na sessão Xvfb/DBus própria, a API nativa `org.a11y.atspi.Registry` expôs a raiz do processo de teste identificado pelo PID via D-Bus. `v2-81-toggle-group`, 12 nós acessíveis, Beta identificado por nome; `org.a11y.atspi.Action.DoAction(0)` retornou true e o estado do host observado mudou de Selecionados: 2 para Selecionados: 3. Os dados foram lidos diretamente do provedor AT-SPI, sem `--tree`. Uma primeira execução encontrou a raiz registrada mas o parser de GVariant ignorou o token `objectpath`; a correção do script de teste permitiu o resultado, sem mudar a biblioteca. PID próprio encerrado e sessão isolada finalizada. JSONs brutos e scripts ficam nos artefatos locais.

A sonda adicional D01 reutilizou o mesmo ELF: `v2-84-virtual-list`, 10.000 registros lógicos, 7 itens AT-SPI montados, papel nativo `list item` obtido de GetRole. Na sessão Xvfb sem gerenciador de janelas, o teste verificou `_NET_WM_PID` da janela X11 própria e atribuiu foco nessa janela isolada. `Action.DoAction(0)` no Registro 00003 mudou os estados Selected e Focused do provedor, e o host reportou `Selecionado r00003 · Ações locais: 1`. O primeiro ensaio sem foco de janela já confirmou seleção e callback, mas não o foco OS. O ensaio com o foco X11 explícito confirmou os dois, sem alteração da biblioteca ou da sessão do usuário. O ensaio permanece vinculado a esta revisão; o candidato final exige a própria prova.

Esta é uma prova delimitada de biblioteca Linux headless, quatro coordenadas representativas de janela X11 por software e uma ação AT-SPI real. Não equivale ao checker completo da revisão, todas as cenas Linux, hardware físico, Wayland nativo, todos os controles de acessibilidade do SO, macOS, iOS, Android nativo ou Web. Nenhuma promoção automática de maturidade ou publicação.
