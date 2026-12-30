use rust_daily_lesson::*;

#[test]
fn checks_behavior() {
    let mut world=World::default();
    let ctl=ControllerId(1);
    let actor=ActorId(1);
    let p=Position{x:0,y:0};
    let setup=ActorSetup{controller:ctl,position:p,health:20.try_into().unwrap(),attack_power:20,armor:0,exposed:false,potential_drop:Some(Item::Hide)};
    world.admit(actor,setup).unwrap();
    let to=Position{x:4,y:0};
    assert_eq!(world.create_route_request(ctl,p),Err(RouteRequestError::AlreadyThere));
    let request=world.create_route_request(ctl,to).unwrap();
    world.submit(ctl, Intent::Move{destination:Position{x:2,y:0}}).unwrap();
    drop(world);
    assert_eq!((request.actor(),request.origin(),request.destination()),(actor,p,to));
    let result:RouteResult=request.finish(vec![to]);
    drop(result);
}
