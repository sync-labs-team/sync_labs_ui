# CPUI como referência técnica

O [CPUI](https://github.com/DEEIX-AI/cpui) é uma referência de renderização de interfaces por CPU, sem criar
um contexto GPU. O renderer compõe em memória RAM, inclusive em imagens offscreen. A revisão avaliada em
05/12/2026 é `4d7b829cdd86bd160fb90dbfc1a1e30eeb2cf526`, sob Apache-2.0, com `NOTICE`.

## Decisão

O CPUI não será incorporado ao código, às dependências ou aos backends da `sync_labs_ui`. Rune permanece
a infraestrutura atual. Rune e CPUI serão referências externas de benchmarking contínuo para desenvolver
um motor próprio, com backends CPU e GPU. Aprendemos com as técnicas, sem copiar o código do CPUI.

## O que estudar

- Reuso de buffers e representação plana do layout.
- Preenchimento rápido de spans opacos e desenho por regiões alteradas, considerando a idade do buffer e
  o replay correto dos comandos na ordem de desenho.
- Cache de glifos e paralelismo adaptativo conforme o trabalho.

Rune também possui otimizações nessas áreas. O desempenho observado não permite atribuir a diferença a
uma técnica específica sem profiling. O renderer CPUI não substitui diretamente o caminho CPU nativo de
Rune. Na revisão avaliada, recursos como transformações gerais, opacidade de grupos, clipping arredondado de conteúdo composto e
gradientes têm lacunas de cobertura; Android e iOS permanecem experimentais, sem prova aqui em dispositivo real.

## Evidência comparativa (05/12/2026)

Na carga de interface com 900 atualizações e 864 barras, a CPU do processo, normalizada aos 16 processadores lógicos do host Windows, e a memória residente (working set) medianas
foram 0,74% / 24,14 MiB no CPUI e 4,10% / 45,20 MiB no Rune CPU.

Na prova isolada, uma thread desenhou 864 retângulos opacos em 1280 × 800, por desenho, com 900 desenhos por execução. No modo damage, o CPUI submete os hints fora do timer:

| Renderer | Full p50 (µs) | Damage p50 (µs) |
|---|---:|---:|
| Rune CPU | 1019,4 | 757,1 |
| CPUI | 143,0 | 112,3 |
| PoC própria em Rust puro | 103,6 | 51,7 |

O conjunto auditado reúne 30 execuções isoladas e 120 comparações RGB exatas. As APIs e os perfis de
compilação diferem. A PoC própria cobre somente retângulos inteiros opacos; os resultados não demonstram
superioridade geral de um motor, nem equivalência de FPS, latência ou suporte mobile.

## Referências na revisão avaliada

- [Design](https://github.com/DEEIX-AI/cpui/blob/4d7b829cdd86bd160fb90dbfc1a1e30eeb2cf526/docs/design.md)
- [Roadmap](https://github.com/DEEIX-AI/cpui/blob/4d7b829cdd86bd160fb90dbfc1a1e30eeb2cf526/docs/roadmap.md)
- [Renderer](https://github.com/DEEIX-AI/cpui/blob/4d7b829cdd86bd160fb90dbfc1a1e30eeb2cf526/crates/cpui-render/README.md)
- [Licença](https://github.com/DEEIX-AI/cpui/blob/4d7b829cdd86bd160fb90dbfc1a1e30eeb2cf526/LICENSE) e
  [NOTICE](https://github.com/DEEIX-AI/cpui/blob/4d7b829cdd86bd160fb90dbfc1a1e30eeb2cf526/NOTICE).
