# Sync Labs UI 2.1.0 — notas do candidato

Candidato local para distribuição por Git em versão 2.1.0. O consumo utiliza SHA completo, Rune fixado e os patches descritos no README. A fachada segue com publish=false. Os gates Windows e Linux do candidato integrado estão pendentes até as provas da revisão final.

## Entregas no escopo aprovado

- Controles e composição: ToggleGroup independente, InputOtp, ButtonGroup (incluindo ação dividida), InputGroup com slots, TransferList; Menubar hierárquico, Popover arbitrário e receita SpeedDial. InputOtp tem hint de código de uso único, teclado/paste e SetValue qualificados em provas delimitadas; entrega de autofill e IME pelo SO ainda exigem prova específica.
- Dados e navegação: VirtualList com seleção/passivo e estados vazios/loading; DataTable com virtualização de linhas, filtro/edição pelo host e janela bidimensional opt-in, fallback explícito quando fixação/edição/decoração exige linha; Combobox agrupado/multi e Tree com edição/reordenação por identidade e lazy.
- Calendário: DateTime, intervalos de data/hora e agenda dia/semana/timeline por composição com dados do host.
- Conversações: anexos preview/remove/progress, MessageBubble/conversa, ancoragem append/prepend, Composer, CodeBlock virtual para texto grande, questionário e trace/timeline. CodeBlock acima de 1000 linhas usa janela virtual com seleção/cópia entre janelas e separadores em branco internos. Permanecem pendentes rolagem horizontal pelo teclado em blocos de até 1000 linhas sem quebra, Ctrl+C real com linhas finais em branco, anúncio do live region e outras provas de acessibilidade nativa. Sem operações de backend ou inferência de dados.
- Layout e mídia: SplitPane, AspectRatio, galeria responsiva (ImageList), carrossel e masonry. O ImageList cobre a galeria, sem seleção/lightbox/loading próprios; RTL usa composição pelas primitivas disponíveis.
- Gráficos: pie sólido, gauge, scatter, radar, Sankey e radial line/bar; volume explícito por ID no InteractiveSeriesChart linha/área, candles mantêm seu dataset e valores; zero/missing/invalid distintos.
- Fundação: composição de tokens, foco, Surface/FitGrid/rolagem e hints; OrgConnector decorativo com limites finitos e estado explícito do host.
- Qualidade: correções de geometria/pan/zoom/connector, autosave, teclas/IME de NumberField e MaskedField, identidade estável de células/cartões/observações, semântica de DatePicker/TimePicker/Tags/Confirm, checker parcial/resumed e provas de cenas nativas.

35 entradas de componentes/receitas foram entregues no escopo funcional portátil definido localmente. As aprovações visuais por lote foram concluídas em 20/12/2026, e os gates de integração são registrados conforme o tracker. O catálogo gerado contém 101 entradas (tema e 100 componentes candidatos), com status próprios de runtime/approval. P01 registra qualificação de plataforma separada.

## Limites e compatibilidade

- Estado, callbacks, valores e identificadores pertencem ao aplicativo. APIs da fachada conservam o consumo Git com revisão completa. DataTable 2D não agrega edição inline/pin/decoração custom à janela horizontal; mantém fallback existente. Especializações externas e inferências de mercado permanecem fora do escopo.
- Adiadas explicitamente pelo Kayo: D05 agrupamento/agregação especializada, D06 servidor/pivot/fórmula/IA/export, M08 IA especializada, G07 mapas, P02 utilidades específicas de DOM.
- Escopo de plataforma da primeira release: Windows e Linux, com provas vinculadas ao SHA e ambiente, sem generalizar para todas as cenas, hardware, leitores de tela ou WCAG. macOS, Web e mobile pendentes de qualificação específica.
- Publicação no registry da fachada adiada até resolver o upstream real Rune e os patches. Nenhuma versão do registry será modificada por este candidato.

Referências: docs/component-backlog.tsv, docs/roadmap-components.md, docs/qualification.md, docs/release-preparation.md e README. Manifesto de evidência externo registrará SHA e gates finais depois do commit.
