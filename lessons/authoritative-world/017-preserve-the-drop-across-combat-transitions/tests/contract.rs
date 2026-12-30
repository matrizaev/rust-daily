use rust_daily_lesson::*;
#[test]
fn each_target_keeps_its_drop_until_defeat() {
    for drop in [Some(Item::Hide), Some(Item::IronOre), None] {
        let mut w = World::default();
        for id in [1, 2, 3] {
            w.admit(
                ActorId(id),
                ActorSetup {
                    controller: ControllerId(id),
                    position: Position { x: 0, y: 0 },
                    health: 10.try_into().unwrap(),
                    attack_power: 6,
                    armor: 0,
                    exposed: false,
                    potential_drop: if id == 2 { drop } else { None },
                },
            )
            .unwrap();
        }
        let target = ActorId(2);
        w.submit(ControllerId(1), Intent::Attack { target })
            .unwrap();
        assert_eq!(
            w.life_of(target),
            Some(ActorLife::Alive {
                health: 4.try_into().unwrap(),
                potential_drop: drop
            })
        );
        w.submit(ControllerId(3), Intent::Attack { target })
            .unwrap();
        assert_eq!(w.life_of(target), Some(ActorLife::Dead { loot: drop }));
    }
}
