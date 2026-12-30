use rust_daily_lesson::*;

#[test]
fn checks_behavior() {
    let mut w=World::default();
    let setup=ActorSetup{controller:ControllerId(1),health:10.try_into().unwrap(),attack_power:3,};
    w.admit(ActorId(1),setup).unwrap();
    assert_eq!(w.admit(ActorId(2),setup),Err(AdmissionError::ControllerAlreadyAssigned));
    assert_eq!(w.life_of(ActorId(2)),None);
    assert_eq!(w.health(ActorId(1)),Some(10));
}
