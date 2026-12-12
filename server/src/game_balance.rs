pub const MAP_SIZE: i32 = 200;
pub const MAX_BUILDING_LEVEL: i32 = 10;
pub const MAP_VIEW_RADIUS: f64 = 50.0;
pub const MAP_NODE_LIST_LIMIT: i64 = 50;
pub const MAP_NODE_SPACING: i32 = 20;
pub const BEAST_NODE_OFFSET: i32 = 10;

pub const INITIAL_ARMY_COUNT: i32 = 20;
pub const CARRY_CAPACITY_PER_UNIT: f64 = 100.0;
pub const UNIT_POWER: i32 = 10;
pub const BEAST_POWER_PER_LEVEL: i32 = 100;
pub const BEAST_REWARD_PER_LEVEL: f64 = 10.0;
pub const SWORD_SPEED_TILES_PER_HOUR: f64 = 3600.0;
pub const SPELL_SPEED_TILES_PER_HOUR: f64 = 4200.0;
pub const BODY_SPEED_TILES_PER_HOUR: f64 = 3000.0;
pub const MIN_TRAVEL_SECONDS: i64 = 15;
pub const GATHER_DURATION_SECONDS: i64 = 60;
pub const HUNT_DURATION_SECONDS: i64 = 30;
pub const BEAST_RESPAWN_SECONDS: i64 = 3600;
pub const MINE_CAPACITY: f64 = 1000.0;
pub const MINE_REGEN_PER_HOUR: f64 = 100.0;
pub const MARKET_FEE_RATE: f64 = 0.05;
pub const MAX_TRAINING_BATCH: i32 = 100;
pub const TRAINING_DURATION_PER_UNIT_SECONDS: i64 = 10;
pub const TRAINING_LINH_COC_PER_UNIT: f64 = 10.0;
pub const TRAINING_LINH_MOC_PER_UNIT: f64 = 5.0;

const BASE_UPGRADE_DURATION_SECONDS: i64 = 30;

pub struct ResourceCost {
    pub resource_type: &'static str,
    pub amount: f64,
}

pub struct UpgradePlan {
    pub costs: Vec<ResourceCost>,
    pub duration_seconds: i64,
}

pub struct TrainingPlan {
    pub costs: Vec<ResourceCost>,
    pub duration_seconds: i64,
}

pub fn army_training_plan(unit_count: i32) -> Option<TrainingPlan> {
    if !(1..=MAX_TRAINING_BATCH).contains(&unit_count) {
        return None;
    }

    let count = f64::from(unit_count);
    Some(TrainingPlan {
        costs: vec![
            ResourceCost {
                resource_type: "LINH_COC",
                amount: TRAINING_LINH_COC_PER_UNIT * count,
            },
            ResourceCost {
                resource_type: "LINH_MOC",
                amount: TRAINING_LINH_MOC_PER_UNIT * count,
            },
        ],
        duration_seconds: TRAINING_DURATION_PER_UNIT_SECONDS * i64::from(unit_count),
    })
}

pub fn building_upgrade_plan(target_level: i32) -> Option<UpgradePlan> {
    if !(2..=MAX_BUILDING_LEVEL).contains(&target_level) {
        return None;
    }

    let level = i64::from(target_level);
    let mut costs = vec![
        ResourceCost {
            resource_type: "LINH_COC",
            amount: (25 * level.pow(2)) as f64,
        },
        ResourceCost {
            resource_type: "LINH_MOC",
            amount: (20 * level.pow(2)) as f64,
        },
    ];

    if target_level >= 5 {
        let level_above_four = i64::from(target_level - 4);
        costs.push(ResourceCost {
            resource_type: "QUANG_THIET",
            amount: (50 * level_above_four.pow(2)) as f64,
        });
    }

    if target_level >= 7 {
        let level_above_six = i64::from(target_level - 6);
        costs.push(ResourceCost {
            resource_type: "LINH_THACH",
            amount: (25 * level_above_six.pow(2)) as f64,
        });
    }

    if target_level >= 9 {
        let level_above_eight = i64::from(target_level - 8);
        costs.push(ResourceCost {
            resource_type: "TINH_THE",
            amount: (10 * level_above_eight.pow(2)) as f64,
        });
    }

    Some(UpgradePlan {
        costs,
        duration_seconds: BASE_UPGRADE_DURATION_SECONDS * level.pow(2),
    })
}

pub fn travel_seconds(distance: f64, speed_tiles_per_hour: f64) -> i64 {
    ((distance / speed_tiles_per_hour) * 3600.0)
        .ceil()
        .max(MIN_TRAVEL_SECONDS as f64) as i64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn early_upgrade_uses_basic_resources() {
        let plan = building_upgrade_plan(2).expect("level 2 should be valid");

        assert_eq!(plan.duration_seconds, 120);
        assert_eq!(plan.costs.len(), 2);
        assert_eq!(plan.costs[0].resource_type, "LINH_COC");
        assert_eq!(plan.costs[0].amount, 100.0);
        assert_eq!(plan.costs[1].resource_type, "LINH_MOC");
        assert_eq!(plan.costs[1].amount, 80.0);
    }

    #[test]
    fn advanced_resources_are_required_at_higher_levels() {
        let plan = building_upgrade_plan(9).expect("level 9 should be valid");

        assert_eq!(plan.costs.len(), 5);
        assert_eq!(plan.costs[2].resource_type, "QUANG_THIET");
        assert_eq!(plan.costs[3].resource_type, "LINH_THACH");
        assert_eq!(plan.costs[4].resource_type, "TINH_THE");
    }

    #[test]
    fn plan_rejects_levels_outside_upgrade_range() {
        assert!(building_upgrade_plan(1).is_none());
        assert!(building_upgrade_plan(MAX_BUILDING_LEVEL + 1).is_none());
    }

    #[test]
    fn training_plan_scales_cost_and_duration_with_batch_size() {
        let plan = army_training_plan(10).expect("a 10-unit batch should be valid");

        assert_eq!(plan.duration_seconds, 100);
        assert_eq!(plan.costs.len(), 2);
        assert_eq!(plan.costs[0].resource_type, "LINH_COC");
        assert_eq!(plan.costs[0].amount, 100.0);
        assert_eq!(plan.costs[1].resource_type, "LINH_MOC");
        assert_eq!(plan.costs[1].amount, 50.0);
    }

    #[test]
    fn training_plan_rejects_empty_or_oversized_batches() {
        assert!(army_training_plan(0).is_none());
        assert!(army_training_plan(-1).is_none());
        assert!(army_training_plan(MAX_TRAINING_BATCH + 1).is_none());
    }

    #[test]
    fn march_has_a_minimum_travel_time() {
        assert_eq!(
            travel_seconds(0.0, SWORD_SPEED_TILES_PER_HOUR),
            MIN_TRAVEL_SECONDS
        );
        assert_eq!(travel_seconds(10.0, SWORD_SPEED_TILES_PER_HOUR), 15);
    }
}
