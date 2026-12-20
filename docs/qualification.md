# Qualificação da biblioteca

## Registro de evidências publicado

- [Windows — revisão ad83f8f: resultados e limites](qualification/windows-ad83f8f.md).
- [Registro legível por máquina: 81 IDs, 105 estados, 420 coordenadas nativas](qualification/windows-ad83f8f.json).
- [Web no Android — revisão ad83f8f: quatro políticas em dispositivo físico, com limites](qualification/android-ad83f8f.md).
- [Linux — revisão 2a95aeb: checker e janela representativa sob Vulkan por software](qualification/linux-2a95aeb.md).
- [Linux — revisão 68590805: checker, DataTable e janela representativa](qualification/linux-68590805.md); [macOS — revisão 68590805: checker headless](qualification/macos-68590805.md).
- [Windows — revisão c8ed069: ToggleGroup e InputOtp, quatro políticas](qualification/windows-controls-c8ed069.md).
- [Windows — revisão d184295: comandos CPU e composição offscreen](qualification/windows-display-list-d184295.md).
- [Linux local WSL2 — revisão 62000574: gates puros e alvo WASM](qualification/linux-wsl-62000574.md).
- [Windows — revisão e0f54105: árvore virtual e carga controlada pelo app](qualification/windows-tree-e0f5410.md).
- [Windows — revisão fc32a85: mensagem, ações explícitas e quatro políticas](qualification/windows-message-fc32a85.md).
- [Windows — revisão 88219f8: janela nativa de VirtualList, MessageScroller e presets de aparência](qualification/windows-native-88219f8.md).
- [Windows — revisão 24758a0: janela nativa do CodeBlock e tema claro de VirtualList, MessageScroller e CodeBlock](qualification/windows-native-24758a0.md).
- [Windows — revisão b11977c: preferência de GPU pela API do Rune, padrão na Intel e alto desempenho na RTX 3070](qualification/windows-native-b11977c.md).
- [Windows — revisão d6ba5cd: janela nativa de ButtonGroup, InputGroup e OrgConnector, escuro e claro](qualification/windows-native-d6ba5cd.md).

## Evidência local de revisão

- [Windows UI Automation - revisão 6ee00bb: sete grupos, oito ações nativas e limites](qualification/windows-uia-6ee00bb.md).
- [Linux local WSL2 - revisão 6ee00bb: biblioteca, quatro políticas em X11 e AT-SPI](qualification/linux-wsl-6ee00bb.md).

O registro também referencia o checker headless, a regressão de capturas, as asserções selecionadas e as provas delimitadas em Web/macOS. Não altera automaticamente o estado de maturidade do catálogo.

O catálogo é um inventário de candidatos, não uma prova de runtime nem uma aprovação visual. A qualificação é feita por revisão exata, ID, cena/estado, tema, tamanho, plataforma e política de renderização. As cenas adicionais não duplicam a cena primária na contagem.

## Escopo de release decidido em 20/12/2026

Kayo selecionou literalmente "Windows e Linux qualificados; documentar macOS, Web e mobile como pendentes (recomendado)" para a release Git 2.1. A qualificação do candidato final deve usar sua revisão exata, com gates e provas representativas reais de Windows e Linux e consumo pelo app. macOS, Web e mobile continuam pendentes, sem alegar suporte qualificado nesta revisão. Os resultados históricos continuam vinculados a suas revisões. A decisão de escopo não é autorização de push, tag ou publicação.

## Provas independentes

| Prova | O que estabelece | O que não estabelece |
|---|---|---|
| Harness e testes unitários | Estado, semântica e ações do cenário testado | Acessibilidade do SO ou apresentação física |
| Checker de cenas | Pixels/árvore headless e regras medidas, inclusive achados e exceções | Renderizador nativo, replay integral ou aprovação visual |
| Janela real | Caminho observado pelo contexto Rune e marcadores de frame/presentação | Hardware físico quando o adaptador não é identificado, todos os estados ou paridade |
| Superfície CPU em composição híbrida | Bytes RGBA produzidos pela CPU, imagem semântica e caminho wgpu observado | GPU upload/scanout ou que o componente inteiro é rasterizado na CPU |
| Captura/AX do sistema operacional | O que o método suportado efetivamente leu da janela própria | Cobertura de outros SOs, pixels não capturados ou ações não executadas |

Use [o coletor local](../tools/qualification/README.md) para gerar a matriz e os artefatos. Não execute janelas de demonstração com dados reais. A captura de cliente no Windows é opcional e restrita ao HWND pertencente ao processo da prova; se o método retorna imagem uniforme, falha ou não é suportado, preserve essa limitação explicitamente. A árvore headless continua separada da árvore do SO.

`Auto` mostra o caminho realmente observado; a transição CPU→GPU não constitui `Hybrid`. Veja [renderização](rendering.md) para o contrato do adaptador. Mobile, Web e demais plataformas exigem suas próprias provas; não inferimos suporte de uma compilação ou medição Windows.

### Indicador de foco com proprietário visual explícito

Quando o controle semântico e seu indicador visual forem elementos distintos, a configuração `ui_check.toml` pode declarar uma relação exata (sem glob):

```toml
[[focus_indicator]]
scene = "form-scene"
focused_key = "name-input"
owner_key = "name-field"
```

O proprietário precisa ser um grupo não focável, pai direto do textbox/combobox ou filho direto do slider, com identidade e retângulo estáveis nas duas árvores, e geometria contida na relação declarada. A captura normal deve ter o controle ainda sem foco. A regra mede a mesma banda de 4pt e o mesmo mínimo de 1% de pixels alterados no retângulo do proprietário; não elimina o controle, não altera a regra nem dispensa a captura. Relação declarada que não puder ser validada ou baseline insuficiente permanece indeterminada, nunca aprovada por declaração. Sem relação declarada, a regra mantém o retângulo do controle focado; duas capturas pixel a pixel idênticas do mesmo controle já focado não permitem provar ausência ou presença do indicador. A cena `kit` continua distinta das peças da biblioteca.
Nenhum coletor promove automaticamente estados do catálogo. A revisão independente identifica quais regras e interações foram realmente verificadas e quais campos permanecem não provados.

### Visibilidade no mesmo frame (opcional)

Em aplicativos compatíveis com o Rune fixado, `ui_check.toml` aceita a opção de nível raiz `visibility_trace = true` (padrão `false`). O checker pede `--trace` e `--trace-all` no mesmo processo e instante que o PNG e a árvore, sem alterar a renderização. Aplicativos antigos continuam no fluxo original; se a opção for explicitamente ativada e a captura ou o trace falhar, a visibilidade permanece desconhecida, sem fallback que aprove o resultado.

O arquivo `*.visibility.json` registra associações verificadas por identidade, papel, geometria, opacidade e parentesco, além dos hashes dos três arquivos de entrada. O cache exige os mesmos hashes e revalida a associação. Geometria de área zero é contabilizada explicitamente como não aplicável à amostra de contraste/overflow, distinguindo retângulos originalmente vazios dos efetivamente recortados. Uma área ainda visível além da viewport continua falhando com a tolerância vigente de 0,5pt. O contraste mede apenas a região verificada, com os mesmos limites e regras de fundo; trace ausente, malformado, ambíguo ou do frame errado gera observação indeterminada, não aprovação. O trace tem limite de 32 MiB por captura. Isso não prova oclusão por outras superfícies, acessibilidade do SO ou aprovação visual humana.

Prova delimitada do checker no Windows, sobre a base `be644d0`: 168 testes de core/CLI passaram e Clippy all-targets passou. A [fixture de clipping](../crates/sync_labs_ui_rune/examples/ui_check_clip_probe.rs) associou 7/7 elementos em duas capturas e manteve três falhas de overflow real, mesmo com recorte parcial. Na cena `painel-paleta`, três capturas associaram 209/209 elementos cada, com 49 áreas visíveis nulas (43 recortes totais de retângulos originalmente não vazios). As seis imagens/árvores em modo legado e opt-in foram idênticas byte a byte, com hashes de entrada verificados nos cinco sidecars e caches. Os 17 achados de contraste dos elementos totalmente recortados e 46 observações indeterminadas da amostra de contraste/overflow deixaram de ser achados; continuou uma observação de foco indeterminada. Relatório opt-in SHA-256 `6f70b254f0df3b77a9b7afb2708d1a279595dfee2e2fd74b0ef6ff5e6adc2ccb`. Prova da amostra, não redução global: a matriz geral ainda não foi executada com essa opção. Nenhum limiar ou exceção de qualidade foi alterado.

A automação manual [Linux](../.github/workflows/ui-check-linux.yml) aceita a entrada booleana `visibility_trace` (desligada por padrão). Quando ativada, executa também a matriz headless completa com configuração temporária, preservando os gates e o artefato legado e publicando o artefato separado `ui-check-linux-visibility-trace`. A execução exige mesma revisão e dimensão da matriz, hashes das entradas e ausência de sidecars com erro; associações individuais desconhecidas continuam explícitas. O arquivo `comparison.json` registra a igualdade ou diferença dos pares PNG/árvore. Usa o mesmo runner Ubuntu/Xvfb/Vulkan por software; não constitui qualificação Windows, apresentação física, acessibilidade do SO ou aprovação visual. As contagens e diferenças ainda exigem inspeção das duas provas da revisão executada.

### Foco composto com descendente ativo

Um item clicável de árvore ou lista selecionável pode receber navegação pelo contêiner, sem ser individualmente focável. A regra observacional `unfocusable-control` distingue a relação de foco composto quando há papéis compatíveis, chaves únicas, proprietário focável e não inerte, referência de descendente ativo montado e correspondência de identidade, geometria e descendência nas árvores de elementos e acessibilidade. Uma captura estática não prova o caminho de teclado: esses achados permanecem registrados como indeterminados, não como aprovação. Controles independentes, relações ausentes, ambíguas ou inválidas continuam sujeitos à falha existente. O contrato não altera a antiga exclusão dos papéis `list-box-option` nem declara acessibilidade do sistema operacional.

Na reavaliação das 55 capturas originais (PNG e árvore) da [prova D04 em e0f54105](qualification/windows-tree-e0f5410.md), os 130 achados de foco composto conservaram suas identidades, passando de falha para indeterminado. Nenhum outro achado mudou (incluindo os dez de viewport); os pixels e árvores de entrada não foram alterados. Foram aprovados 109 testes do checker e Clippy com -D warnings, com casos negativos de referência ausente, inválida, externa, duplicada ou proprietário não focável/inerte. A prova reavalia capturas existentes, não executa uma nova matriz nativa nem demonstra navegação de teclado.
