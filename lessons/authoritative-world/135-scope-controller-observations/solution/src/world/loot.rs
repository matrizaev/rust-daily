use super::{AuthorityError, World};
use crate::{ActorId, ActorLife, ControllerId, Item};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LootError {
    UnknownController,
    NotExternal,
    UnknownCollector(ActorId),
    UnknownTarget(ActorId),
    CollectorDefeated,
    TargetAlive,
    OutOfRange,
    NoLoot,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LootCollected {
    pub collector: ActorId,
    pub defeated: ActorId,
    pub item: Item,
}

impl World {
    pub fn inventory(&self, actor: ActorId) -> Option<&[Item]> {
        self.actors
            .get(&actor)
            .map(|actor| actor.inventory.as_slice())
    }

    fn claim_loot(
        &mut self,
        collector: ActorId,
        defeated: ActorId,
    ) -> Result<LootCollected, LootError> {
        // A living collector cannot also be the defeated target.
        if collector == defeated {
            return match self.actors.get(&collector) {
                Some(actor) if !actor.life.is_alive() => Err(LootError::CollectorDefeated),
                Some(_) => Err(LootError::TargetAlive),
                None => Err(LootError::UnknownCollector(collector)),
            };
        }
        let [looter, corpse] = self.actors.get_disjoint_mut([&collector, &defeated]);
        let looter = looter.ok_or(LootError::UnknownCollector(collector))?;
        if !looter.life.is_alive() {
            return Err(LootError::CollectorDefeated);
        }
        let corpse = corpse.ok_or(LootError::UnknownTarget(defeated))?;
        let ActorLife::Dead { loot } = &mut corpse.life else {
            return Err(LootError::TargetAlive);
        };
        if looter.position.distance(corpse.position) > 1 {
            return Err(LootError::OutOfRange);
        }
        let item = loot.take().ok_or(LootError::NoLoot)?;
        looter.inventory.push(item);
        Ok(LootCollected {
            collector,
            defeated,
            item,
        })
    }
}

impl World {
    pub fn collect_loot(
        &mut self,
        controller: ControllerId,
        defeated: ActorId,
    ) -> Result<LootCollected, LootError> {
        let collector = self.external_actor(controller)?;
        self.claim_loot(collector, defeated)
    }
}

impl From<AuthorityError> for LootError {
    fn from(error: AuthorityError) -> Self {
        match error {
            AuthorityError::UnknownController => Self::UnknownController,
            AuthorityError::NotExternal => Self::NotExternal,
        }
    }
}
