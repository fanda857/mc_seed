use crate::{
    core::pos::{BPos, CPos},
    utils::chunk_iter_centered,
};
use serde::Serialize;

#[derive(Debug, Clone)]
pub struct PortalInfo {
    pub bbox: (i32, i32, i32),
    pub chest: (i32, i32, i32),
    pub variant: u8,
    pub giant: bool,
}

const PORTAL_INFOS: &[PortalInfo] = &[
    PortalInfo {
        bbox: (11, 17, 16),
        chest: (4, 3, 3),
        variant: 0,
        giant: true,
    },
    PortalInfo {
        bbox: (11, 16, 16),
        chest: (9, 1, 9),
        variant: 1,
        giant: true,
    },
    PortalInfo {
        bbox: (16, 16, 16),
        chest: (9, 2, 3),
        variant: 2,
        giant: true,
    },
    PortalInfo {
        bbox: (6, 10, 6),
        chest: (2, 2, 0),
        variant: 0,
        giant: false,
    },
    PortalInfo {
        bbox: (9, 12, 9),
        chest: (8, 2, 6),
        variant: 1,
        giant: false,
    },
    PortalInfo {
        bbox: (8, 9, 9),
        chest: (3, 3, 6),
        variant: 2,
        giant: false,
    },
    PortalInfo {
        bbox: (8, 9, 9),
        chest: (3, 3, 2),
        variant: 3,
        giant: false,
    },
    PortalInfo {
        bbox: (10, 10, 7),
        chest: (4, 3, 2),
        variant: 4,
        giant: false,
    },
    PortalInfo {
        bbox: (5, 7, 7),
        chest: (1, 1, 4),
        variant: 5,
        giant: false,
    },
    PortalInfo {
        bbox: (9, 7, 9),
        chest: (0, 1, 2),
        variant: 6,
        giant: false,
    },
    PortalInfo {
        bbox: (14, 9, 9),
        chest: (4, 4, 2),
        variant: 7,
        giant: false,
    },
    PortalInfo {
        bbox: (10, 8, 9),
        chest: (4, 1, 0),
        variant: 8,
        giant: false,
    },
    PortalInfo {
        bbox: (12, 8, 10),
        chest: (2, 1, 7),
        variant: 9,
        giant: false,
    },
];

#[derive(Debug, Clone, Serialize)]
pub struct PortalInfoOutput {
    pub cpos: CPos,
    pub giant: bool,
    pub variant: u8,
    pub rotation: u8,
    pub mirror: bool,
}

pub fn get_chest(info: &PortalInfo, chunk: CPos, rotation: u8, mirror: bool) -> BPos {
    let chunk_origin = chunk.to_bpos();
    let pivot = chunk_origin + BPos::new(info.bbox.0 / 2, 0, info.bbox.2 / 2);
    let mut chest_pos = chunk_origin + BPos::new(info.chest.0, info.chest.1, info.chest.2);

    if mirror {
        chest_pos = chest_pos.mirror_against(&chunk_origin, 0);
    }

    chest_pos.rotate_around_y(&pivot, rotation)
}

#[derive(Debug, Clone)]
pub struct RpVariant {
    variant: u8,
    giant: bool,
}

impl RpVariant {
    pub const fn new(variant: u8, giant: bool) -> Self {
        Self {
            variant: variant - 1,
            giant,
        }
    }
}

pub fn all_portal_chest_offsets(
    variant: &Option<RpVariant>,
    rotation: Option<u8>,
    mirror: Option<bool>,
) -> Vec<(i32, i32)> {
    let all_variants: Vec<&PortalInfo> = variant.as_ref().map_or_else(
        || PORTAL_INFOS.iter().collect::<Vec<_>>(),
        |v| {
            PORTAL_INFOS
                .iter()
                .filter(|info| info.variant == v.variant && info.giant == v.giant)
                .collect::<Vec<_>>()
        },
    );
    let all_rotations: Vec<u8> = rotation.map_or_else(|| vec![0, 1, 2, 3], |r| vec![r]);
    let all_mirrors: Vec<bool> = mirror.map_or_else(|| vec![false, true], |m| vec![m]);

    let mut results: Vec<(i32, i32)> = vec![];

    for chunk in chunk_iter_centered(&CPos::new(0, 0), 1) {
        for portal_type in all_variants.iter() {
            for &mirror in all_mirrors.iter() {
                for &rot in all_rotations.iter() {
                    let offset = get_chest(portal_type, chunk, rot, mirror);
                    results.push((offset.x % 16, offset.z % 16));
                }
            }
        }
    }
    results
}

pub fn get_portal_by_chest(chest_pos: BPos) -> Vec<PortalInfoOutput> {
    let mid = chest_pos.to_cpos();
    let mut results = Vec::new();

    for chunk in chunk_iter_centered(&mid, 2) {
        for portal_type in PORTAL_INFOS.iter() {
            for &mirror in &[false, true] {
                for rot in 0..4 {
                    let expected = get_chest(portal_type, chunk, rot, mirror);

                    if expected.x == chest_pos.x && expected.z == chest_pos.z {
                        results.push(PortalInfoOutput {
                            cpos: chunk,
                            rotation: rot,
                            mirror,
                            variant: portal_type.variant,
                            giant: portal_type.giant,
                        });
                    }
                }
            }
        }
    }

    results
}
