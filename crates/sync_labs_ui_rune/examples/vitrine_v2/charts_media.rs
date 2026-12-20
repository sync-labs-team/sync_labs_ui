//! Private candidate showcase; no native I/O is performed by the fake host.
use rune as r;
use sync_labs_ui_rune as ui;
use sync_labs_ui_tokens as tok;
use ui::*;
pub(crate) struct State {
    scene: u8,
    mode: usize,
    selected: Option<(usize, usize)>,
    area: bool,
    horizontal: bool,
    radial_mode: RadialMode,
    files: Vec<UploadFile>,
    serial: usize,
    hover: bool,
    rec: RecorderState,
    attachment_preview: Option<CpuPixelSurface>,
}
impl State {
    pub(crate) fn new(scene: u8) -> Self {
        Self {
            scene,
            mode: 0,
            selected: None,
            area: scene == 71 || scene == 73,
            horizontal: false,
            radial_mode: RadialMode::Line,
            files: if scene == 116 {
                vec![
                    UploadFile::new("photo", "preview.png", Some(1200), UploadStatus::Uploading)
                        .progress(Some(0.45)),
                    UploadFile::new("document", "notes.txt", Some(320), UploadStatus::Completed),
                ]
            } else {
                vec![
                    UploadFile::new("a", "demo-alpha.txt", Some(1200), UploadStatus::Uploading)
                        .progress(Some(0.45)),
                    UploadFile::new(
                        "b",
                        "demo-beta.txt",
                        Some(2400),
                        UploadStatus::Error("Simulated failure".into()),
                    ),
                    UploadFile::new("c", "demo-finished.txt", Some(300), UploadStatus::Completed),
                ]
            },
            serial: 0,
            hover: false,
            rec: RecorderState::Idle,
            attachment_preview: (scene == 116).then(|| {
                let mut image = CpuPixelSurface::new(80, 60).unwrap();
                image
                    .draw(
                        [36, 68, 93],
                        &[
                            OpaqueRect::new(8, 34, 64, 18, [111, 175, 186]),
                            OpaqueRect::new(45, 10, 18, 18, [111, 175, 186]),
                        ],
                    )
                    .unwrap();
                image
            }),
        }
    }
    fn add_fake(&mut self, count: usize) {
        for _ in 0..count {
            self.serial = self.serial.saturating_add(1);
            let id = format!("fake-{}", self.serial);
            self.files.push(UploadFile::new(
                id.clone(),
                format!("{id}.txt"),
                None,
                UploadStatus::Queued,
            ));
        }
    }
}
fn caption(t: &Theme, words: impl Into<String>) -> Node {
    text(words)
        .color(t.tone().text2)
        .style(tok::TYPE.callout)
        .wrap()
}
fn button(
    t: &Theme,
    key: &str,
    label: &str,
    f: impl Fn(&mut State, &mut Tx<'_>) + 'static,
) -> Node {
    Button::row(key, label)
        .on_press(move |s: &mut super::State, tx| f(&mut s.charts_media, tx))
        .build(t)
}
fn value_points(mode: usize) -> Vec<ChartPoint> {
    match mode {
        0 => vec![
            ChartPoint::new("Jan", 8.),
            ChartPoint::new("Fev", 12.),
            ChartPoint::new("Mar", 10.),
            ChartPoint::new("Abr", 15.),
        ],
        1 => vec![
            ChartPoint::new("Jan", -4.),
            ChartPoint::missing("Fev"),
            ChartPoint::new("Mar", 0.),
            ChartPoint::new("Abr", 9.),
        ],
        _ => vec![],
    }
}
fn parts(mode: usize) -> Vec<ChartPoint> {
    match mode {
        0 => vec![
            ChartPoint::new("Entrada", 100.),
            ChartPoint::new("Revisao", 60.),
            ChartPoint::new("Saida", 20.),
        ],
        1 => vec![
            ChartPoint::new("A", 0.),
            ChartPoint::missing("B"),
            ChartPoint::new("C", 0.),
        ],
        _ => vec![],
    }
}
fn choose_point(s: &mut State, a: usize, b: usize, _: &mut Tx<'_>) {
    s.selected = Some((a, b));
}
fn screen(s: &State, cx: &Ctx) -> Node {
    let t = Theme::new(cx.system_dark, Accent::Blue);
    let q = t.tone();
    let name = match s.scene {
        70 => "Barras",
        71 => "Linha / area",
        72 => "Funil",
        73 => "Sparkline",
        74 => "Rosca",
        174 => "Pizza",
        75 => "Heatmap",
        175 => "Heatmap com sinais",
        94 => "Gauge",
        95 => "Scatter",
        97 => "Radar",
        99 => "Sankey",
        100 => "Radial",
        16 => "Upload",
        116 => "Anexos",
        18 => "AudioRecorder",
        _ => "Example",
    };
    let id = match s.scene {
        174 => 74,
        175 => 75,
        116 => 16,
        _ => s.scene,
    };
    let mut body = col().w_full().gap(tok::SPACE.m).child(
        text(format!("{id} - {name}"))
            .role(Role::Heading)
            .style(tok::TYPE.large_title)
            .color(q.text),
    );
    body = body.child(caption(
        &t,
        "Sync Labs UI - candidata provisoria - dados ficticios",
    ));
    if s.scene == 94 {
        let mut controls = row().w_full().wrap_children().gap(tok::SPACE.s);
        for (mode, key, label) in [
            (0, "gauge-normal", "Leitura"),
            (1, "gauge-missing", "Sem dado"),
            (2, "gauge-outside", "Fora do intervalo"),
            (3, "gauge-invalid", "Intervalo inválido"),
            (4, "gauge-extreme", "Limites extremos"),
        ] {
            controls = controls.child(button(&t, key, label, move |s, _| s.mode = mode).w(132.));
        }
        let (min, max, value) = match s.mode {
            1 => (-20., 80., None),
            2 => (-20., 80., Some(110.)),
            3 => (80., -20., Some(30.)),
            4 => (-f64::MAX, f64::MAX, Some(0.)),
            _ => (-20., 80., Some(30.)),
        };
        body = body.child(controls).child(
            Gauge::new("gauge", "Leitura fictícia", min, max, value)
                .build(&t)
                .max_w(420.),
        );
    } else if (70..=75).contains(&s.scene) || matches!(s.scene, 174 | 175 | 95 | 97 | 99 | 100) {
        let controls = row()
            .w_full()
            .wrap_children()
            .gap(tok::SPACE.s)
            .child(button(&t, "mode-normal", "Dados ficticios", |s, _| {
                s.mode = 0;
                s.selected = None
            }))
            .child(button(&t, "mode-limits", "Limites", |s, _| {
                s.mode = 1;
                s.selected = None
            }))
            .child(button(&t, "mode-empty", "Sem dados", |s, _| {
                s.mode = 2;
                s.selected = None
            }));
        body = body.child(controls);
        let points = value_points(s.mode);
        let parts = parts(s.mode);
        let series = if points.is_empty() {
            vec![]
        } else {
            vec![
                ChartSeries::new("x", "Serie A", points.clone()),
                ChartSeries::new(
                    "y",
                    "Serie B",
                    points
                        .iter()
                        .map(|p| ChartPoint {
                            label: p.label.clone(),
                            value: p.value.map(|v| v / 2.),
                        })
                        .collect(),
                ),
            ]
        };
        let chart = match s.scene {
            100 => {
                body = body.child(button(
                    &t,
                    "radial-mode",
                    match s.radial_mode {
                        RadialMode::Line => "Alternar para barras",
                        RadialMode::Bar => "Alternar para linha",
                    },
                    |s, _| {
                        s.radial_mode = match s.radial_mode {
                            RadialMode::Line => RadialMode::Bar,
                            RadialMode::Bar => RadialMode::Line,
                        }
                    },
                ));
                let range = if s.mode == 1 {
                    [-f64::MAX, f64::MAX]
                } else {
                    [-10., 20.]
                };
                let values = if s.mode == 1 {
                    vec![ChartSeries::new(
                        "a",
                        "A",
                        vec![
                            ChartPoint::new("Jan", -f64::MAX),
                            ChartPoint::missing("Fev"),
                            ChartPoint::new("Mar", f64::MAX),
                            ChartPoint::new("Abr", 0.),
                        ],
                    )]
                } else {
                    series
                };
                RadialChart::new(
                    "chart",
                    "Observações polares",
                    &["Jan", "Fev", "Mar", "Abr"],
                    range,
                    &values,
                )
                .mode(s.radial_mode)
                .build(&t)
            }
            99 => {
                let mut nodes = vec![
                    SankeyNode::new("web", "Web", 0),
                    SankeyNode::new("store", "Loja", 0),
                    SankeyNode::new("review", "Triagem", 2),
                    SankeyNode::new("ready", "Concluído", 4),
                    SankeyNode::new("pending", "Pendente", 4),
                ];
                let mut edges = vec![
                    SankeyEdge::new("web-review", "web", "review", Some(70.)),
                    SankeyEdge::new("store-review", "store", "review", Some(30.)),
                    SankeyEdge::new("ready", "review", "ready", Some(80.)),
                    SankeyEdge::new("pending", "review", "pending", Some(20.)),
                ];
                if s.mode == 1 {
                    edges[0].weight = Some(f64::MAX);
                    edges[1].weight = Some(f64::MAX / 2.);
                    edges[2].weight = None;
                    edges[3].weight = Some(0.);
                    edges.push(SankeyEdge::new("reverse", "ready", "web", Some(2.)));
                }
                if s.mode == 2 {
                    nodes.clear();
                    edges.clear();
                }
                SankeyChart::new("chart", "Fluxos fictícios", &nodes, &edges).build(&t)
            }
            70 => {
                body = body.child(button(&t, "bar-direction", "Alternar direcao", |s, _| {
                    s.horizontal = !s.horizontal
                }));
                BarChart::new("chart", "Comparativo", &series)
                    .orientation(if s.horizontal {
                        BarOrientation::Horizontal
                    } else {
                        BarOrientation::Vertical
                    })
                    .selected(s.selected)
                    .on_pick(|s: &mut super::State, a, b, tx| {
                        choose_point(&mut s.charts_media, a, b, tx)
                    })
                    .build(&t)
            }
            71 => {
                body = body.child(button(&t, "line-area", "Alternar area", |s, _| {
                    s.area = !s.area
                }));
                LineChart::new("chart", "Tendencia", &series)
                    .area(s.area)
                    .selected(s.selected)
                    .on_pick(|s: &mut super::State, a, b, tx| {
                        choose_point(&mut s.charts_media, a, b, tx)
                    })
                    .build(&t)
            }
            72 => FunnelChart::new("chart", "Etapas", &parts)
                .align_start(true)
                .denominator(parts.first().and_then(|p| p.value).unwrap_or(0.))
                .selected(s.selected)
                .on_pick(|s: &mut super::State, a, b, tx| {
                    choose_point(&mut s.charts_media, a, b, tx)
                })
                .build(&t),
            73 => Sparkline::new("chart", "Microtendencia", &points)
                .area(s.area)
                .selected(s.selected)
                .on_pick(|s: &mut super::State, a, b, tx| {
                    choose_point(&mut s.charts_media, a, b, tx)
                })
                .build(&t),
            74 | 174 => DonutChart::new("chart", "Composicao", &parts)
                .solid(s.scene == 174)
                .selected(s.selected)
                .on_pick(|s: &mut super::State, a, b, tx| {
                    choose_point(&mut s.charts_media, a, b, tx)
                })
                .build(&t),
            97 => {
                let axes = [
                    "Velocidade",
                    "Qualidade",
                    "Custo",
                    "Precis\u{e3}o",
                    "Capacidade",
                ];
                let values = |data: &[f64]| {
                    data.iter()
                        .enumerate()
                        .map(|(i, v)| ChartPoint::new(axes[i], *v))
                        .collect()
                };
                let (range, data) = match s.mode {
                    0 => (
                        [0., 100.],
                        vec![
                            ChartSeries::new("a", "Equipe A", values(&[80., 55., 72., 90., 48.])),
                            ChartSeries::new("b", "Equipe B", values(&[45., 90., 65., 50., 83.])),
                        ],
                    ),
                    1 => (
                        [-f64::MAX, f64::MAX],
                        vec![
                            ChartSeries::new(
                                "a",
                                "Extremos",
                                values(&[f64::MAX, 0., -f64::MAX, f64::NAN, 0.]),
                            ),
                            ChartSeries::new(
                                "b",
                                "Parcial",
                                vec![
                                    ChartPoint::new(axes[0], 0.),
                                    ChartPoint::missing(axes[1]),
                                    ChartPoint::new(axes[2], f64::MAX),
                                ],
                            ),
                        ],
                    ),
                    _ => ([0., 100.], vec![]),
                };
                RadarChart::new("chart", "Comparativo fict\u{ed}cio", &axes, range, &data)
                    .selected(s.selected)
                    .on_pick(|s: &mut super::State, a, b, tx| {
                        choose_point(&mut s.charts_media, a, b, tx)
                    })
                    .build(&t)
            }
            95 => {
                let data = match s.mode {
                    0 => vec![
                        ScatterPoint::new("Alfa", -2., 5.),
                        ScatterPoint::new("Beta", 1., 2.),
                        ScatterPoint::new("Gama", 4., -3.),
                        ScatterPoint::new("Delta", 2., 4.),
                    ],
                    1 => vec![
                        ScatterPoint::new("A", -f64::MAX, f64::MAX),
                        ScatterPoint::new("B", f64::MAX, -f64::MAX),
                        ScatterPoint::new("Zero", 0., 0.),
                        ScatterPoint {
                            label: "Sem Y".into(),
                            x: Some(8.),
                            y: None,
                        },
                        ScatterPoint::missing("Sem dados"),
                    ],
                    _ => vec![],
                };
                ScatterChart::new(
                    "chart",
                    "Observações fictícias",
                    "Distância",
                    "Tempo",
                    &data,
                )
                .selected(s.selected)
                .on_pick(|s: &mut super::State, a, b, tx| {
                    choose_point(&mut s.charts_media, a, b, tx)
                })
                .build(&t)
            }
            175 => {
                let cells = match s.mode {
                    0 => vec![
                        None,
                        Some(-1.),
                        Some(0.),
                        Some(-1.),
                        None,
                        Some(2.),
                        Some(0.),
                        Some(2.),
                        None,
                    ],
                    1 => vec![
                        Some(-f64::MAX),
                        Some(f64::MAX),
                        Some(0.),
                        None,
                        Some(f64::NAN),
                    ],
                    _ => vec![],
                };
                Heatmap::new(
                    "chart",
                    "Desvios dos sensores",
                    &["A", "B", "C"],
                    &["A", "B", "C"],
                    &cells,
                )
                .signed(true)
                .selected(s.selected)
                .on_pick(|s: &mut super::State, a, b, tx| {
                    choose_point(&mut s.charts_media, a, b, tx)
                })
                .build(&t)
            }
            _ => {
                let cells = match s.mode {
                    0 => vec![Some(0.), Some(2.), Some(4.), Some(8.), Some(12.), Some(3.)],
                    1 => vec![Some(0.), None, Some(12.), Some(3.), Some(-2.)],
                    _ => vec![],
                };
                Heatmap::new(
                    "chart",
                    "Intensidade",
                    &["A", "B"],
                    &["X", "Y", "Z"],
                    &cells,
                )
                .selected(s.selected)
                .on_pick(|s: &mut super::State, a, b, tx| {
                    choose_point(&mut s.charts_media, a, b, tx)
                })
                .build(&t)
            }
        };
        body = body.child(chart);
        if !matches!(s.scene, 99 | 100) {
            body = body.child(caption(
                &t,
                s.selected
                    .map(|(a, b)| format!("Amostra: {a}/{b}"))
                    .unwrap_or_else(|| "Selecione uma amostra".into()),
            ));
        }
    } else if s.scene == 116 {
        let mut upload = Upload::new("attachment", "Arquivos anexados", &s.files)
            .reduced_motion(cx.reduced_motion)
            .on_choose(|root: &mut super::State, _| root.charts_media.add_fake(1))
            .on_remove(|root: &mut super::State, id, _| {
                root.charts_media.files.retain(|file| file.id != id)
            });
        if let Some(preview) = &s.attachment_preview {
            upload = upload.preview(
                "photo",
                preview
                    .node("attachment-photo-preview", "Miniatura")
                    .h(100.),
            );
        }
        body = body.child(upload.build(&t)).child(button(
            &t,
            "attachment-progress",
            "Avan\u{e7}ar progresso fict\u{ed}cio",
            |host, _| {
                for file in &mut host.files {
                    if matches!(file.status, UploadStatus::Queued | UploadStatus::Uploading) {
                        let progress = (file.progress.unwrap_or(0.) + 0.25).min(1.);
                        file.progress = Some(progress);
                        file.status = if progress == 1. {
                            UploadStatus::Completed
                        } else {
                            UploadStatus::Uploading
                        };
                    }
                }
            },
        ));
    } else if s.scene == 16 {
        body = body
            .child(caption(
                &t,
                "Adaptador ficticio: nenhuma leitura, transferencia ou envio.",
            ))
            .child(
                Upload::new("upload", "Arquivos de exemplo", &s.files)
                    .reduced_motion(cx.reduced_motion)
                    .drag_hovered(s.hover)
                    .on_drag_hover(|root: &mut super::State, b, _| {
                        let s = &mut root.charts_media;
                        s.hover = b
                    })
                    .on_choose(|root: &mut super::State, _| {
                        let s = &mut root.charts_media;
                        s.add_fake(1)
                    })
                    .on_drop(|root: &mut super::State, paths, _| {
                        let s = &mut root.charts_media;
                        s.add_fake(paths.len());
                        s.hover = false
                    })
                    .on_cancel(|root: &mut super::State, id, _| {
                        let s = &mut root.charts_media;
                        if let Some(f) = s.files.iter_mut().find(|f| f.id == id) {
                            f.status = UploadStatus::Cancelled
                        }
                    })
                    .on_retry(|root: &mut super::State, id, _| {
                        let s = &mut root.charts_media;
                        if let Some(f) = s.files.iter_mut().find(|f| f.id == id) {
                            f.status = UploadStatus::Uploading;
                            f.progress = Some(0.)
                        }
                    })
                    .build(&t),
            )
            .child(button(
                &t,
                "upload-advance",
                "Avancar progresso ficticio",
                |s, _| {
                    for f in &mut s.files {
                        if matches!(f.status, UploadStatus::Queued | UploadStatus::Uploading) {
                            let p = (f.progress.unwrap_or(0.) + 0.25).min(1.);
                            f.progress = Some(p);
                            f.status = if p == 1. {
                                UploadStatus::Completed
                            } else {
                                UploadStatus::Uploading
                            }
                        }
                    }
                },
            ));
    } else {
        body = body
            .child(caption(
                &t,
                "Somente estado ficticio; nao acessa microfone nem grava audio.",
            ))
            .child(
                AudioRecorder::new("audio", "Audio de exemplo", &s.rec)
                    .start_label("Iniciar simulação")
                    .reduced_motion(cx.reduced_motion)
                    .on_start(|root: &mut super::State, _| {
                        let s = &mut root.charts_media;
                        s.rec = RecorderState::Recording {
                            elapsed_ms: 0,
                            level: Some(0.),
                        }
                    })
                    .on_pause(|root: &mut super::State, _| {
                        let s = &mut root.charts_media;
                        if let RecorderState::Recording { elapsed_ms, level } = &s.rec {
                            s.rec = RecorderState::Paused {
                                elapsed_ms: *elapsed_ms,
                                level: *level,
                            }
                        }
                    })
                    .on_resume(|root: &mut super::State, _| {
                        let s = &mut root.charts_media;
                        if let RecorderState::Paused { elapsed_ms, level } = &s.rec {
                            s.rec = RecorderState::Recording {
                                elapsed_ms: *elapsed_ms,
                                level: *level,
                            }
                        }
                    })
                    .on_stop(|root: &mut super::State, _| {
                        let s = &mut root.charts_media;
                        if let RecorderState::Recording { elapsed_ms, .. }
                        | RecorderState::Paused { elapsed_ms, .. } = &s.rec
                        {
                            s.rec = RecorderState::Stopped {
                                elapsed_ms: *elapsed_ms,
                            }
                        }
                    })
                    .on_cancel(|root: &mut super::State, _| {
                        let s = &mut root.charts_media;
                        s.rec = RecorderState::Idle
                    })
                    .on_retry(|root: &mut super::State, _| {
                        let s = &mut root.charts_media;
                        s.rec = RecorderState::Idle
                    })
                    .build(&t),
            )
            .child(button(
                &t,
                "audio-tick",
                "Avancar amostra ficticia",
                |s, _| {
                    if let RecorderState::Recording { elapsed_ms, level } = &mut s.rec {
                        *elapsed_ms = elapsed_ms.saturating_add(1000);
                        *level = Some(0.2 + ((*elapsed_ms / 1000) % 5) as f64 * 0.1)
                    }
                },
            ))
            .child(button(&t, "audio-error", "Simular indisponivel", |s, _| {
                s.rec = RecorderState::Error {
                    message: "Dispositivo ficticio indisponivel".into(),
                }
            }));
    }
    col()
        .w_full()
        .h_full()
        .fill(q.page)
        .pad(tok::SPACE.l)
        .child(col().w_full().grow(1.).shrink().scroll_y().child(body))
}
pub(crate) fn view(s: &super::State, cx: &mut r::Cx<super::State>) -> r::El {
    let s = &s.charts_media;
    ui::bridge::el(screen(s, &ui::bridge::ctx(cx)))
}

impl Default for State {
    fn default() -> Self {
        Self::new(70)
    }
}

#[cfg(test)]
mod tests {
    use super::{State, ui};

    #[test]
    fn attachment_scene_removal_uses_host_state() {
        let mut state = super::super::State::default();
        state.charts_media = State::new(116);
        let mut h = ui::testing::Harness::new(
            state,
            |state, cx| super::screen(&state.charts_media, cx),
            (360., 900.),
            false,
        );
        assert!(h.find("attachment-photo-preview").is_some());
        h.press("attachment-remove-photo");
        assert!(h.find("attachment-photo-preview").is_none());
        assert_eq!(h.state().charts_media.files.len(), 1);
    }

    #[test]
    fn line_area_scene_opens_with_area() {
        assert!(State::new(71).area);
        assert!(State::new(73).area);
    }
    #[test]
    fn radial_scene_switches_geometry_and_retains_host_values() {
        let mut state = super::super::State::default();
        state.charts_media = State::new(100);
        let mut h = ui::testing::Harness::new(
            state,
            |state, cx| super::screen(&state.charts_media, cx),
            (360., 1100.),
            false,
        );
        let first = h.find("chart-point-0-0").unwrap().label;
        h.press("radial-mode");
        assert_eq!(h.state().charts_media.radial_mode, ui::RadialMode::Bar);
        assert_eq!(h.find("chart-point-0-0").unwrap().label, first);
        assert!(h.find("chart-baseline").is_some());
        h.press("mode-limits");
        assert!(
            h.find("chart-point-0-1")
                .unwrap()
                .label
                .contains("Sem dado")
        );
        h.press("mode-empty");
        assert!(h.find("chart-status").is_some());
        assert!(h.find("chart-plot").is_none());
    }
}
