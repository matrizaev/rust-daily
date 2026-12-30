// Compile here to check what the parent module can read.
include!("../src/lib.rs");

#[test]
fn contract() {
    let mut w = World::default();
    let id = ActorId(2);
    let p = Position { x: -3, y: 7 };
    assert_eq!(w.position(id), None);
    w.admit(
        id,
        ActorSetup {
            controller: ControllerId(1),
            health: 10.try_into().unwrap(),
            attack_power: 3,
            position: p,
        },
    )
    .unwrap();
    assert_eq!(w.position(id), Some(p));
    assert_eq!(w.health(id), Some(10));
    let actor: &world::Actor = w.actor(id).unwrap();
    assert_eq!(actor.position, p);
    assert_eq!(actor.life, ActorLife::Alive(10.try_into().unwrap()));
}
