use crate::{
    core::pos::{BPos, CPos},
    utils::chunk_iter_centered,
};
use serde::Serialize;

#[derive(Debug, Clone)]
struct ShipwreckInfo {
    pub chests: &'static [(i32, i32, i32)],
    pub variant: u8,
}

const SHIPWRECK_INFOS: &[ShipwreckInfo] = &[
    ShipwreckInfo {
        chests: &[(5, 2, 6), (6, 4, 12)],
        variant: 0,
    },
    ShipwreckInfo {
        chests: &[(4, 2, 8)],
        variant: 1,
    },
    ShipwreckInfo {
        chests: &[(4, 2, 8), (5, 2, 18), (6, 4, 24)],
        variant: 2,
    },
    ShipwreckInfo {
        chests: &[(3, 2, 13), (6, 3, 8)],
        variant: 3,
    },
    ShipwreckInfo {
        chests: &[(5, 3, 8)],
        variant: 4,
    },
    ShipwreckInfo {
        chests: &[(3, 2, 24), (5, 3, 8), (6, 3, 19)],
        variant: 5,
    },
    ShipwreckInfo {
        chests: &[(2, 2, 12), (3, 5, 5)],
        variant: 6,
    },
    ShipwreckInfo {
        chests: &[(3, 5, 17), (4, 5, 8)],
        variant: 7,
    },
    ShipwreckInfo {
        chests: &[(2, 2, 24), (3, 5, 17), (4, 5, 8)],
        variant: 8,
    },
    ShipwreckInfo {
        chests: &[(4, 2, 9), (5, 2, 18), (6, 4, 24)],
        variant: 9,
    },
];

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct ShipwreckInfoOutput {
    cpos: CPos,
    variant: u8,
    rotation: u8,
}

fn get_chests(info: &ShipwreckInfo, chunk: CPos, rotation: u8) -> Vec<BPos> {
    let chunk_origin = chunk.to_bpos();
    let pivot = chunk_origin + BPos::new(4, 0, 15);

    info.chests
        .iter()
        .map(|(cx, cy, cz)| {
            let chest_pos = chunk_origin + BPos::new(*cx, *cy, *cz);
            chest_pos.rotate_around_y(&pivot, rotation)
        })
        .collect()
}

pub fn get_shipwreck_by_chest(chest_pos: BPos) -> Vec<ShipwreckInfoOutput> {
    let mid = chest_pos.to_cpos();
    let mut results = Vec::new();

    for chunk in chunk_iter_centered(&mid, 2) {
        for shipwreck_type in SHIPWRECK_INFOS.iter() {
            for rot in 0..4 {
                let expected = get_chests(shipwreck_type, chunk, rot);

                if expected
                    .iter()
                    .any(|pos| pos.x == chest_pos.x && pos.z == chest_pos.z)
                {
                    results.push(ShipwreckInfoOutput {
                        cpos: chunk,
                        rotation: rot,
                        variant: shipwreck_type.variant,
                    });
                }
            }
        }
    }

    results
}
