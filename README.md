# sync_labs_ui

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

The component library behind sync_labs apps, written in Rust. Content first, edit in place, save on its
own, a spring on every state change, and respect for the system's reduce-motion setting.

The library is in early development. Version `0.0.0` is a placeholder until the first release.

| Crate | What it holds |
|---|---|
| `sync_labs_ui` | The crate apps import. |
| `sync_labs_ui_tokens` | Colour, type, spacing, radius, shadow and springs as data, with generators for Rust and CSS/TypeScript. |
| `sync_labs_ui_core` | Component behaviour in plain Rust, with no UI dependency, tested without a window. |
| `sync_labs_ui_rune` | The shell that draws the components with [Rune](https://github.com/anomalyco/rune). The only part tied to Rune. |

## Quick start

With a stable Rust toolchain and a graphics adapter, clone the repository and render the showcase:

```sh
git clone https://github.com/sync-labs-team/sync_labs_ui
cd sync_labs_ui
cargo run -p sync_labs_ui_rune --example vitrine -- --scene tema --size 900x700 --theme light --snap tema.png
```

## Using it in an app

History starts at the first public commit; revisions from before it are not available in this repository.

**Dependencies.** Depend on the `sync_labs_ui` facade only, by git, pinned to a full 40-hex commit:

```toml
[dependencies]
sync_labs_ui = { git = "https://github.com/sync-labs-team/sync_labs_ui", rev = "<40-hex commit>" }
rune = { git = "https://github.com/anomalyco/rune", rev = "<Rune rev>" }
```

Use the same `rune` URL and rev as `[workspace.dependencies]` in this repository's `Cargo.toml` at that
commit, and copy its whole `[patch.crates-io]` table into your app's `Cargo.toml`. The table changes with
each Rune bump, so it is not repeated here. Write the rev in full: a short and a full rev of the same
commit make Cargo build two copies of Rune.

**Screens and shell.** Screens use only `sync_labs_ui`. The app shell, the files that build the
`AppSpec`, is the one place that uses `rune` and `sync_labs_ui::bridge`:

```rust
rune::run(rune::AppSpec::<Screen> {
    fonts: &sync_labs_ui::FONTS,
    families: ("Inter", "Inter"),
    ..rune::AppSpec::new("my-app", (1280., 800.), Screen::new, |s, cx| {
        sync_labs_ui::bridge::el(view(s, &sync_labs_ui::bridge::ctx(cx)))
    })
});
```

**Theme.** `Theme::new(dark, accent)` is the standard theme. `with_color_theme(ColorTheme::SyncLabs)` and
`with_accent(..)` change the colour theme and the accent on their own, so the Sync Labs accent works in
both themes and both modes. Use `with_dark(..)` to change mode while retaining both choices. `Theme::ALL`
enumerates the 20 combinations, and `ColorTheme::key()` / `Accent::key()` are stable application-state keys.
Colour resolution (`Theme::tone()`) is pure; Rune's rendering kit is created only when a component needs it.

**Candidate catalogue.** [components.json](components.json) and [llms.txt](llms.txt) are generated from
`crates/xtask/catalog.tsv` by `cargo xtask catalog`. The inventory includes Theme and 80 component entries;
`planned`, `candidate`, runtime-proof and approval statuses are separate. A listed scene or existing source
does not mean that a component has passed runtime or visual approval. Use `cargo xtask catalog --check`
to verify the generated files and the candidate scene declarations.

**Tests without a window.** `sync_labs_ui::testing::Harness` runs a screen, finds elements by key, presses
them and reads the state.

**Lock file.** In your app's `Cargo.lock`, check for one `name = "rune"`, one `name = "rune-kit"`, and every
`sync_labs_ui*` package with `source = "git+https://github.com/sync-labs-team/sync_labs_ui?rev=<rev>#<rev>"`.

**Trying a local copy before you push.** Point Cargo at your working copy of the facade for one run:

```sh
UI="<absolute path to your copy>/crates/sync_labs_ui"
cargo --config "patch.\"https://github.com/sync-labs-team/sync_labs_ui\".sync_labs_ui.path=\"$UI\"" run
git checkout Cargo.lock
```

In Git Bash on Windows, write the path as `C:/...` (`cygpath -m <folder>`); `/c/...` fails. The run
rewrites `Cargo.lock`, so restore the committed one afterwards. `--locked` refuses the rewritten lock.

### Check the screens

Declare optional scenes in the app shell's `AppSpec`, for example `scenes: &[("demo", |_| {})]` when
the initial state already contains the demonstration records. A scene's setter can also put the
screen in a specific state. Without scenes, the checker measures only the initial state and warns
about coverage. Keep scene data fictional: screenshots, accessibility trees and reports may be read
by a coding agent, so never seed scenes with real customer data, credentials or personal information.

The checker must match the full revision pinned by the app. If that revision predates the checker,
upgrade the app's library revision, Rune revision and `[patch.crates-io]` together as above.

In the app's root, install the checker from that exact revision and add the following run to its CI:

```sh
cargo install --git https://github.com/sync-labs-team/sync_labs_ui --rev <40-hex> --locked --root target/ui-check sync_labs_ui_check_cli
target/ui-check/bin/sync_labs_ui_check run --bin <app> --locked
```

Exit `0` means there are no blocking findings; exit `1` means a blocking finding; exit `2` means a
configuration, revision, build or runtime setup error. The report and captures are under
`target/ui-check/`. A successful run is not proof that every rule has enough coverage; read the
warnings and indeterminate findings too.

An optional `ui_check.toml` declares the matrix, raises limits and records narrowly scoped exceptions
with a reason. For example, for a fictional demo with an intentionally non-token brand mark:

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

Limits cannot be lowered below their floors. Each exception must refer to an actual finding; remove
dead exceptions. As the app upgrades its pinned revision, a rule that becomes blocking is named in
the commit that enables it. Fix the affected screen or document a justified exception rather than
silently disabling the rule.

In the library's workspace, `cargo xtask ci --parte check` runs the real showcase and deliberately bad
example; it is separate from the default `cargo xtask ci`. For Linux without a GPU, the Docker/lavapipe
recipe is `ci/linux/run.sh cargo xtask ci --parte check` (see `ci/linux/`). Prior integration evidence (December 2026) includes Linux CI (791 tests) and a manual macOS checker proof (2 tests). These are historical results, not proof of every platform or the current revision. The Windows local gates and current-revision consumer installation must be checked separately.

## Commands

In the checker commands below, `<target>` means either `--bin <app>` or `--example <ex>`;
use `-p <pkg>` (or `--package <pkg>`) for a workspace package as needed. All four checker
subcommands accept `--app <dir>`, `--config <toml>` and `--locked`.

| Command | Purpose |
|---|---|
| `sync_labs_ui_check run <target> [--scenes a,b] [--themes light,dark] [--widths 1280x800]` | Build the app, capture the matrix and assess the screens. |
| `sync_labs_ui_check scenes <target>` | List declared scenes. |
| `sync_labs_ui_check view <target> --scene <s> [--theme light or dark] [--width <w>] [--scale 1 or 2]` | Capture one scene, print its outline and PNG path. |
| `sync_labs_ui_check mcp <target>` | Serve checker tools via MCP over stdio. |
| `cargo xtask ci [--parte puro\|rune\|check]` | Local CI; without a part, run puro then rune. |
| `cargo xtask tokens` | Validate and regenerate Rust, CSS and TypeScript tokens. |
| `cargo xtask catalog [--check]` | Generate or check the component catalogue. |
| `cargo run -p sync_labs_ui_rune --example vitrine -- --scene tema --size 900x700 --theme light --snap tema.png` | Render the Rune showcase; use `dark` for the other mode. |
| `cargo xtask vitrine --check <folder>` / `cargo xtask vitrine --rodada <folder>` | Validate or serve a local approval round (maintainers). |
| `cargo xtask aprovado --item <id> --etapa ideia --rodada <id> --material <sha256>` | Check exact approved material (maintainers; see AGENTS for conference options). |
| `cargo xtask verificar-exposicao [--refs <inventory>] [--padroes <file>]` | Scan local material and report counts (maintainers). |

### Configuration

| Setting | Purpose |
|---|---|
| `ui_check.toml` | Matrix, threshold floors and justified exceptions (example above). |
| `RUNE_REDUCE_TRANSPARENCY` | Set to 1 to use the opaque fallback for glass surfaces. |
| `CARGO_BUILD_JOBS` | Limit parallel Cargo build jobs on memory-constrained machines. |
| `SYNCLABS_VITRINE_PIN` | Local process environment for approval tools (maintainers only; never commit or log its value). |

## Limits

The library is still under development. The checker assesses only captured scenes and does not
replace human visual review, accessibility testing or functional tests. Rune needs a graphics adapter
(or Linux software Vulkan). Keep your app, checker and Rune revisions aligned.

## Security and contributing

Use fictional scene data and review captures before sharing them. Report vulnerabilities privately
as described in [SECURITY.md](SECURITY.md). For bugs, features and questions, see
[CONTRIBUTING.md](CONTRIBUTING.md). The publication policy blocks updates to `main` outside an
maintenance window expressly authorized by the repository owner. Maintainers publish only independently
reviewed revisions during that approved window and restore update protection before closing it.

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or [MIT license](LICENSE-MIT) at
your option.
