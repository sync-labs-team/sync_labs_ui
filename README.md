<div align="center">

# sync_labs_ui

**Tecnologia de interface para aplicações Rust, feita para pessoas e agentes de IA.**

Construa interfaces próprias com uma base comum de design, comportamento e qualidade verificável.

<img src="https://img.shields.io/badge/Rust-1.89%2B-000000?style=flat&logo=rust&logoColor=white" alt="Rust declarado: 1.89 ou superior" />
<a href="#licença"><img src="https://img.shields.io/badge/licença-MIT%20OR%20Apache--2.0-blue?style=flat" alt="Licença MIT ou Apache-2.0" /></a>
<img src="https://img.shields.io/badge/motor%20atual-Rune-4493F8?style=flat" alt="Motor atual: Rune" />
<img src="https://img.shields.io/badge/estado-em%20desenvolvimento-E84524?style=flat" alt="Em desenvolvimento" />

**[Início rápido](#início-rápido) · [Catálogo](components.json) · [Guia para IA](llms.txt) · [Arquitetura](#arquitetura-da-biblioteca) · [Documentação](#documentação)**

</div>

## Filosofia e princípios

> Como seria uma biblioteca de interfaces criada sob a exigência de excelência de Steve Jobs, combinando simplicidade, precisão, beleza, desempenho, liberdade criativa e uma experiência de usuário excepcional?

### Os seis pilares da sync_labs_ui

| Pilar | Filosofia |
|---|---|
| Simplicidade | Tornar intuitivo aquilo que é complexo. |
| Excelência visual | Cada detalhe deve ter propósito. |
| Experiência | Cada interação deve ser natural, precisa e agradável. |
| Liberdade | Oferecer tecnologia sem impor composições prontas. |
| Desempenho | Interfaces fluidas, responsivas e confiáveis. |
| Qualidade verificável | Toda interface deve se provar com critérios objetivos e validação independente. |

A ambição não é simplesmente criar uma biblioteca de componentes bonitos. É criar uma tecnologia que permita construir interfaces extraordinárias.

### Desenvolvida com IA, preparada para IA

A inteligência artificial faz parte de todo o ciclo de vida da biblioteca: da concepção e implementação à revisão, aos testes, à documentação e à evolução contínua.

Uma vez desenvolvidos, os componentes devem ser igualmente compreensíveis e utilizáveis por pessoas e agentes de IA. APIs consistentes, semântica explícita, documentação clara e exemplos verificáveis permitem que agentes descubram, combinem e personalizem componentes para construir interfaces próprias, com previsibilidade e autonomia.

A IA deve potencializar tanto quem desenvolve quanto quem utiliza os sistemas. A tecnologia deve facilitar experiências inteligentes, sem tornar a IA uma dependência obrigatória de cada componente e sem abrir mão de acessibilidade, desempenho, segurança ou controle humano.

## Arquitetura da biblioteca

```text
Aplicações
                  │
             sync_labs_ui
  Design System · Primitivas · Componentes opcionais
                  │
          Motor único de interface
     Layout · Eventos · Acessibilidade
        Hoje: Rune → Futuro: Sync Labs
                  │
  Comandos gráficos próprios (arquitetura-alvo)
                  │
       ┌──────────┴──────────┐
       │                     │
  Backend CPU           Backend GPU
  CPU + RAM             GPU + VRAM/RAM
  Hoje: Rune CPU        Hoje: Rune / wgpu
  Futuro: Sync Labs     Futuro: Sync Labs
       └──────────┬──────────┘
                  │
         Adaptadores de plataforma
         ├─ Desktop — Windows, Linux, macOS
         ├─ Web — navegadores
         └─ Mobile — Android, iOS
```

| Política de renderização | Processamento | Memória predominante |
|---|---|---|
| CPU | CPU | RAM |
| GPU | GPU | VRAM + RAM |
| Híbrida | CPU + GPU | RAM + VRAM |
| Automática | Escolha da biblioteca | Conforme o backend ativo |

A aplicação escolhe a política ou delega a decisão à biblioteca, conforme as capacidades da plataforma. Componentes prontos são opcionais: as aplicações podem criar composições próprias sobre a mesma tecnologia e base de design.

Os adaptadores tratam janela e superfície nativas, entrada e toque, densidade, IME, ciclo de vida e acessibilidade.

Rune é a infraestrutura atual; a arquitetura-alvo evolui para um único motor próprio, com dois backends e quatro políticas. Rune e CPUI permanecem referências técnicas contínuas; **CPUI não será incorporado como dependência ou backend**. A implementação das políticas e o suporte Desktop, Web e Mobile serão validados progressivamente, sem pressupor paridade entre plataformas.

## Por que sync_labs_ui?

A biblioteca que dá origem às interfaces dos aplicativos Sync Labs, escrita em Rust. Conteúdo em primeiro lugar,
edição no próprio lugar, salvamento automático quando cabe ao aplicativo, transições com molas e respeito
à preferência de movimento reduzido do sistema.

- **Base de design única:** cores, tipografia, espaçamento, formas e movimento como dados.
- **Liberdade de composição:** primitivas e componentes opcionais para interfaces com identidade própria.
- **Comportamento testável:** estado, regras e interações em Rust, com dados e callbacks pertencentes à aplicação.
- **Semântica acessível:** papéis, nomes, valores, estados e ações que pessoas e agentes podem compreender.
- **Qualidade verificável:** testes funcionais e um checker que mede a árvore semântica e os pixels de cenas reais.

**Estado atual:** candidato local `2.1.0` para distribuição por Git com SHA fixo. A fachada mantém
`publish = false`. As [notas do candidato](docs/release-2.1.0.md) descrevem as entregas, os limites e
os gates da versão.
O catálogo contém 101 entradas (tema e 100 componentes), com os estados de implementação candidata,
runtime e aprovação pendentes no catálogo. As aprovações visuais por lote e as provas de runtime são
registradas para suas revisões e seus ambientes de teste.


## Início rápido

Requisitos: toolchain Rust estável e adaptador gráfico. Para conhecer a biblioteca, clone o repositório e
renderize a vitrine:

```sh
git clone https://github.com/sync-labs-team/sync_labs_ui
cd sync_labs_ui
cargo run -p sync_labs_ui_rune --example vitrine -- --scene tema --size 900x700 --theme light --snap tema.png
```

Use `--theme dark` para o modo escuro. A imagem `tema.png` permite conferir o tema; consulte o catálogo para
escolher outras cenas.

## Como funciona hoje

| Crate | Responsabilidade |
|---|---|
| `sync_labs_ui` | Fachada importada pelas telas dos aplicativos. |
| `sync_labs_ui_tokens` | Cores, tipografia, espaçamento, raios, sombras e molas como dados; gera Rust, CSS e TypeScript. |
| `sync_labs_ui_core` | Comportamento dos componentes em Rust puro, sem dependência de UI e testável sem janela. |
| `sync_labs_ui_rune` | Casca que desenha os componentes sobre Rune. |
| `sync_labs_ui_check` | Regras determinísticas de verificação da interface. |
| `sync_labs_ui_check_cli` | CLI e servidor MCP para verificar cenas de um aplicativo. |
| `xtask` | Geração, vitrine local e ferramentas de manutenção. |

A arquitetura acima é a direção aprovada. Hoje a fachada encapsula Rune. O contrato em
[AGENTS.md](AGENTS.md) permite dois modos combináveis: telas portáveis pela fachada e composições próprias
explicitamente acopladas à revisão atual de Rune. A interoperabilidade não significa que as quatro
políticas próprias ou o motor independente já estejam implementados.

O adaptador atual já expõe `RenderPolicy::{Cpu, Gpu, Hybrid, Auto}` e separa a preferência solicitada
da observação do caminho efetivo. `Hybrid` requer uma superfície CPU explícita da aplicação composta
pelo caminho wgpu; não é a seleção automática de GPU nem a rasterização CPU de todos os componentes.
Consulte [renderização](docs/rendering.md) para contratos, fallback e limites por plataforma e
[qualificação](docs/qualification.md) para as provas que distinguem execução nativa e checker headless.

## Usar em um aplicativo

### Dependências

A distribuição funcional inicial seguirá por Git com versão e SHA fixos, conforme a decisão
de 20/12/2026. A [preparação local da release](docs/release-preparation.md) registra os gates,
a estratégia de consumo e as dependências ainda pendentes para crates.io.

O histórico do repositório começa no primeiro commit público; revisões anteriores não estão disponíveis.
Fixe a fachada por Git em um commit completo de 40 dígitos hexadecimais. A casca do aplicativo usa Rune na
mesma revisão e URL que a biblioteca. O exemplo abaixo corresponde à revisão Rune atual; ao atualizar a
biblioteca, confira o manifesto da revisão escolhida e copie toda a tabela de patches novamente.

```toml
[dependencies]
sync_labs_ui = { git = "https://github.com/sync-labs-team/sync_labs_ui", rev = "<40-hex commit>" }
rune = { git = "https://github.com/anomalyco/rune", rev = "a498c07e3aeb65e6c87ef7d656567aa9ada9ef72" }

[patch.crates-io]
wgpu-hal = { git = "https://github.com/anomalyco/rune", rev = "a498c07e3aeb65e6c87ef7d656567aa9ada9ef72" }
naga = { git = "https://github.com/anomalyco/rune", rev = "a498c07e3aeb65e6c87ef7d656567aa9ada9ef72" }
winit = { git = "https://github.com/anomalyco/rune", rev = "a498c07e3aeb65e6c87ef7d656567aa9ada9ef72" }
sctk-adwaita = { git = "https://github.com/anomalyco/rune", rev = "a498c07e3aeb65e6c87ef7d656567aa9ada9ef72" }
parley_engine = { git = "https://github.com/anomalyco/rune", rev = "a498c07e3aeb65e6c87ef7d656567aa9ada9ef72" }
accesskit_windows = { git = "https://github.com/anomalyco/rune", rev = "a498c07e3aeb65e6c87ef7d656567aa9ada9ef72" }
accesskit_atspi_common = { git = "https://github.com/anomalyco/rune", rev = "a498c07e3aeb65e6c87ef7d656567aa9ada9ef72" }
accesskit_unix = { git = "https://github.com/anomalyco/rune", rev = "a498c07e3aeb65e6c87ef7d656567aa9ada9ef72" }
accesskit_macos = { git = "https://github.com/anomalyco/rune", rev = "a498c07e3aeb65e6c87ef7d656567aa9ada9ef72" }
```

Uma revisão abreviada e outra completa podem fazer o Cargo compilar Rune duas vezes. Confira no
`Cargo.lock` do aplicativo: um único pacote `rune`, um único `rune-kit` e todos os pacotes
`sync_labs_ui*` consumidos da biblioteca com
`source = "git+https://github.com/sync-labs-team/sync_labs_ui?rev=<rev>#<rev>"`.

### Telas, estado e casca da aplicação

No modo portável, as telas importam somente a fachada. O estado e os callbacks pertencem à aplicação.
A casca, onde é montado o `AppSpec`, usa Rune e `sync_labs_ui::bridge`:

```rust
use sync_labs_ui::{Accent, Button, Ctx, Node, Theme, col, icons};

#[derive(Default)]
struct Screen {
    count: u32,
}

fn view(_: &Screen, cx: &Ctx) -> Node {
    let theme = Theme::new(cx.system_dark, Accent::Blue);
    col().child(
        Button::accent_round("create", &icons::MAIS, "Criar tarefa")
            .on_press(|s: &mut Screen, _| s.count += 1)
            .build(&theme),
    )
}

fn main() {
    rune::run(rune::AppSpec::<Screen> {
        fonts: &sync_labs_ui::FONTS,
        families: ("Inter", "JetBrains Mono"),
        scenes: &[("demo", |_| {})],
        ..rune::AppSpec::new("my-app", (1280., 800.), Screen::default, |s, cx| {
            sync_labs_ui::bridge::el(view(s, &sync_labs_ui::bridge::ctx(cx)))
        })
    });
}
```

### Composição própria sobre Rune

Quando uma tela precisa de uma composição especializada, ela pode importar Rune explicitamente na mesma
revisão e combinar elementos próprios com componentes da fachada. `bridge::node(el)` envolve um `rune::El`
em `Node`; `bridge::el(node)` faz o caminho inverso. Os conversores `bridge::color`, `bridge::text_style` e
`bridge::spring` usam os mesmos tokens da fachada.

```rust
use sync_labs_ui::{bridge, col, text, Theme, Accent};

let theme = Theme::new(false, Accent::Blue);
let custom = rune::row().key("custom").fill(bridge::color(theme.tone().page));
let mixed = col().child(bridge::node(custom)).child(text("Conteúdo"));
let raw = rune::col().child(bridge::el(mixed));
let _ = raw;
```

As ações e a semântica permanecem no elemento original. Configure spans de texto nativos antes de
envolvê-los (por exemplo, strike-through); a fachada não infere o tamanho do texto de um elemento bruto.
Mantenha estado e ações acessíveis e verifique a cena combinada com o Harness e o checker. Este modo
assume acoplamento explícito ao motor Rune; não promete portabilidade automática.

Exemplo executável: `cargo run -p sync_labs_ui_rune --example mixed_composition`.

### Tema

`Theme::new(dark, accent)` cria o tema padrão. `with_color_theme(ColorTheme::SyncLabs)` e
`with_accent(..)` mudam o tema de cor e o destaque de forma independente; o destaque Sync Labs funciona
nos dois temas e nos modos claro e escuro. `with_dark(..)` troca o modo sem perder as duas escolhas.
`Theme::ALL` enumera as 56 combinações: as quatro bases próprias (Padrão, Sync Labs e a forma de alto
contraste de cada uma) em cada modo e destaque, e os oito presets de aparência em claro e escuro.
`with_increased_contrast()` leva cada base à sua forma de alto contraste, e `Appearance` resolve as
preferências do app (tema único ou seguir o sistema, chave de contraste por modo). `ColorTheme::key()` e `Accent::key()` fornecem chaves estáveis para
o estado do aplicativo. A resolução de cores (`Theme::tone()`) é pura; o kit Rune só é criado quando um
componente precisa dele.

### Testes sem janela

O `Harness` executa a tela, localiza elementos pela chave, aciona interações e permite ler o estado.
Por exemplo, usando a tela acima:

```rust
#[test]
fn criar_tarefa_altera_estado() {
    let mut h = sync_labs_ui::testing::Harness::new(
        Screen::default(), view, (400., 300.), false,
    );
    assert!(h.find("create").is_some());
    h.press("create");
    assert_eq!(h.state().count, 1);
}
```

## Para agentes de IA

A biblioteca oferece um caminho de trabalho explícito: encontrar, implementar, testar, medir e corrigir.

1. **Descubra a API:** leia [AGENTS.md](AGENTS.md), [llms.txt](llms.txt) e [components.json](components.json).
   O catálogo fornece IDs estáveis, símbolos, aliases, caminhos de código, cenas e estados separados de
   implementação, prova e aprovação. Leia os exemplos Rust da API pública antes de usá-la.
2. **Implemente com dados fictícios:** mantenha o estado na aplicação e chaves estáveis; componha as
   primitivas disponíveis. Preserve papel, nome, valor, estado e ações semânticas, conforme o contrato.
3. **Teste o comportamento:** use `Harness` para verificar interações, estado e árvore semântica.
4. **Meça a interface:** declare cenas e execute o checker na revisão exata consumida pelo aplicativo.
5. **Itere com evidência:** examine erros, alertas, casos indeterminados, capturas e árvore; corrija e
   rode novamente. O checker auxilia a revisão, não substitui acessibilidade real e aprovação visual humana.

O catálogo é gerado de `crates/xtask/catalog.tsv` por `cargo xtask catalog`. Use
`cargo xtask catalog --check` para conferir os arquivos gerados e as cenas declaradas; não edite os
arquivos gerados à mão.

## Tela que se prova sozinha

O `sync_labs_ui_check` avalia cenas capturadas com regras determinísticas, não com um julgamento livre de
um modelo de IA. Declare cenas opcionais no `AppSpec` da casca. O exemplo
`scenes: &[("demo", |_| {})]` usa o estado inicial fictício; o setter de uma cena
pode colocá-la em um estado específico. Sem cenas declaradas, o checker mede apenas o estado inicial e
avisa sobre cobertura. Use sempre dados fictícios: capturas, árvores de acessibilidade e relatórios podem
ser lidos por agentes.

### Instalar e executar o checker

Instale o checker na revisão completa fixada pelo app e acrescente a execução ao CI do aplicativo:

```sh
cargo install --git https://github.com/sync-labs-team/sync_labs_ui --rev <40-hex> --locked --root target/ui-check sync_labs_ui_check_cli
target/ui-check/bin/sync_labs_ui_check run --bin <app> --locked
```

Se a revisão do aplicativo antecede o checker, atualize juntos a biblioteca, Rune e toda a tabela de
patches. Relatórios e capturas ficam em `target/ui-check/`.

| Código de saída | Significado |
|---|---|
| `0` | Sem achados bloqueantes; ainda é preciso ler avisos e achados indeterminados. |
| `1` | Achado bloqueante. |
| `2` | Erro de configuração, revisão, build ou preparação de runtime. |

### MCP para agentes

Configure seu cliente MCP para iniciar, na raiz do aplicativo, o checker instalado naquela revisão:

```sh
target/ui-check/bin/sync_labs_ui_check mcp --bin <app> --locked
```

O servidor usa stdio e oferece três ferramentas:

- `scenes`: lista cenas, matriz efetiva, revisão e avisos de configuração.
- `check`: verifica a matriz ou um subconjunto permitido; repita a chamada se retornar `in_progress`.
- `view`: apresenta o contorno de acessibilidade e o PNG de uma cena.

O agente pode usar esses resultados para investigar, corrigir e repetir a avaliação. Não exponha dados
reais de clientes, credenciais ou informações pessoais nas cenas, capturas ou relatórios.

### Matriz e regras

O arquivo opcional `ui_check.toml` configura a matriz, eleva limites e registra exceções de escopo restrito
e justificadas. Exemplo fictício com uma marca intencionalmente fora dos tokens:

```toml
[matrix]
widths = ["1280x800"]
themes = ["light", "dark"]

[thresholds]
target_size = 44

[[exception]]
rule = "off-token-color"
scene = "demo"
key = "legacy-logo"
reason = "Intentional brand mark in this fictional demo; contrast reviewed separately."
```

Os limites não podem ser reduzidos abaixo dos pisos. Cada exceção deve referir-se a um achado real;
remova exceções obsoletas. Ao atualizar a revisão, registre no commit as regras que passaram a bloquear.
Corrija a tela ou documente uma exceção justificada, em vez de desativar regras silenciosamente.

## Comandos

Em todos os quatro subcomandos do checker, `<target>` representa `--bin <app>` ou `--example <ex>`.
Use `-p <pkg>` ou `--package <pkg>` para pacotes de workspace. Todos aceitam `--app <dir>`,
`--config <toml>` e `--locked`.

| Comando | Finalidade |
|---|---|
| `sync_labs_ui_check run <target> [--scenes a,b] [--themes light,dark] [--widths 1280x800]` | Compilar, capturar a matriz e avaliar as telas. |
| `sync_labs_ui_check scenes <target>` | Listar cenas declaradas. |
| `sync_labs_ui_check view <target> --scene <s> [--theme light or dark] [--width <w>] [--scale 1 or 2]` | Capturar uma cena e mostrar seu contorno e caminho do PNG. |
| `sync_labs_ui_check mcp <target>` | Servir ferramentas MCP por stdio. |
| `cargo xtask ci [--parte puro\|rune\|check]` | CI local; sem parte, executa puro e depois rune. |
| `cargo xtask tokens` | Validar e regenerar tokens Rust, CSS e TypeScript. |
| `cargo xtask catalog [--check]` | Gerar ou conferir o catálogo. |
| `cargo run -p sync_labs_ui_rune --example vitrine -- --scene tema --size 900x700 --theme light --snap tema.png` | Renderizar a vitrine Rune; use dark para outro modo. |

<details>
<summary>Manutenção e configuração avançadas</summary>

| Comando | Finalidade |
|---|---|
| `cargo xtask vitrine --check <folder>` / `cargo xtask vitrine --rodada <folder>` | Validar ou servir rodadas locais de aprovação (somente mantenedores). |
| `cargo xtask aprovado --item <id> --etapa ideia --rodada <id> --material <sha256>` | Conferir o material exato aprovado; veja AGENTS para conferência. |
| `cargo xtask verificar-exposicao [--refs <inventory>] [--padroes <file>]` | Examinar material local e relatar contagens sanitizadas. |

| Configuração | Finalidade |
|---|---|
| `ui_check.toml` | Matriz, pisos de limites e exceções justificadas. |
| `RUNE_REDUCE_TRANSPARENCY` | Defina 1 para usar fallback opaco em superfícies de vidro. |
| `CARGO_BUILD_JOBS` | Limitar paralelismo de compilação em máquinas com memória limitada. |
| `SYNCLABS_VITRINE_PIN` | Ambiente de processo da ferramenta de aprovação local (somente mantenedores); nunca passar em argumento, arquivo ou log. |

Antes de servir uma rodada, mantenedores devem validá-la com `--check`.

**Experimentar uma cópia local:** aponte Cargo para a cópia de trabalho da fachada em uma execução:

```sh
UI="<absolute path to your copy>/crates/sync_labs_ui"
cargo --config "patch.\"https://github.com/sync-labs-team/sync_labs_ui\".sync_labs_ui.path=\"$UI\"" run
git checkout Cargo.lock
```

No Git Bash do Windows, use o caminho `C:/...` (`cygpath -m <folder>`), não `/c/...`. A execução
reescreve o `Cargo.lock`: restaure o lockfile já commitado depois da experiência; `--locked` recusa
o lock reescrito. Use somente em uma cópia com lockfile sem alterações próprias.

</details>

## Limites e validação

O [registro de qualificação por componente e estado](docs/qualification/windows-ad83f8f.md) reúne 420 execuções
nativas Windows, o checker e a regressão de capturas na revisão testada, com
[evidência legível por máquina](docs/qualification/windows-ad83f8f.json).
Os resultados são delimitados por plataforma, cena e política; não constituem aprovação global do catálogo.
A [prova Web no Android](docs/qualification/android-ad83f8f.md) demonstra as quatro políticas em uma
cena representativa no Edge, sem qualificar APK nativo.

A [prova Linux hospedada](docs/qualification/linux-2a95aeb.md) passou pelos gates puro, Rune e checker, com janela
representativa sob Vulkan por software; não comprova GPU física nem aprovação global.

O checker mede cenas headless capturadas; ele não comprova os backends nativos CPU/GPU, todas as
interações, desempenho, acessibilidade da plataforma ou aprovação estética. Rune precisa de adaptador
gráfico ou Vulkan por software no Linux.

No workspace, `cargo xtask ci --parte check` executa a vitrine real e o exemplo intencionalmente
defeituoso, separadamente do CI padrão. Para Linux sem GPU, a receita Docker/lavapipe é
`ci/linux/run.sh cargo xtask ci --parte check` (veja [ci/linux/](ci/linux/)).

A evidência histórica de integração de dezembro de 2026 inclui CI Linux com 791 testes e prova manual
do checker em macOS com dois testes. São resultados históricos, não prova da revisão atual ou de toda
plataforma. Gates locais do Windows e instalação pelo consumidor na revisão atual exigem verificação
separada. Mobile e as políticas próprias de renderização continuam no roadmap.

## Documentação

| Documento | Conteúdo |
|---|---|
| [components.json](components.json) | Catálogo estruturado, símbolos, cenas e estados. |
| [llms.txt](llms.txt) | Guia para descoberta da biblioteca por agentes de IA. |
| [AGENTS.md](AGENTS.md) | Contrato técnico, Ready for AI, testes e revisão. |
| [Rune](docs/rune.md) | Revisão fixada, compatibilidade e lacunas do motor atual. |
| [CPUI](docs/cpui.md) | Referência técnica externa e evidência comparativa. |
| [Renderização](docs/rendering.md) | Políticas do adaptador atual, superfície CPU e fallback. |
| [Qualificação](docs/qualification.md) | Provas por componente, estado, backend e plataforma. |
| [Roadmap de componentes](docs/roadmap-components.md) | Comparação funcional e critérios de evolução. |
| [CONTRIBUTING.md](CONTRIBUTING.md) | Como contribuir. |
| [SECURITY.md](SECURITY.md) | Como reportar vulnerabilidades de forma privada. |

## Segurança e contribuições

Use dados fictícios e revise capturas antes de compartilhá-las. Reporte vulnerabilidades de forma
privada conforme [SECURITY.md](SECURITY.md); para bugs, recursos e dúvidas, consulte
[CONTRIBUTING.md](CONTRIBUTING.md). A manutenção da main permite pushes fast-forward autorizados pelo
proprietário do repositório, com revisão independente e varredura de conteúdo, metadados e segredos. A proteção contra
exclusão e atualizações não fast-forward permanece. A distribuição inicial por Git está em preparação
local; a publicação da tag e da release depende de autorização.

## Licença

A biblioteca é licenciada, à sua escolha, sob [Apache License 2.0](LICENSE-APACHE) ou
[MIT](LICENSE-MIT). Consulte [THIRD_PARTY.md](THIRD_PARTY.md) para licenças e atribuições de terceiros.
