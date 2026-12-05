# Evidência delimitada — Web no Android, revisão ad83f8f

Em 05/12/2026, uma aplicação de demonstração em Microsoft Edge para Android, executada em dispositivo físico, foi testada nas quatro políticas. A revisão efetivamente exercitada foi `ad83f8f0031bd7584200d4d7e4605c188d7bd58e` (Rune `cb90d9e3a243fa0f8fe30c0d2792fa10e3351c73`). Até `a54bc1d7759a279a15d284fd59cc42dd85ed97de`, as mudanças posteriores foram de testes, ferramentas, CI e documentação, sem alteração do runtime exercitado.

## Material e método

- Mesmos ativos WASM/bindgen das provas Web anteriores: 26 ativos originais byte a byte, dois HTML com inclusão do observador de diagnóstico e dois scripts de observação. Os 30 arquivos foram revalidados por tamanho e SHA-256; nenhuma alteração no WASM.
- SHA-256 do manifesto final: `7aa68dc8baa79a37cf74a6277f2477ffd719bc60e278ca079778580aa9f8ba59`. SHA-256 da telemetria bruta (39 registros): `4899b0c1c5ad4ed38f5fc86fbe1058942419a2a137d4cb50c52a945b3d0cae7a`. Os artefatos brutos permanecem locais; não estão publicados.
- Viewport 384×632 pontos CSS, DPR 2,8125, cinco pontos de toque reportados pelo navegador; canvas ativo de 1080×1778 pixels. A demonstração usou exclusivamente registros fictícios.
- Uma jornada por política: dois toques reais do sistema de entrada, automatizados via ADB na página própria, com eventos `isTrusted`, `pointerdown` tipo touch e `touchstart`. As ações semânticas `Next record` e `Save selection` levaram o estado de selecionado 1/salvo 0 para 2/0 e depois 2/1; oito toques no total. As duas rotas reversas temporárias e os servidores locais da prova foram encerrados.

## Resultado observado

| Política solicitada | Evidência no navegador | Jornada |
|---|---|---|
| CPU | Canvas CPU visível; canvas gráfico da aplicação invisível | 1/0 → 2/1 |
| GPU | Único canvas gráfico da aplicação visível | 1/0 → 2/1 |
| Automática | Canvas CPU visível nas amostras de 729 e 841 ms; canvas gráfico da aplicação visível aos 961 ms | 1/0 → 2/1 |
| Híbrida | Canvas gráfico visível, imagem CPU semântica e mudança do raster visível | 1/0 → 2/1 |

Não foram observados eventos de fallback nessas jornadas. Os tempos de Auto são amostras do observador, não uma medida precisa de latência, e a transição CPU→canvas gráfico não é composição híbrida. O modo Híbrido reutiliza a [prova Web delimitada](windows-ad83f8f.md) da superfície CPU: no Android, seu nome semântico mudou de acento à esquerda para acento à direita. Dois pixels interiores da captura própria, posições (150,600) e (320,600) no recorte, eram RGB (68,181,170)/(21,25,31) antes e se inverteram após a ação. Isso demonstra a mudança visual da superfície CPU, não valida cada byte RGBA do quadro móvel.

Uma revisão independente revalidou os 30 ativos, os 39 registros de telemetria, os quatro estados finais e os recortes da página própria; confirmou o resultado delimitado 4/4. As imagens e a telemetria não contêm dados de produção e não são publicadas.

## Limites

Esta é uma prova **Web em Android**, não um APK nativo. A observação de renderizador da biblioteca é `Unknown` na Web; a visibilidade do canvas não identifica GPU física, WebGPU versus WebGL ou o caminho de apresentação. Não comprova TalkBack, acessibilidade do sistema operacional, desempenho, paridade integral do catálogo, iOS nem suporte nativo Android. Nenhuma promoção automática de maturidade decorre desta prova.
