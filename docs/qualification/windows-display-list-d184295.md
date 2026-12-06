# Windows — comandos CPU e composição offscreen

Código: [d184295d0875eb8ce66663a8aa14db21848f3556](https://github.com/sync-labs-team/sync_labs_ui/commit/d184295d0875eb8ce66663a8aa14db21848f3556), incluindo core neutro e integração Rune. A revisão [e535a69](https://github.com/sync-labs-team/sync_labs_ui/commit/e535a69338b16076c3105ea6113768d91c59bff8) foi testada na configuração padrão; o único delta posterior de código foi uma alteração de lint (as_chunks) no exemplo offscreen, reexecutado na revisão d184295. Nenhuma mudança nos componentes existentes, cenas históricas ou maturidade do catálogo.

## Contrato e testes

O core aceita comandos de retângulo e pilha de recortes até 64, com fonte e destino straight-alpha RGBA8, composição source-over no espaço de canais sRGB codificados (não linear-light). A lista integral é validada antes da mutação; erro conserva comprimento e bytes anteriores. CpuPixelSurface.draw_commands publica no mesmo Pixels após sucesso, conservando identidade, geração no erro e compatibilidade com draw opaco. Não é um motor completo de UI: não contém texto, caminhos, transformações, efeitos ou damage tracking. Sem código/dependência CPUI.

- Core: 107 testes passaram (93 unitários, 11 integração e 3 doctests), incluindo seis de display_list, zero falhas/ignorados. Clippy all-targets passou.
- Rune/fachada padrão: 605 passaram (464 unitários Rune, 42 integração e 99 doctests), três ignorados, zero falhas. Testes de publicação transacional, geração/identidade, bytes opacos legados e semântica da imagem (foco/ações ausentes, chave/descrição/dimensão) passaram. Clippy all-targets de Rune/fachada com -D warnings passou após o delta do exemplo.
- Há RED real anterior por ausência de APIs no core e de draw_commands no consumidor, seguido de GREEN. A reexecução final acima cobre os testes da implementação, não um benchmark.

## Composição gráfica real, sem janela

Exemplo separado [cpu_surface_offscreen.rs](../../crates/sync_labs_ui_rune/examples/cpu_surface_offscreen.rs), executado com cargo run --release --features rune/tooling -p sync_labs_ui_rune --example cpu_surface_offscreen --locked --offline -j1 -- <new_dir>, em Windows, pelo renderizador wgpu offscreen com adaptador observado Intel UHD integrado/Dx12.

A saída 12×8 em RGBA8 foi comparada pixel a pixel com uma referência coordenada independente: 96 pixels em cada um dos três quadros (inicial, atualizado e lista inválida). Cada quadro contém 87 pixels azuis, oito [128,0,127,255] e um verde opaco. A área recortada mudou de posição, o conteúdo anterior desapareceu, e a tentativa inválida manteve o quadro atualizado idêntico. PNG/RGBA/árvore foram idênticos byte a byte à execução anterior a7e2e2f (nove arquivos). A árvore semântica headless manteve chave surface, papel image, retângulo [2,1,8,6], nome Initial preview → Updated preview e nenhuma ação.

Não é prova de janela nativa, scanout, acessibilidade do SO, sincronização de upload, paridade com GPU linear-light, desempenho ou qualificação de hardware/plataforma. A composição offscreen demonstrada não implica que componentes inteiros sejam rasterizados pela CPU. Os quatro modos, plataformas e histórico de componentes mantêm registros independentes.

## Integridade dos artefatos locais

SHA-256, arquivos brutos preservados localmente sem publicação:

- EXE final: dc9114c9bd8e3b8d28936c62d5813d122b4ebbc0d255381a70eb72ea7e5a04e1
- Log offscreen final: 4e1a86799e3a07985087026daf532c41209ec7d83785c9d025a10b5f309d2a39
- Log testes Rune/fachada: 78ccba5e3cd4e84142b8fc5ece526999a223e279a9364ebceab75b22a10b9c6a
- Log Clippy Rune/fachada: aad7b3000930fdad5d42202fee7628e86548729edda91e8f4ac243c2ef0acae1
- Log testes core: e7332a1fe6601d380ffaf32909daa1d00b6f2b9303d0b2718999b7f81c92385c
- Log Clippy core: a880ae403d348ce757441eddec9a6bcb384eb78049df644717171c211b694050
- RGBA inicial: 00575f257427617f95305ede88e116609f891e26f581e1667837ae342aad5e89
- RGBA atualizado e inválido: e6434bffe5d43a2c3286e53d422ad0a606c21e46a7c664ac99e5b472bb34f042
- PNG inicial: a89a2c8f15ef35ff710e0c57a0bcfb9d27bbffe43941f20ae1299a2c19e170bb
- PNG atualizado e inválido: aac0528ac189275fc88d03aa9376e7337cb6595f8980a54812a9f4cc0dc97488
- Árvore inicial: 0269fb2d468361726638333c8fffbcea7e13f9f52eceb788223a5bb06c53ddbb
- Árvore atualizada e inválida: b06a2c41936bd06cc9f020f8343e73a54143668fe38183586fa2c821dff3c65e

P01 permanece parcial; próximas revisões de plataformas, componentes e adaptadores exigem provas próprias.
