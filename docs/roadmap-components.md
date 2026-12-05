# Roadmap de componentes

O recorte abaixo registra a comparação funcional com catálogos públicos em 05/12/2026, tendo como base a revisão 2a95aeb745af70289269a8da7716c876942adeb6 e seu catálogo de 81 IDs. Não é uma promessa de paridade de API, cópia visual ou implementação de produtos comerciais. Os componentes atuais mantêm seus estados de maturidade e provas próprias; consulte [qualificação](qualification.md).

## Inventário e critérios

- [Referência funcional em TSV](component-reference.tsv): 150 entradas/famílias documentadas no recorte (59 Material UI core, 2 Lab, 22 MUI X, 66 shadcn/ui e 1 família separada AI Elements). O recorte não conta variantes de todas as APIs ou edições comerciais.
- [Backlog deduplicado em TSV](component-backlog.tsv): 40 famílias ou decisões, incluindo composição já possível, melhorias, novas peças, arquitetura e exclusões fundamentadas. Não são 40 componentes novos. Cada linha tem referências, equivalentes atuais, estratégia e aceite observável.

E = equivalente funcional básico; P = parcial; F = lacuna; C = composição com primitivas existentes; N = específico de plataforma/não aplicável à API portátil; X = especialização ou produto, dependente de uso concreto. Combinações registram a nuance. A coluna gap_id liga a entrada à decisão deduplicada (ou baseline existente). A coluna de IDs aponta para [o catálogo da biblioteca](../components.json) na revisão de referência; uma lacuna planejada não está entregue até implementar e verificar sua prova.

## Ondas de evolução

| Onda | Famílias | Escopo |
|---|---|---|
| Controles e navegação | C01–C05, N01–N02 | Toggles independentes, código em slots, grupos/adornos via composição, menus, transferência |
| Dados | D01–D06 | Listas/tabelas virtualizadas, filtro/edição host, árvore, combobox; especializações só por demanda |
| Calendário | T01–T03 | Data/hora, intervalos, agenda dia/semana; eventos preparados pelo app |
| Conversação e IA | M01–M08 | Anexos, mensagens, scroll, composer, código, questionário, traces neutros; sem backend de IA |
| Layout e mídia | L01–L06 | Split-pane, proporção, galeria, carrossel, masonry, direção RTL |
| Gráficos | G01–G07 | Verificar equivalentes e estender apenas necessidades reais; dados preparados pelo app |
| Arquitetura e plataforma | P01–P03 | Validação por plataforma, composição pública, não duplicar ferramentas específicas de DOM |

Cada nova peça deve ter estado e callbacks pertencentes ao app, sem dependência em operações de domínio; nome, papel, valor/estado e teclado/foco adequados; exemplo de API, testes, cena própria e checker; revisão independente. Novas entradas são candidatas até evidência específica. Onde a composição pública atende, documentar o exemplo é preferível a adicionar uma peça duplicada. Onde o produto de referência é especializado ou comercial, avaliar a real necessidade genérica, sem copiar implementação, identidade visual ou prometer recursos que não foram testados.

## Referências oficiais

- [Material UI — componentes](https://mui.com/components/)
- [MUI X — visão geral](https://mui.com/x/introduction/), [Data Grid](https://mui.com/x/react-data-grid/), [data e hora](https://mui.com/x/react-date-pickers/), [gráficos](https://mui.com/x/react-charts/) e [Scheduler](https://mui.com/x/react-scheduler/). MUI X é separado de Material UI core; recursos Community, Pro, Premium e previews não são requisitos equivalentes.
- [shadcn/ui — componentes](https://ui.shadcn.com/docs/components). AI Elements é uma família separada, não uma promessa de paridade com todos os seus recursos.

Este registro é um mapa técnico de escopo, não um relatório de conclusão nem um substituto para a qualificação revisada.
