use serde::{Deserialize, Serialize};
use sqlx::{PgPool, query_scalar};

use crate::game_balance::INITIAL_ARMY_COUNT;

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq, Serialize, Deserialize)]
pub enum UnitType {
    #[serde(rename = "SWORD_TU")]
    Sword,
    #[serde(rename = "SPELL_TU")]
    Spell,
    #[serde(rename = "BODY_TU")]
    Body,
}

impl UnitType {
    pub const ALL: [Self; 3] = [Self::Sword, Self::Spell, Self::Body];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Sword => "SWORD_TU",
            Self::Spell => "SPELL_TU",
            Self::Body => "BODY_TU",
        }
    }

    pub fn display_name(self) -> &'static str {
        match self {
            Self::Sword => "Kiếm tu",
            Self::Spell => "Pháp tu",
            Self::Body => "Thể tu",
        }
    }

    pub fn from_code(value: &str) -> Option<Self> {
        match value {
            "SWORD_TU" => Some(Self::Sword),
            "SPELL_TU" => Some(Self::Spell),
            "BODY_TU" => Some(Self::Body),
            _ => None,
        }
    }

    pub fn counter_multiplier(self, defender: Self) -> f64 {
        match (self, defender) {
            (Self::Sword, Self::Spell) | (Self::Spell, Self::Body) | (Self::Body, Self::Sword) => {
                1.5
            }
            (Self::Sword, Self::Body) | (Self::Spell, Self::Sword) | (Self::Body, Self::Spell) => {
                0.75
            }
            _ => 1.0,
        }
    }
}

pub async fn seed_existing_rosters(db: &PgPool) -> Result<(), sqlx::Error> {
    let mut tx = db.begin().await?;
    let city_ids: Vec<i64> = query_scalar("SELECT id FROM cities ORDER BY id")
        .fetch_all(&mut *tx)
        .await?;

    for city_id in city_ids {
        for unit_type in UnitType::ALL {
            sqlx::query(
                "INSERT INTO army_units (city_id, unit_type, available_count)
                 VALUES ($1, $2, $3)
                 ON CONFLICT (city_id, unit_type) DO NOTHING",
            )
            .bind(city_id)
            .bind(unit_type.as_str())
            .bind(INITIAL_ARMY_COUNT)
            .execute(&mut *tx)
            .await?;
        }
    }

    tx.commit().await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unit_counters_follow_the_game_cycle() {
        assert_eq!(UnitType::Sword.counter_multiplier(UnitType::Spell), 1.5);
        assert_eq!(UnitType::Spell.counter_multiplier(UnitType::Body), 1.5);
        assert_eq!(UnitType::Body.counter_multiplier(UnitType::Sword), 1.5);
        assert_eq!(UnitType::Sword.counter_multiplier(UnitType::Body), 0.75);
    }
}
