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
pub const GATHER_SECONDS_PER_100_RESOURCES: f64 = 60.0;
pub const MIN_GATHER_DURATION_SECONDS: i64 = 10;
pub const HUNT_DURATION_SECONDS: i64 = 30;
pub const BEAST_RESPAWN_SECONDS: i64 = 3600;
pub const MINE_CAPACITY: f64 = 1000.0;
pub const MINE_REGEN_PER_HOUR: f64 = 100.0;
pub const HUNT_WIN_WOUNDED_RATE: f64 = 0.10;
pub const HUNT_LOSS_WOUNDED_RATE: f64 = 0.30;
pub const HOSPITAL_BASE_HEAL_SECONDS: i64 = 600;
pub const HOSPITAL_HEAL_REDUCTION_PER_LEVEL: f64 = 0.05;
pub const MIN_HOSPITAL_HEAL_SECONDS: i64 = 60;
pub const MARKET_FEE_RATE: f64 = 0.05;
pub const MAX_TRAINING_BATCH: i32 = 100;
pub const TRAINING_DURATION_PER_UNIT_SECONDS: i64 = 10;
pub const TRAINING_LINH_COC_PER_UNIT: f64 = 10.0;
pub const TRAINING_LINH_MOC_PER_UNIT: f64 = 5.0;
pub const HERO_RECRUITMENT_COST_LINH_THACH: f64 = 100.0;
pub const MAX_HERO_COUNT: i64 = 10;
pub const HERO_EXPEDITION_BONUS: f64 = 0.10;
pub const SPIRIT_BEAST_EXPEDITION_BONUS_PER_LEVEL: f64 = 0.02;
pub const MAX_RESEARCH_LEVEL: i32 = MAX_BUILDING_LEVEL;
pub const RESEARCH_START_LEVEL: i32 = 0;
pub const RESEARCH_BONUS_PER_LEVEL: f64 = 0.05;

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

pub fn gathering_capacity_multiplier(research_level: i32) -> f64 {
    1.0 + f64::from((research_level - RESEARCH_START_LEVEL).max(0)) * RESEARCH_BONUS_PER_LEVEL
}

pub fn unit_power_multiplier(research_level: i32) -> f64 {
    1.0 + f64::from((research_level - RESEARCH_START_LEVEL).max(0)) * RESEARCH_BONUS_PER_LEVEL
}

pub fn expedition_companion_multiplier(has_hero: bool, spirit_beast_level: Option<i32>) -> f64 {
    let hero_bonus = if has_hero { HERO_EXPEDITION_BONUS } else { 0.0 };
    let spirit_beast_bonus = f64::from(spirit_beast_level.unwrap_or_default().clamp(0, 10))
        * SPIRIT_BEAST_EXPEDITION_BONUS_PER_LEVEL;
    1.0 + hero_bonus + spirit_beast_bonus
}

pub fn research_upgrade_plan(target_level: i32) -> Option<UpgradePlan> {
    if !(1..=MAX_RESEARCH_LEVEL).contains(&target_level) {
        return None;
    }

    Some(upgrade_plan_for_level(target_level))
}

pub fn building_upgrade_plan(target_level: i32) -> Option<UpgradePlan> {
    if !(2..=MAX_BUILDING_LEVEL).contains(&target_level) {
        return None;
    }

    Some(upgrade_plan_for_level(target_level))
}

fn upgrade_plan_for_level(target_level: i32) -> UpgradePlan {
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

    UpgradePlan {
        costs,
        duration_seconds: BASE_UPGRADE_DURATION_SECONDS * level.pow(2),
    }
}

pub fn travel_seconds(distance: f64, speed_tiles_per_hour: f64) -> i64 {
    ((distance / speed_tiles_per_hour) * 3600.0)
        .ceil()
        .max(MIN_TRAVEL_SECONDS as f64) as i64
}

pub fn gathering_duration_seconds(quantity: f64, troop_count: i64, mine_level: i32) -> i64 {
    let duration = quantity * GATHER_SECONDS_PER_100_RESOURCES
        / (troop_count as f64 * CARRY_CAPACITY_PER_UNIT * f64::from(mine_level));
    duration.ceil().max(MIN_GATHER_DURATION_SECONDS as f64) as i64
}

pub fn hospital_heal_seconds(hospital_level: i32) -> i64 {
    let level = hospital_level.clamp(1, MAX_BUILDING_LEVEL);
    let reduction = f64::from(level - 1) * HOSPITAL_HEAL_REDUCTION_PER_LEVEL;
    (HOSPITAL_BASE_HEAL_SECONDS as f64 * (1.0 - reduction))
        .ceil()
        .max(MIN_HOSPITAL_HEAL_SECONDS as f64) as i64
}

pub fn wounded_troop_count(troop_count: i64, hunt_won: bool) -> i64 {
    if troop_count <= 0 {
        return 0;
    }

    let rate = if hunt_won {
        HUNT_WIN_WOUNDED_RATE
    } else {
        HUNT_LOSS_WOUNDED_RATE
    };
    ((troop_count as f64 * rate).ceil() as i64).min(troop_count)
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
    fn research_bonuses_scale_by_five_percent_per_level() {
        assert_eq!(gathering_capacity_multiplier(0), 1.0);
        assert_eq!(unit_power_multiplier(0), 1.0);
        assert!((gathering_capacity_multiplier(1) - 1.05).abs() < f64::EPSILON);
        assert!((unit_power_multiplier(1) - 1.05).abs() < f64::EPSILON);
        assert!((gathering_capacity_multiplier(10) - 1.5).abs() < f64::EPSILON);
        assert!((unit_power_multiplier(10) - 1.5).abs() < f64::EPSILON);
    }

    #[test]
    fn expedition_companions_add_configured_bonuses() {
        assert!((expedition_companion_multiplier(false, None) - 1.0).abs() < 1e-12);
        assert!((expedition_companion_multiplier(true, None) - 1.1).abs() < 1e-12);
        assert!((expedition_companion_multiplier(false, Some(5)) - 1.1).abs() < 1e-12);
        assert!((expedition_companion_multiplier(true, Some(5)) - 1.2).abs() < 1e-12);
    }

    #[test]
    fn research_upgrade_plan_uses_building_costs_and_level_range() {
        let first = research_upgrade_plan(1).expect("first research level should be valid");
        assert_eq!(first.duration_seconds, 30);
        assert_eq!(first.costs[0].amount, 25.0);
        assert_eq!(first.costs[1].amount, 20.0);
        assert!(research_upgrade_plan(0).is_none());
        assert!(research_upgrade_plan(MAX_RESEARCH_LEVEL + 1).is_none());
    }

    #[test]
    fn march_has_a_minimum_travel_time() {
        assert_eq!(
            travel_seconds(0.0, SWORD_SPEED_TILES_PER_HOUR),
            MIN_TRAVEL_SECONDS
        );
        assert_eq!(travel_seconds(10.0, SWORD_SPEED_TILES_PER_HOUR), 15);
    }

    #[test]
    fn mining_time_scales_with_quantity_troops_and_mine_level() {
        assert_eq!(gathering_duration_seconds(100.0, 1, 1), 60);
        assert_eq!(gathering_duration_seconds(50.0, 1, 1), 30);
        assert_eq!(gathering_duration_seconds(100.0, 1, 2), 30);
        assert_eq!(gathering_duration_seconds(1.0, 1, 10), 10);
    }

    #[test]
    fn hospital_level_reduces_recovery_time() {
        assert_eq!(hospital_heal_seconds(1), 600);
        assert_eq!(hospital_heal_seconds(10), 330);
        assert_eq!(hospital_heal_seconds(99), hospital_heal_seconds(10));
    }

    #[test]
    fn hunt_wounds_are_nonlethal_and_scale_with_outcome() {
        assert_eq!(wounded_troop_count(20, true), 2);
        assert_eq!(wounded_troop_count(20, false), 6);
        assert_eq!(wounded_troop_count(1, true), 1);
        assert_eq!(wounded_troop_count(0, false), 0);
    }
}
