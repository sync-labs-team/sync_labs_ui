# Qualificação da biblioteca

## Registro de evidências publicado

- [Windows — revisão ad83f8f: resultados e limites](qualification/windows-ad83f8f.md).
- [Registro legível por máquina: 81 IDs, 105 estados, 420 coordenadas nativas](qualification/windows-ad83f8f.json).
- [Web no Android — revisão ad83f8f: quatro políticas em dispositivo físico, com limites](qualification/android-ad83f8f.md).
- [Linux — revisão 2a95aeb: checker e janela representativa sob Vulkan por software](qualification/linux-2a95aeb.md).
- [Linux — revisão 68590805: checker, DataTable e janela representativa](qualification/linux-68590805.md); [macOS — revisão 68590805: checker headless](qualification/macos-68590805.md).
- [Windows — revisão c8ed069: ToggleGroup e InputOtp, quatro políticas](qualification/windows-controls-c8ed069.md).

O registro também referencia o checker headless, a regressão de capturas, as asserções selecionadas e as provas delimitadas em Web/macOS. Não altera automaticamente o estado de maturidade do catálogo.

O catálogo é um inventário de candidatos, não uma prova de runtime nem uma aprovação visual. A qualificação é feita por revisão exata, ID, cena/estado, tema, tamanho, plataforma e política de renderização. As cenas adicionais não duplicam a cena primária na contagem.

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
