use super::Tool;
use crate::{
    inventory,
    town::{Map, Object},
    town_fauna::{self as fauna, Animal},
    town_harvest as harvest,
};
use bevy::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Order {
    Hunt,
    Tame,
    Slaughter,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Mark {
    pub id: u64,
    pub order: Order,
}

pub(crate) fn unstarted(sequence: &u64) -> bool {
    *sequence == 0
}

fn tile(position: Vec3) -> IVec2 {
    position.xz().floor().as_ivec2()
}

pub(crate) fn prey(object: &Object) -> bool {
    fauna::creature(object) && object.elevation == 0.
}

pub(crate) fn herd_eligible(animal: &Animal, order: Order) -> bool {
    !animal.hitched
        && animal.tether.is_none()
        && match order {
            Order::Hunt | Order::Tame => !animal.kind.domestic() && !animal.tamed,
            Order::Slaughter => animal.kind.domestic() || animal.tamed,
        }
}

pub(crate) fn paint(m: &mut Map, tool: Tool, lo: [i32; 2], hi: [i32; 2]) -> usize {
    let order = match tool {
        Tool::Hunt => Some(Order::Hunt),
        Tool::Tame => Some(Order::Tame),
        Tool::Slaughter => Some(Order::Slaughter),
        Tool::Cancel => None,
        _ => return 0,
    };
    let contains = |at: IVec2| (lo[0]..=hi[0]).contains(&at.x) && (lo[1]..=hi[1]).contains(&at.y);
    let ridden = fauna::ridden(m);
    let herd = &mut m.colony.fauna;
    let mut count = 0;
    let mut change = |mark: &mut Option<Mark>| {
        if mark.as_ref().map(|m| m.order) != order {
            *mark = order.map(|order| {
                herd.next_order += 1;
                Mark {
                    id: herd.next_order,
                    order,
                }
            });
            count += 1;
        }
    };
    for (index, animal) in herd.animals.iter_mut().enumerate() {
        if contains(tile(animal.position))
            && order.is_none_or(|order| ridden != Some(index) && herd_eligible(animal, order))
        {
            change(&mut animal.order);
        }
    }
    for object in &mut m.objects {
        if contains(object.pos())
            && (order.is_none() || (order == Some(Order::Hunt) && prey(object)))
        {
            change(&mut object.animal_order);
        }
    }
    count
}

pub(crate) fn jobs(m: &Map) -> impl Iterator<Item = (Mark, IVec2)> + '_ {
    m.colony
        .fauna
        .animals
        .iter()
        .enumerate()
        .filter_map(|(index, animal)| {
            let mark = animal.order?;
            (fauna::ridden(m) != Some(index) && herd_eligible(animal, mark.order))
                .then(|| (mark, tile(animal.position)))
        })
        .chain(
            m.objects
                .iter()
                .filter_map(|object| prey(object).then_some((object.animal_order?, object.pos()))),
        )
}

pub(crate) fn marks(m: &Map) -> Vec<([i32; 2], Tool)> {
    jobs(m)
        .map(|(mark, at)| {
            let tool = match mark.order {
                Order::Hunt => Tool::Hunt,
                Order::Tame => Tool::Tame,
                Order::Slaughter => Tool::Slaughter,
            };
            (at.to_array(), tool)
        })
        .collect()
}

pub(crate) fn finish(m: &mut Map, id: u64) -> (bool, Option<usize>) {
    if let Some(index) = m
        .colony
        .fauna
        .animals
        .iter()
        .enumerate()
        .position(|(index, animal)| {
            fauna::ridden(m) != Some(index)
                && animal
                    .order
                    .is_some_and(|mark| mark.id == id && herd_eligible(animal, mark.order))
        })
    {
        let animal = &mut m.colony.fauna.animals[index];
        if animal.order.unwrap().order == Order::Tame {
            animal.order = None;
            animal.tamed = true;
            return (true, None);
        }
        let cause = if animal.order.unwrap().order == Order::Slaughter {
            fauna::death::Cause::Slaughter
        } else {
            fauna::death::Cause::Hunted
        };
        let animal = fauna::death::remove(m, index, cause);
        let qty = fauna::life::meat(&animal) as u16;
        harvest::product(m, animal.position, inventory::MEAT, qty, 0);
        harvest::hunting_extras(m, animal.position, Some(animal.kind));
        return (true, None);
    }
    if let Some(index) = m
        .objects
        .iter()
        .position(|object| prey(object) && object.animal_order.is_some_and(|mark| mark.id == id && mark.order == Order::Hunt))
    {
        let object = &mut m.objects[index];
        object.animal_order = None;
        harvest::wild_products(m, index);
        return (true, Some(index));
    }
    (false, None)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::town_fauna::Kind;

    #[test]
    fn saved_hunt_follows_animal_and_cancel_clears_current_mark() {
        let mut map = Map::blank(24);
        map.colony
            .fauna
            .animals
            .push(fauna::new_animal(Kind::Deer, 0, Vec3::ZERO, 0., 0.));
        assert_eq!(paint(&mut map, Tool::Hunt, [0, 0], [0, 0]), 1);
        let mut map = serde_json::from_str::<Map>(&serde_json::to_string(&map).unwrap()).unwrap();
        map.colony.fauna.animals[0].position.x = 3.5;
        assert_eq!(marks(&map), vec![([3, 0], Tool::Hunt)]);
        assert_eq!(paint(&mut map, Tool::Cancel, [3, 0], [3, 0]), 1);
        assert!(marks(&map).is_empty());
    }

    #[test]
    fn tamed_game_can_be_slaughtered_for_haulable_food() {
        let mut map = Map::blank(24);
        map.colony
            .fauna
            .animals
            .push(fauna::new_animal(Kind::Turkey, 0, Vec3::ZERO, 0., 0.));
        assert_eq!(paint(&mut map, Tool::Tame, [0, 0], [0, 0]), 1);
        let id = jobs(&map).next().unwrap().0.id;
        assert_eq!(finish(&mut map, id), (true, None));
        assert_eq!(paint(&mut map, Tool::Slaughter, [0, 0], [0, 0]), 1);
        let id = jobs(&map).next().unwrap().0.id;
        assert_eq!(finish(&mut map, id), (true, None));
        assert!(map.colony.fauna.animals.is_empty());
        assert!(
            map.drops
                .iter()
                .any(|drop| drop.loot.item == inventory::MEAT && drop.loot.qty == 4)
        );
    }
}
