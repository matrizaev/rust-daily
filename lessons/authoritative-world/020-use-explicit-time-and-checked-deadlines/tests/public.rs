use rust_daily_lesson::*;

#[test]
fn checks_behavior() {
    let mut world=World::default();
    let ctl=ControllerId(1);
    let actor=ActorId(1);
    let p=Position{x:0,y:0};
    let setup=ActorSetup{controller:ctl,position:p,health:20.try_into().unwrap(),attack_power:20,armor:0,exposed:false,potential_drop:Some(Item::Hide)};
    world.admit(actor,setup).unwrap();
    assert_eq!(world.now(),std::time::Duration::ZERO);
    world.admit(ActorId(2),ActorSetup{controller:ControllerId(2),armor:20,..setup}).unwrap();
    let a=Intent::Attack{target:ActorId(2)};
    world.submit(ctl,a).unwrap();
    assert_eq!(world.submit(ctl,a),Err(ActionError::CoolingDown));
    world.set_time(ATTACK_COOLDOWN);
    assert!(world.submit(ctl,a).is_ok());
}
