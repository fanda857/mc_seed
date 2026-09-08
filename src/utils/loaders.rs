use crate::core::seed::StructureSeed;

pub enum LoaderMode {
    WorldSeed,
    StructureSeedAll,
    StructureSeedRandom,
}

pub fn file_loader(path: &str, mode: LoaderMode) -> Result<Vec<i64>, std::io::Error> {
    let content = std::fs::read_to_string(path)?;
    let mut seeds = Vec::new();
    for line in content.lines() {
        if let Ok(seed) = line.trim().parse::<i64>() {
            seeds.push(seed);
        }
    }
    match mode {
        LoaderMode::WorldSeed => {}
        LoaderMode::StructureSeedAll => {
            seeds = seeds
                .into_iter()
                .flat_map(StructureSeed::to_worldseeds)
                .collect();
        }
        LoaderMode::StructureSeedRandom => {
            seeds = seeds
                .into_iter()
                .flat_map(StructureSeed::to_random_worldseeds)
                .collect();
        }
    }
    Ok(seeds)
}
