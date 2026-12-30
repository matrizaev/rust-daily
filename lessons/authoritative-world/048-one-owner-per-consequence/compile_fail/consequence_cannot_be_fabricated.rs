use rust_daily_lesson::{ActorId, CombatConsequence, CombatFact};
fn main() {
    let _forged = CombatConsequence(CombatFact::Defeated { actor: ActorId(1) });
}
