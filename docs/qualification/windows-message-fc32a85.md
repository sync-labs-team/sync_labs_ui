# Windows — MessageBubble, conteúdo e ações do host

Revisão de código [fc32a8509b8424634d0930b8161837525bb7c14a](https://github.com/sync-labs-team/sync_labs_ui/commit/fc32a8509b8424634d0930b8161837525bb7c14a). Base 29871ec. O ID 83 amplia o catálogo para 84 entradas (tema + IDs 1–83), 118 estados. Todos os 83 registros anteriores do catálogo permanecem semanticamente idênticos. O catálogo foi regenerado com o gerador oficial e validado (stale RED, generate/check GREEN, catalog_cli 1/1 e coletor Python 26/26); não se promove prova ou aprovação global.

## Contrato e testes

MessageBubble recebe chave, autor, horário literal, estado de entrega e conteúdo Node arbitrário do host. MessageDelivery explicita Pending/Delivered/Failed; a biblioteca não envia, consulta relógio, interpreta IA, faz retry automático ou salva dados. O grupo não é uma ação/foco, o texto visível de metadados tem descrição semântica e o Node de ação opcional conserva seus próprios callbacks e estado desabilitado.

RED real E0432 por API ausente; GREEN 2/2 em Harness, [tests_message_bubble.rs](../../crates/sync_labs_ui_rune/src/tests_message_bubble.rs). Conteúdo Markdown/texto, estabilidade de identidade, horários/status visíveis e semânticos, geometria 360/1280, teclado/ponteiro/disabled e callback único. Gate padrão Rune/fachada: 617 testes passaram (473 unitários, 42 integração, 102 doctests), três ignorados, zero falhas. Clippy all-targets com -D warnings passou.

## Checker e replays headless

Três cenas: v2-83-message-bubble (pendente/entregue), v2-83-message-bubble-failed (falha e ação explícita), v2-83-message-bubble-disabled (falha e ação desabilitada). Checker publicado 29871ec, temas escuro/claro, 1280×800 e extensão diagnóstica 360×800 (única alteração de configuração). 15 capturas, zero bloqueantes, zero indeterminações bloqueantes, quatro avisos (três exceções de cenas fora do recorte e dependência local sem pin da aplicação verificado automaticamente), zero aplicações de exceção. Baixa cobertura na cena desabilitada e uma observação não bloqueante indeterminada de focus-visible por ausência de elemento focável; nenhuma falha observacional. Não é certificação de WCAG.

Inspeção das capturas mostrou mensagem completa dentro do recorte estreito, estado de erro textual e ação desabilitada distinguível; no Tab escuro com ação habilitada, uma borda de foco visível. A árvore headless apresenta Ana/Beto como grupos sem ações, horário/status na descrição, Markdown e texto preservados, botão com click/focus ou disabled sem ações. Não se afirma paridade de pixels de todas as cenas históricas.

Cinco replays estruturados reais no EXE do checker com dados ilustrativos:

| Cena / entrada | Resultado AX e contador do host |
|---|---|
| principal, Tab/Enter (1280 escuro) | Beto Entregue, 1 ação, botão focado |
| principal, tap por chave (360 claro) | Beto Entregue, 1 ação, botão focado |
| falha, Tab/Enter (1280 escuro) | Beto Entregue, 1 ação, botão focado |
| falha, tap por chave (360 claro) | Beto Entregue, 1 ação, botão focado |
| desabilitada, Tab/Enter/tap (1280 escuro) | Falha preservada, 0 ações, botão disabled sem ações |

Ana permanece Entregue em todas as provas. São replays headless, não ações nativas do SO.

## Janela nativa

Mesmo executável verificado, três cenas × quatro políticas solicitadas no tema escuro 1280×800: 12 coordenadas, todos exit 0 e capturas/árvores headless correlatas. CPU: 3 cpu-observed; GPU: 3 gpu-observed; Auto: 3 transition-observed; Hybrid: 3 gpu-observed com coexistence-evidence-no-native-tile. Hybrid demonstra bytes CPU iniciais/atualizados, imagem semântica headless e caminho wgpu observado; não demonstra tile nativo, atualização semântica do SO, upload fence ou rasterização CPU integral do componente.

Não é prova de pixel nativo, scanout, OS AX, hardware físico universal, outras plataformas, replay nativo completo, equivalência comercial ou aprovação humana.

## Integridade local

SHA-256 dos artefatos preservados localmente (brutos não publicados):

- EXE debug: 1c1473d4bc02aa9450dc456db48756803eeabbacde7fb81cb71c96a634b4c885
- Checker: b169010f6809cb68700dcb84367b4bfc9ecfe970e1c004856565bba22e39ff6f
- Relatório checker: a44061ec6d8c00821c8417ef047d967030b000cc840a74356ed9ab0fbc1b5199
- Proveniência native: ad971b2f12eb87967d77615f91df568483bbb222f9540d44ce5669b2f95e27bf
- Log testes padrão: 825fef51117235b9c80bfbd13b9898454a70e2a64c8682c947beaaea67748403
- Log Clippy: 7f73fc522cbf81fc1e392a1b925ff2d7ea6052c62cfcc476d58bb12e77191c45

M02 permanece parcial no backlog. M03 (lista e scroll ancorado), composição de anexos/composer e outras famílias ainda exigem provas próprias.
