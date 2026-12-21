use serde::{Deserialize, Serialize};

/// Coin denomination supported by the exact-coin economy (`ADR-007`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CoinType {
    Gold,
    Silver,
    Copper,
}

impl CoinType {
    pub const ALL: [CoinType; 3] = [CoinType::Gold, CoinType::Silver, CoinType::Copper];

    pub fn display_name(self) -> &'static str {
        match self {
            CoinType::Gold => "Złoto (Au)",
            CoinType::Silver => "Srebro (Ag)",
            CoinType::Copper => "Brąz (Cu)",
        }
    }

    pub fn symbol(self) -> &'static str {
        match self {
            CoinType::Gold => "Au",
            CoinType::Silver => "Ag",
            CoinType::Copper => "Cu",
        }
    }
}

/// Per-coin weight rules applied to `Backpack` used space (`GAME_RULES_REFERENCE §8`).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct CoinWeights {
    pub gold: f64,
    pub silver: f64,
    pub copper: f64,
}

impl Default for CoinWeights {
    fn default() -> Self {
        Self {
            gold: 0.005,
            silver: 0.004,
            copper: 0.01,
        }
    }
}

/// Character coin pouch (exact denominations, no automatic exchange per `ADR-007`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Wallet {
    pub gold: u32,
    pub silver: u32,
    pub copper: u32,
}

/// Exact-coin payment submitted when purchasing an item or creating a paid custom item.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Payment {
    #[serde(default)]
    pub gold: u32,
    #[serde(default)]
    pub silver: u32,
    #[serde(default)]
    pub copper: u32,
}

impl Payment {
    pub const ZERO: Self = Self {
        gold: 0,
        silver: 0,
        copper: 0,
    };

    pub const fn new(gold: u32, silver: u32, copper: u32) -> Self {
        Self {
            gold,
            silver,
            copper,
        }
    }

    pub const fn silver(silver: u32) -> Self {
        Self {
            gold: 0,
            silver,
            copper: 0,
        }
    }

    pub const fn is_zero(self) -> bool {
        self.gold == 0 && self.silver == 0 && self.copper == 0
    }
}

impl Wallet {
    pub const fn new(gold: u32, silver: u32, copper: u32) -> Self {
        Self {
            gold,
            silver,
            copper,
        }
    }

    pub const fn get(self, coin: CoinType) -> u32 {
        match coin {
            CoinType::Gold => self.gold,
            CoinType::Silver => self.silver,
            CoinType::Copper => self.copper,
        }
    }

    pub fn set(&mut self, coin: CoinType, amount: u32) {
        match coin {
            CoinType::Gold => self.gold = amount,
            CoinType::Silver => self.silver = amount,
            CoinType::Copper => self.copper = amount,
        }
    }

    /// Adjust a coin count by `delta`. Returns `false` if the result would drop below `0`.
    pub fn try_modify(&mut self, coin: CoinType, delta: i32) -> bool {
        let current = i64::from(self.get(coin));
        let next = current + i64::from(delta);
        if next < 0 || next > i64::from(u32::MAX) {
            return false;
        }
        self.set(coin, next as u32);
        true
    }

    /// Exact denomination check: requires `G >= c_G && S >= c_S && C >= c_C` (`ADR-007`).
    pub const fn can_afford(self, payment: Payment) -> bool {
        self.gold >= payment.gold && self.silver >= payment.silver && self.copper >= payment.copper
    }

    /// Deduct exact denominations if affordable.
    pub fn try_pay(&mut self, payment: Payment) -> bool {
        if !self.can_afford(payment) {
            return false;
        }
        self.gold -= payment.gold;
        self.silver -= payment.silver;
        self.copper -= payment.copper;
        true
    }

    /// Total coin weight carried in `Backpack`.
    pub fn weight(self, weights: CoinWeights) -> f64 {
        f64::from(self.gold) * weights.gold
            + f64::from(self.silver) * weights.silver
            + f64::from(self.copper) * weights.copper
    }
}
