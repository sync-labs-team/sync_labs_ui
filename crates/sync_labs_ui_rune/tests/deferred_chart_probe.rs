use rune::{Cx, El, Env, Phase, Runtime, el};

type Rect = Option<[f32; 4]>;
#[derive(Default)]
struct State {
    observed: Vec<(Rect, Rect)>,
}
fn view(_: &State, _: &mut Cx<State>) -> El {
    el().key("sensor-chart")
        .w_full()
        .h(100.)
        .on_drag(|_: &mut State, d, tx| {
            if d.phase == Phase::Up {
                tx.read_layout("sensor-chart", |_: &mut State, first, tx| {
                    tx.read_layout("sensor-chart", move |s: &mut State, second, _| {
                        s.observed.push((first, second));
                    });
                });
            }
        })
}
#[test]
fn deferred_read_observes_resize_between_press_and_release() {
    let mut rt = Runtime::new(State::default(), view, (400., 200.), Env::new(true, 1.));
    rt.frame(0.);
    rt.pointer_down(100., 50.);
    rt.frame(0.);
    rt.set_viewport((600., 200.), 1.);
    rt.pointer_up(200., 50.);
    rt.frame(0.);
    assert!(rt.state.observed.is_empty());
    rt.frame(0.);
    assert_eq!(
        rt.state.observed,
        [(Some([0., 0., 400., 200.]), Some([0., 0., 600., 200.]))]
    );
}
