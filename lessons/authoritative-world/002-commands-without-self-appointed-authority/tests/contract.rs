use rust_daily_lesson::*;
#[test]
fn contract() {
    let mut w = World::default();
    let id = ActorId(2);
    let setup = ActorSetup {
        controller: ControllerId(1),
        health: 10.try_into().unwrap(),
        attack_power: 3,
    };
    w.admit(id, setup).unwrap();
    assert!(w.life_of(id).unwrap().is_alive());
    assert!(!ActorLife::Dead.is_alive());
    assert_eq!(ActorLife::Dead.projected_health(), 0);
    assert_eq!(
        w.admit(
            id,
            ActorSetup {
                controller: ControllerId(2),
                ..setup
            }
        ),
        Err(AdmissionError::ActorAlreadyExists)
    );
    w.admit(
        ActorId(3),
        ActorSetup {
            controller: ControllerId(2),
            ..setup
        },
    )
    .unwrap();
}
