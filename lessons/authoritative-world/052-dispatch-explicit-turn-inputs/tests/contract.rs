use rust_daily_lesson::*;
#[test]
fn contract() {
    let report = TurnReport {
        routes: Vec::<Result<MovementOutcome, RouteApplyError>>::new(),
        inputs: Vec::<InputReport>::new(),
        autonomous: Vec::<AutonomousReport>::new(),
    };
    assert!(report.inputs.is_empty());
}
