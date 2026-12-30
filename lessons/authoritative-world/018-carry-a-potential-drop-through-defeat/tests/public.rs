use rust_daily_lesson::*;

#[test]
fn checks_behavior() {
    let mut world=World::default();
    let ctl=ControllerId(1);
    let actor=ActorId(1);
    let p=Position{x:0,y:0};
    let setup=ActorSetup{controller:ctl,position:p,health:20.try_into().unwrap(),attack_power:20,armor:0,exposed:false,potential_drop:Some(Item::Hide)};
    world.admit(actor,setup).unwrap();
    world.admit(ActorId(2),ActorSetup{controller:ControllerId(2),..setup}).unwrap();
    world.submit(ctl,Intent::Attack{target:ActorId(2)}).unwrap();
    assert_eq!(world.life_of(ActorId(2)),Some(ActorLife::Dead{loot:Some(Item::Hide)}));
    assert!(world.inventory(actor).unwrap().is_empty());
}
