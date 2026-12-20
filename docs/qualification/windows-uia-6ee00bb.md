# Windows UI Automation - revisão 6ee00bb

Prova local de 20/12/2026 sobre o produto aprovado `6ee00bb3526c0be5467c5a6ddb65a898e59726a5`, Rune `a498c07e3aeb65e6c87ef7d656567aa9ada9ef72`. Build Windows `cargo build --locked -p sync_labs_ui_rune --example vitrine --features rune/tooling`, exit 0. Binário SHA-256 `BEA23E305621680C64855DA97C46206B7C4B162E6B6E17082E8B4C54FB7CEE37`.

A inspeção usou o cliente nativo Windows `System.Windows.Automation`, o provedor acessível efetivamente montado e o HWND do processo próprio, com validação de PID e binário. Os estados antes/depois vieram do provedor OS UI Automation, e as ações usaram os padrões UIA nativos. Cada janela de teste foi encerrada. Asserções dos JSONs brutos passaram em sete grupos, com oito ações reais.

| Cena | Resultado nativo observado |
|---|---|
| `v2-81-toggle-group` | Button Beta `TogglePattern` Off para On, foco, contador 2 para 3; Gamma desativado |
| `v2-82-input-otp` | Edit `ValuePattern.SetValue` 123456, campo completo, um callback, foco |
| `v2-86-button-group` | Button Centro `InvokePattern`, foco e estado da última ação center; gatilho dividido expõe `ExpandCollapsePattern` |
| `v2-87-input-group` | Edit valor 1.250 para vazio por `InvokePattern` de Limpar valor, foco e contador 0 para 1 |
| `v2-84-virtual-list` | List Registros fictícios, 10.000 registros lógicos, 7 ListItem montados; Invoke Registro 00003 seleciona/foca e registra uma ação do host |
| `v2-14-date-picker` | DataGrid 6 x 7 com GridItem e SelectionItem; Select 3 February 2024 atualiza 03/02/2024, fecha calendário e restaura foco |
| `v2-69-confirm-destructive` | Window modal com Cancelar focado; Cancel Invoke fecha, preserva item e callback 0, foco no gatilho; Confirm Invoke fecha, estado fictício confirmado, callback 1, foco Restaurar |

O handle relatado pelo processo na cena modal correspondia inicialmente a um Pane filho, sem descendentes UIA. A consulta limitada aos filhos da raiz desktop pelo PID do processo de teste identificou uma única Window com 13 descendentes. A inspeção e as ações tiveram sucesso nessa janela; não houve alteração da biblioteca. Os JSONs e scripts de prova ficam nos artefatos locais da tarefa.

A prova cobre cenas representativas, não todas as variantes ou todos os controles Windows. Não foram medidos autofill/IME do SO, navegação UIA fora da janela virtual montada, entrada física, leitores de tela específicos nem conformidade WCAG. Outras plataformas e revisões exigem suas próprias provas. Não há promoção automática de catálogo ou publicação.
