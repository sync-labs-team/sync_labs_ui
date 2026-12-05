# Linux — prova hospedada, revisão 2a95aeb

[Execução GitHub Actions 47578129065](https://github.com/sync-labs-team/sync_labs_ui/actions/runs/47578129065), manual, concluída com sucesso em 05/12/2026, no commit 2a95aeb745af70289269a8da7716c876942adeb6, Rune cb90d9e3a243fa0f8fe30c0d2792fa10e3351c73. O artefato ui-check-linux-software-vulkan inclui logs, capturas, árvores e prova representativa de janela. A retenção do artefato é de 14 dias.

Ambiente: Ubuntu 24.04 hospedado, Rust 1.100.1, Xvfb, Vulkan Mesa lavapipe/llvmpipe (LLVM 20.1.2), dispositivo Vulkan do tipo CPU. O caminho wgpu observado NÃO comprova aceleração por GPU física.

| Gate | Resultado |
|---|---|
| cargo xtask ci --parte puro | PASS: formatação, lint, testes (xtask 56 unitários nessa execução) e alvo WASM dos crates puros |
| cargo xtask ci --parte rune | PASS: lint/testes Rune e facade (444 unitários Rune passaram, um ignorado; integração e doctests também passaram) |
| cargo xtask ci --parte check | PASS: dois self-tests (vitrine e defeitos plantados), 129 cenas / 399 capturas, zero bloqueantes |
| Janela representativa em Xvfb | PASS: quatro coordenadas de backend da cena v2-01-button, dark, 1280×800 |

O relatório do checker tem SHA-256 79805b51acc7f54d07880f3fa4362280a8a988664b8c84daac7e82133580adc3. Zero indeterminados bloqueantes; 49 avisos, 14 aplicações de exceção. As 5.887 observações não bloqueantes incluem 5.807 indeterminadas e 80 falhas (35 movimento, 35 contraste, 10 foco visível); oito cenas com baixa cobertura. Não é uma aprovação WCAG nem visual.

## Janela nativa representativa

Executável SHA-256 0b10d488979eb1b6eb5a7dd5b4be3ebd6d2346e719d081de215b2b3d35b4764c. Processos independentes, exit 0, marcadores de contexto e primeira apresentação, captura/árvore headless separadas.

| Política solicitada | Caminho observado e limite |
|---|---|
| CPU | cpu-observed: Cpu, primeira pintura e apresentação CPU |
| GPU | gpu-observed: Gpu, dispositivo wgpu, trabalho GPU e apresentação; adaptador software llvmpipe |
| Auto | cpu-observed-no-handover: CPU apresentada; dispositivo software preparado, handover diferido na janela observada de cinco segundos |
| Hybrid | gpu-observed + coexistence-evidence-no-native-tile: composição wgpu por software e superfície CPU com RGBA inicial/atualizada, 6.144 bytes cada; sem leitura de pixel/semântica da superfície na janela nativa |

A janela virtual não comprova GPU física, scanout, acessibilidade do SO, pixel nativo, todos os componentes/estados Linux ou aprovação humana. A matriz headless não substitui janela nativa. A qualificação publicada Windows mantém sua revisão e escopo próprios; não há promoção automática do catálogo candidate/pending.

## Histórico da validação

- [47575296158](https://github.com/sync-labs-team/sync_labs_ui/actions/runs/47575296158): falha de lock do registro no teste de aprovação. Corrigido em a54bc1d com propriedade RAII e regressão de descritor duplicado (RED/GREEN local).
- [47576011039](https://github.com/sync-labs-team/sync_labs_ui/actions/runs/47576011039): puro, Rune e checker passaram; a janela falhou por biblioteca XKB X11 ausente. Dependência do ambiente corrigida na revisão 2a95aeb. A execução final passou sem desabilitar testes nem suavizar critérios.
