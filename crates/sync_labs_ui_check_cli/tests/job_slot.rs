use std::sync::mpsc;
use std::time::{Duration, Instant};
use sync_labs_ui_check::{AppInfo, CheckerInfo, Config, HostInfo, Meta, Report, judge};
use sync_labs_ui_check_cli::app::RunRequest;
use sync_labs_ui_check_cli::mcp::{CallOutcome, JobSlot};

fn report(seconds: u64) -> Report {
    let cfg = Config::default();
    judge(
        &[],
        &cfg,
        &cfg.validate().unwrap(),
        Meta {
            checker: CheckerInfo {
                rev: None,
                rune_rev: None,
            },
            app: AppInfo {
                path: ".".into(),
                library_rev: None,
                exe: "synthetic".into(),
            },
            host: HostInfo {
                os: "test".into(),
                gpu: None,
            },
            seconds,
            status: "done".into(),
            scenes_declared: true,
        },
    )
}

#[test]
fn second_call_waits_then_in_progress() {
    let slot = JobSlot::default();
    let (tx, rx) = mpsc::channel();
    let budget = Duration::from_millis(50);
    let a = RunRequest::default();
    assert!(matches!(
        slot.call(a.clone(), budget, move |progress| {
            progress(1, 4);
            rx.recv().unwrap();
            Ok(report(1))
        }),
        CallOutcome::InProgress { .. }
    ));
    let b = RunRequest {
        scenes: Some(vec!["beta".into()]),
        ..Default::default()
    };
    assert!(matches!(
        slot.call(b, budget, |_| panic!("second job started concurrently")),
        CallOutcome::InProgress { done: 1, total: 4 }
    ));
    tx.send(()).unwrap();
    assert!(matches!(
        slot.call(a, Duration::from_secs(2), |_| panic!(
            "same request restarted"
        )),
        CallOutcome::Resumed(_, _)
    ));
}

#[test]
fn finished_job_returns_report_to_same_request() {
    let slot = JobSlot::default();
    let (tx, rx) = mpsc::channel();
    let req = RunRequest::default();
    assert!(matches!(
        slot.call(req.clone(), Duration::from_millis(10), move |_| {
            rx.recv().unwrap();
            Ok(report(7))
        }),
        CallOutcome::InProgress { .. }
    ));
    tx.send(()).unwrap();
    let CallOutcome::Resumed(r, _) = slot.call(req.clone(), Duration::from_secs(2), |_| {
        panic!("resume started another job")
    }) else {
        panic!("did not retrieve finished report");
    };
    assert_eq!(r.matrix.seconds, 7);
    let CallOutcome::Done(r) = slot.call(req, Duration::from_secs(2), |_| Ok(report(8))) else {
        panic!("fresh invocation did not finish");
    };
    assert_eq!(
        r.matrix.seconds, 8,
        "old report hides edits made after a successful check"
    );
}

#[test]
fn result_of_a_run_started_before_the_call_is_not_reported_as_fresh() {
    let slot = JobSlot::default();
    let (tx, rx) = mpsc::channel();
    let a = RunRequest::default();
    assert!(matches!(
        slot.call(a.clone(), Duration::from_millis(10), move |_| {
            rx.recv().unwrap();
            Ok(report(7))
        }),
        CallOutcome::InProgress { .. }
    ));
    tx.send(()).unwrap();
    let out = slot.call(a, Duration::from_secs(2), |_| {
        panic!("resume started another job")
    });
    assert!(
        matches!(out, CallOutcome::Resumed(r, _) if r.matrix.seconds == 7),
        "a report whose run started before this call came back as a fresh Done"
    );
}

#[test]
fn timed_out_result_survives_different_completed_request() {
    let slot = JobSlot::default();
    let (release, blocked) = mpsc::channel();
    let a = RunRequest::default();
    let b = RunRequest {
        scenes: Some(vec!["beta".into()]),
        ..Default::default()
    };
    assert!(matches!(
        slot.call(a.clone(), Duration::from_millis(10), move |_| {
            blocked.recv().unwrap();
            Ok(report(7))
        }),
        CallOutcome::InProgress { .. }
    ));
    release.send(()).unwrap();

    // B may observe A just before it is done; retry until B really executes and completes.
    let deadline = Instant::now() + Duration::from_secs(2);
    loop {
        assert!(Instant::now() < deadline, "B never ran after A finished");
        match slot.call(b.clone(), Duration::from_millis(50), |_| Ok(report(8))) {
            CallOutcome::Done(r) | CallOutcome::Resumed(r, _) => {
                assert_eq!(r.matrix.seconds, 8);
                break;
            }
            CallOutcome::InProgress { .. } => {}
            CallOutcome::Failed(e) => panic!("B failed: {e}"),
        }
    }

    let CallOutcome::Resumed(r, _) = slot.call(a.clone(), Duration::from_secs(2), |_| {
        panic!("A was rerun instead of retrieving its completed result")
    }) else {
        panic!("A's uncollected result was lost")
    };
    assert_eq!(r.matrix.seconds, 7);
    let CallOutcome::Done(r) = slot.call(a, Duration::from_secs(2), |_| Ok(report(9))) else {
        panic!("A did not run afresh after its result was delivered")
    };
    assert_eq!(r.matrix.seconds, 9);
}

#[test]
fn abandoned_results_are_bounded_to_the_four_latest_requests() {
    let slot: JobSlot<u8, u8> = JobSlot::default();
    for key in 0..5 {
        let (release, blocked) = mpsc::channel();
        assert!(matches!(
            slot.call(key, Duration::ZERO, move |_| {
                blocked.recv().unwrap();
                Ok(key)
            }),
            CallOutcome::InProgress { .. }
        ));
        release.send(()).unwrap();
        let deadline = Instant::now() + Duration::from_secs(2);
        loop {
            assert!(Instant::now() < deadline, "interleaved request blocked");
            match slot.call(100, Duration::from_millis(50), |_| Ok(100)) {
                CallOutcome::Done(v) | CallOutcome::Resumed(v, _) => {
                    assert_eq!(*v, 100);
                    break;
                }
                CallOutcome::InProgress { .. } => {}
                CallOutcome::Failed(e) => panic!("interleaved request failed: {e}"),
            }
        }
    }
    for key in 1..5 {
        let CallOutcome::Resumed(v, _) = slot.call(key, Duration::from_secs(2), |_| {
            panic!("one of the last four abandoned results was lost")
        }) else {
            panic!("result not retained")
        };
        assert_eq!(*v, key);
    }
    let CallOutcome::Done(v) = slot.call(0, Duration::from_secs(2), |_| Ok(99)) else {
        panic!("old request cannot run after FIFO eviction")
    };
    assert_eq!(*v, 99);
}
