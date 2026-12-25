//! Auto-generated Broker Mod CardSpecs & Upgrade deltas (117 single-player cards).
//! Ground truth: `StS2-miko-mod/Broker/BrokerCode/Cards/*.cs`.

use crate::cards::types::{CardKeywords, CardRarity, CardSpec, CardUpgradeDelta};
use sts2_core::cards::{CardId, CardType, TargetType};

#[must_use]
pub const fn strike_broker() -> CardSpec {
    CardSpec {
        id: CardId::StrikeBroker,
        name: "STRIKE_BROKER",
        cost: 1,
        card_type: CardType::Attack,
        target_type: TargetType::Enemy,
        rarity: CardRarity::Basic,
        base_damage: 6,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn defend_broker() -> CardSpec {
    CardSpec {
        id: CardId::DefendBroker,
        name: "DEFEND_BROKER",
        cost: 1,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Basic,
        base_damage: 0,
        base_block: 5,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn junk_dagger() -> CardSpec {
    CardSpec {
        id: CardId::JunkDagger,
        name: "JUNK_DAGGER",
        cost: 1,
        card_type: CardType::Attack,
        target_type: TargetType::Enemy,
        rarity: CardRarity::Basic,
        base_damage: 12,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn tattered_shield() -> CardSpec {
    CardSpec {
        id: CardId::TatteredShield,
        name: "TATTERED_SHIELD",
        cost: 1,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Basic,
        base_damage: 0,
        base_block: 13,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn broker_curse() -> CardSpec {
    CardSpec {
        id: CardId::BrokerCurse,
        name: "BROKER_CURSE",
        cost: -1,
        card_type: CardType::Curse,
        target_type: TargetType::None,
        rarity: CardRarity::Curse,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::UNPLAYABLE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn keep_strike() -> CardSpec {
    CardSpec {
        id: CardId::KeepStrike,
        name: "KEEP_STRIKE",
        cost: 1,
        card_type: CardType::Attack,
        target_type: TargetType::Enemy,
        rarity: CardRarity::Common,
        base_damage: 10,
        base_block: 0,
        keywords: CardKeywords::RETAIN,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn saw_blade() -> CardSpec {
    CardSpec {
        id: CardId::SawBlade,
        name: "SAW_BLADE",
        cost: 2,
        card_type: CardType::Attack,
        target_type: TargetType::Enemy,
        rarity: CardRarity::Common,
        base_damage: 13,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn swing_bell() -> CardSpec {
    CardSpec {
        id: CardId::SwingBell,
        name: "SWING_BELL",
        cost: 1,
        card_type: CardType::Attack,
        target_type: TargetType::AllEnemies,
        rarity: CardRarity::Common,
        base_damage: 12,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn glass_knife() -> CardSpec {
    CardSpec {
        id: CardId::GlassKnife,
        name: "GLASS_KNIFE",
        cost: 0,
        card_type: CardType::Attack,
        target_type: TargetType::Enemy,
        rarity: CardRarity::Common,
        base_damage: 13,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn mass_seizure() -> CardSpec {
    CardSpec {
        id: CardId::MassSeizure,
        name: "MASS_SEIZURE",
        cost: 2,
        card_type: CardType::Attack,
        target_type: TargetType::AllEnemies,
        rarity: CardRarity::Common,
        base_damage: 11,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn stock_sort() -> CardSpec {
    CardSpec {
        id: CardId::StockSort,
        name: "STOCK_SORT",
        cost: 1,
        card_type: CardType::Skill,
        target_type: TargetType::Enemy,
        rarity: CardRarity::Common,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::EXHAUST,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn restock() -> CardSpec {
    CardSpec {
        id: CardId::Restock,
        name: "RESTOCK",
        cost: 2,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Common,
        base_damage: 0,
        base_block: 12,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn shakedown() -> CardSpec {
    CardSpec {
        id: CardId::Shakedown,
        name: "SHAKEDOWN",
        cost: 1,
        card_type: CardType::Attack,
        target_type: TargetType::Enemy,
        rarity: CardRarity::Common,
        base_damage: 7,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn cash_out() -> CardSpec {
    CardSpec {
        id: CardId::CashOut,
        name: "CASH_OUT",
        cost: 0,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Common,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn black_deal() -> CardSpec {
    CardSpec {
        id: CardId::BlackDeal,
        name: "BLACK_DEAL",
        cost: 1,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Common,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn loan_strike() -> CardSpec {
    CardSpec {
        id: CardId::LoanStrike,
        name: "LOAN_STRIKE",
        cost: 2,
        card_type: CardType::Attack,
        target_type: TargetType::Enemy,
        rarity: CardRarity::Common,
        base_damage: 15,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn installment() -> CardSpec {
    CardSpec {
        id: CardId::Installment,
        name: "INSTALLMENT",
        cost: 2,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Common,
        base_damage: 0,
        base_block: 5,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn hush_money() -> CardSpec {
    CardSpec {
        id: CardId::HushMoney,
        name: "HUSH_MONEY",
        cost: 2,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Uncommon,
        base_damage: 0,
        base_block: 8,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn quick_rush() -> CardSpec {
    CardSpec {
        id: CardId::QuickRush,
        name: "QUICK_RUSH",
        cost: 0,
        card_type: CardType::Attack,
        target_type: TargetType::Enemy,
        rarity: CardRarity::Common,
        base_damage: 3,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn stop_loss() -> CardSpec {
    CardSpec {
        id: CardId::StopLoss,
        name: "STOP_LOSS",
        cost: 1,
        card_type: CardType::Attack,
        target_type: TargetType::Enemy,
        rarity: CardRarity::Common,
        base_damage: 9,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn ward_off() -> CardSpec {
    CardSpec {
        id: CardId::WardOff,
        name: "WARD_OFF",
        cost: 1,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Common,
        base_damage: 0,
        base_block: 7,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn stocktaking() -> CardSpec {
    CardSpec {
        id: CardId::Stocktaking,
        name: "STOCKTAKING",
        cost: 1,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Uncommon,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn polish_up() -> CardSpec {
    CardSpec {
        id: CardId::PolishUp,
        name: "POLISH_UP",
        cost: 1,
        card_type: CardType::Attack,
        target_type: TargetType::Enemy,
        rarity: CardRarity::Common,
        base_damage: 8,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn triple_loan() -> CardSpec {
    CardSpec {
        id: CardId::TripleLoan,
        name: "TRIPLE_LOAN",
        cost: 3,
        card_type: CardType::Attack,
        target_type: TargetType::Enemy,
        rarity: CardRarity::Uncommon,
        base_damage: 8,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn layaway() -> CardSpec {
    CardSpec {
        id: CardId::Layaway,
        name: "LAYAWAY",
        cost: 1,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Common,
        base_damage: 0,
        base_block: 9,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn supply_route() -> CardSpec {
    CardSpec {
        id: CardId::SupplyRoute,
        name: "SUPPLY_ROUTE",
        cost: 1,
        card_type: CardType::Power,
        target_type: TargetType::Self_,
        rarity: CardRarity::Uncommon,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn breakage_insurance() -> CardSpec {
    CardSpec {
        id: CardId::BreakageInsurance,
        name: "BREAKAGE_INSURANCE",
        cost: 2,
        card_type: CardType::Power,
        target_type: TargetType::Self_,
        rarity: CardRarity::Uncommon,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn rough_handling() -> CardSpec {
    CardSpec {
        id: CardId::RoughHandling,
        name: "ROUGH_HANDLING",
        cost: 1,
        card_type: CardType::Power,
        target_type: TargetType::Self_,
        rarity: CardRarity::Uncommon,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn rusty_flurry() -> CardSpec {
    CardSpec {
        id: CardId::RustyFlurry,
        name: "RUSTY_FLURRY",
        cost: 1,
        card_type: CardType::Attack,
        target_type: TargetType::Enemy,
        rarity: CardRarity::Uncommon,
        base_damage: 4,
        base_block: 0,
        keywords: CardKeywords::EXHAUST,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn patchwork() -> CardSpec {
    CardSpec {
        id: CardId::Patchwork,
        name: "PATCHWORK",
        cost: 1,
        card_type: CardType::Attack,
        target_type: TargetType::Enemy,
        rarity: CardRarity::Uncommon,
        base_damage: 10,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn double_down() -> CardSpec {
    CardSpec {
        id: CardId::DoubleDown,
        name: "DOUBLE_DOWN",
        cost: 0,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Rare,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn silk_veil() -> CardSpec {
    CardSpec {
        id: CardId::SilkVeil,
        name: "SILK_VEIL",
        cost: 1,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Uncommon,
        base_damage: 0,
        base_block: 9,
        keywords: CardKeywords::EXHAUST,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn master_blade() -> CardSpec {
    CardSpec {
        id: CardId::MasterBlade,
        name: "MASTER_BLADE",
        cost: 2,
        card_type: CardType::Attack,
        target_type: TargetType::Enemy,
        rarity: CardRarity::Uncommon,
        base_damage: 18,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn trick_box() -> CardSpec {
    CardSpec {
        id: CardId::TrickBox,
        name: "TRICK_BOX",
        cost: 1,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Uncommon,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn bargain_blitz() -> CardSpec {
    CardSpec {
        id: CardId::BargainBlitz,
        name: "BARGAIN_BLITZ",
        cost: 0,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Uncommon,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn replica() -> CardSpec {
    CardSpec {
        id: CardId::Replica,
        name: "REPLICA",
        cost: 0,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Uncommon,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::RETAIN,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn clearance_sale() -> CardSpec {
    CardSpec {
        id: CardId::ClearanceSale,
        name: "CLEARANCE_SALE",
        cost: 1,
        card_type: CardType::Attack,
        target_type: TargetType::Enemy,
        rarity: CardRarity::Uncommon,
        base_damage: 9,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn sorting() -> CardSpec {
    CardSpec {
        id: CardId::Sorting,
        name: "SORTING",
        cost: 2,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Uncommon,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn safety() -> CardSpec {
    CardSpec {
        id: CardId::Safety,
        name: "SAFETY",
        cost: 1,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Common,
        base_damage: 0,
        base_block: 5,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn connoisseur() -> CardSpec {
    CardSpec {
        id: CardId::Connoisseur,
        name: "CONNOISSEUR",
        cost: 1,
        card_type: CardType::Power,
        target_type: TargetType::Self_,
        rarity: CardRarity::Uncommon,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn bulk_purchase() -> CardSpec {
    CardSpec {
        id: CardId::BulkPurchase,
        name: "BULK_PURCHASE",
        cost: 1,
        card_type: CardType::Attack,
        target_type: TargetType::Enemy,
        rarity: CardRarity::Uncommon,
        base_damage: 8,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn extra_tab() -> CardSpec {
    CardSpec {
        id: CardId::ExtraTab,
        name: "EXTRA_TAB",
        cost: 0,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Uncommon,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn compound_interest() -> CardSpec {
    CardSpec {
        id: CardId::CompoundInterest,
        name: "COMPOUND_INTEREST",
        cost: 2,
        card_type: CardType::Power,
        target_type: TargetType::Self_,
        rarity: CardRarity::Uncommon,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn write_off() -> CardSpec {
    CardSpec {
        id: CardId::WriteOff,
        name: "WRITE_OFF",
        cost: 4,
        card_type: CardType::Attack,
        target_type: TargetType::Enemy,
        rarity: CardRarity::Uncommon,
        base_damage: 16,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn futures() -> CardSpec {
    CardSpec {
        id: CardId::Futures,
        name: "FUTURES",
        cost: 1,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Uncommon,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::RETAIN,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn guard_slash() -> CardSpec {
    CardSpec {
        id: CardId::GuardSlash,
        name: "GUARD_SLASH",
        cost: 1,
        card_type: CardType::Attack,
        target_type: TargetType::Enemy,
        rarity: CardRarity::Common,
        base_damage: 6,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn deposit() -> CardSpec {
    CardSpec {
        id: CardId::Deposit,
        name: "DEPOSIT",
        cost: 3,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Uncommon,
        base_damage: 0,
        base_block: 16,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn chain_of_curses() -> CardSpec {
    CardSpec {
        id: CardId::ChainOfCurses,
        name: "CHAIN_OF_CURSES",
        cost: 0,
        card_type: CardType::Power,
        target_type: TargetType::Self_,
        rarity: CardRarity::Uncommon,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn return_stock() -> CardSpec {
    CardSpec {
        id: CardId::ReturnStock,
        name: "RETURN_STOCK",
        cost: 1,
        card_type: CardType::Power,
        target_type: TargetType::Self_,
        rarity: CardRarity::Uncommon,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn pawn_redemption() -> CardSpec {
    CardSpec {
        id: CardId::PawnRedemption,
        name: "PAWN_REDEMPTION",
        cost: 1,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Uncommon,
        base_damage: 0,
        base_block: 8,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn haggle_down() -> CardSpec {
    CardSpec {
        id: CardId::HaggleDown,
        name: "HAGGLE_DOWN",
        cost: 0,
        card_type: CardType::Power,
        target_type: TargetType::Self_,
        rarity: CardRarity::Uncommon,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn hidden_ledger() -> CardSpec {
    CardSpec {
        id: CardId::HiddenLedger,
        name: "HIDDEN_LEDGER",
        cost: 1,
        card_type: CardType::Power,
        target_type: TargetType::Self_,
        rarity: CardRarity::Uncommon,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn curse_return() -> CardSpec {
    CardSpec {
        id: CardId::CurseReturn,
        name: "CURSE_RETURN",
        cost: 0,
        card_type: CardType::Attack,
        target_type: TargetType::Enemy,
        rarity: CardRarity::Uncommon,
        base_damage: 5,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn master_repair() -> CardSpec {
    CardSpec {
        id: CardId::MasterRepair,
        name: "MASTER_REPAIR",
        cost: 0,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Uncommon,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::EXHAUST,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn cash_in() -> CardSpec {
    CardSpec {
        id: CardId::CashIn,
        name: "CASH_IN",
        cost: 1,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Uncommon,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn overflow() -> CardSpec {
    CardSpec {
        id: CardId::Overflow,
        name: "OVERFLOW",
        cost: 2,
        card_type: CardType::Attack,
        target_type: TargetType::Enemy,
        rarity: CardRarity::Uncommon,
        base_damage: 14,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn mass_collection() -> CardSpec {
    CardSpec {
        id: CardId::MassCollection,
        name: "MASS_COLLECTION",
        cost: 1,
        card_type: CardType::Attack,
        target_type: TargetType::Enemy,
        rarity: CardRarity::Uncommon,
        base_damage: 8,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn rip_off() -> CardSpec {
    CardSpec {
        id: CardId::RipOff,
        name: "RIP_OFF",
        cost: 1,
        card_type: CardType::Attack,
        target_type: TargetType::Enemy,
        rarity: CardRarity::Uncommon,
        base_damage: 8,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn early_repayment() -> CardSpec {
    CardSpec {
        id: CardId::EarlyRepayment,
        name: "EARLY_REPAYMENT",
        cost: 1,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Common,
        base_damage: 0,
        base_block: 7,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn joint_liability() -> CardSpec {
    CardSpec {
        id: CardId::JointLiability,
        name: "JOINT_LIABILITY",
        cost: 3,
        card_type: CardType::Attack,
        target_type: TargetType::AllEnemies,
        rarity: CardRarity::Uncommon,
        base_damage: 13,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn junk_storm() -> CardSpec {
    CardSpec {
        id: CardId::JunkStorm,
        name: "JUNK_STORM",
        cost: 1,
        card_type: CardType::Attack,
        target_type: TargetType::Enemy,
        rarity: CardRarity::Rare,
        base_damage: 11,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn closed_today() -> CardSpec {
    CardSpec {
        id: CardId::ClosedToday,
        name: "CLOSED_TODAY",
        cost: 1,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Rare,
        base_damage: 0,
        base_block: 30,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn on_a_roll() -> CardSpec {
    CardSpec {
        id: CardId::OnARoll,
        name: "ON_A_ROLL",
        cost: 2,
        card_type: CardType::Power,
        target_type: TargetType::Self_,
        rarity: CardRarity::Rare,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn backyard() -> CardSpec {
    CardSpec {
        id: CardId::Backyard,
        name: "BACKYARD",
        cost: 1,
        card_type: CardType::Power,
        target_type: TargetType::Self_,
        rarity: CardRarity::Rare,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn all_in() -> CardSpec {
    CardSpec {
        id: CardId::AllIn,
        name: "ALL_IN",
        cost: 3,
        card_type: CardType::Attack,
        target_type: TargetType::Enemy,
        rarity: CardRarity::Rare,
        base_damage: 26,
        base_block: 0,
        keywords: CardKeywords::EXHAUST,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn unlimited_tab() -> CardSpec {
    CardSpec {
        id: CardId::UnlimitedTab,
        name: "UNLIMITED_TAB",
        cost: 1,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Rare,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::EXHAUST,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn double_contract() -> CardSpec {
    CardSpec {
        id: CardId::DoubleContract,
        name: "DOUBLE_CONTRACT",
        cost: 1,
        card_type: CardType::Power,
        target_type: TargetType::Self_,
        rarity: CardRarity::Rare,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn pre_open() -> CardSpec {
    CardSpec {
        id: CardId::PreOpen,
        name: "PRE_OPEN",
        cost: 1,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Rare,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::EXHAUST,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn night_flight() -> CardSpec {
    CardSpec {
        id: CardId::NightFlight,
        name: "NIGHT_FLIGHT",
        cost: 1,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Rare,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn money_laundering() -> CardSpec {
    CardSpec {
        id: CardId::MoneyLaundering,
        name: "MONEY_LAUNDERING",
        cost: 1,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Rare,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn flip_over() -> CardSpec {
    CardSpec {
        id: CardId::FlipOver,
        name: "FLIP_OVER",
        cost: 1,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Rare,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::EXHAUST,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn curse_burst() -> CardSpec {
    CardSpec {
        id: CardId::CurseBurst,
        name: "CURSE_BURST",
        cost: 1,
        card_type: CardType::Power,
        target_type: TargetType::Self_,
        rarity: CardRarity::Rare,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn extravaganza() -> CardSpec {
    CardSpec {
        id: CardId::Extravaganza,
        name: "EXTRAVAGANZA",
        cost: 1,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Rare,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::ETHEREAL.union(CardKeywords::EXHAUST),
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn imitation() -> CardSpec {
    CardSpec {
        id: CardId::Imitation,
        name: "IMITATION",
        cost: 1,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Rare,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::EXHAUST,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn grand_merchant() -> CardSpec {
    CardSpec {
        id: CardId::GrandMerchant,
        name: "GRAND_MERCHANT",
        cost: 3,
        card_type: CardType::Power,
        target_type: TargetType::Self_,
        rarity: CardRarity::Rare,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn last_shot() -> CardSpec {
    CardSpec {
        id: CardId::LastShot,
        name: "LAST_SHOT",
        cost: 3,
        card_type: CardType::Attack,
        target_type: TargetType::Enemy,
        rarity: CardRarity::Rare,
        base_damage: 77,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn scatter_shot() -> CardSpec {
    CardSpec {
        id: CardId::ScatterShot,
        name: "SCATTER_SHOT",
        cost: -1,
        card_type: CardType::Attack,
        target_type: TargetType::Random,
        rarity: CardRarity::Rare,
        base_damage: 4,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn night_parade() -> CardSpec {
    CardSpec {
        id: CardId::NightParade,
        name: "NIGHT_PARADE",
        cost: 2,
        card_type: CardType::Attack,
        target_type: TargetType::AllEnemies,
        rarity: CardRarity::Rare,
        base_damage: 10,
        base_block: 10,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn return_to_sender() -> CardSpec {
    CardSpec {
        id: CardId::ReturnToSender,
        name: "RETURN_TO_SENDER",
        cost: 1,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Rare,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::EXHAUST,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn cash_advance() -> CardSpec {
    CardSpec {
        id: CardId::CashAdvance,
        name: "CASH_ADVANCE",
        cost: 5,
        card_type: CardType::Power,
        target_type: TargetType::Self_,
        rarity: CardRarity::Rare,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn fire_sale() -> CardSpec {
    CardSpec {
        id: CardId::FireSale,
        name: "FIRE_SALE",
        cost: 1,
        card_type: CardType::Power,
        target_type: TargetType::Self_,
        rarity: CardRarity::Rare,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn margin_trading() -> CardSpec {
    CardSpec {
        id: CardId::MarginTrading,
        name: "MARGIN_TRADING",
        cost: 1,
        card_type: CardType::Power,
        target_type: TargetType::Self_,
        rarity: CardRarity::Uncommon,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn special_order() -> CardSpec {
    CardSpec {
        id: CardId::SpecialOrder,
        name: "SPECIAL_ORDER",
        cost: 2,
        card_type: CardType::Power,
        target_type: TargetType::Self_,
        rarity: CardRarity::Rare,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn tsukumogami() -> CardSpec {
    CardSpec {
        id: CardId::Tsukumogami,
        name: "TSUKUMOGAMI",
        cost: 1,
        card_type: CardType::Power,
        target_type: TargetType::Self_,
        rarity: CardRarity::Rare,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn vip_treatment() -> CardSpec {
    CardSpec {
        id: CardId::VipTreatment,
        name: "VIP_TREATMENT",
        cost: 3,
        card_type: CardType::Power,
        target_type: TargetType::Self_,
        rarity: CardRarity::Rare,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn black_card() -> CardSpec {
    CardSpec {
        id: CardId::BlackCard,
        name: "BLACK_CARD",
        cost: 2,
        card_type: CardType::Power,
        target_type: TargetType::Self_,
        rarity: CardRarity::Ancient,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn masterpiece() -> CardSpec {
    CardSpec {
        id: CardId::Masterpiece,
        name: "MASTERPIECE",
        cost: 1,
        card_type: CardType::Attack,
        target_type: TargetType::Enemy,
        rarity: CardRarity::Ancient,
        base_damage: 9,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn pocket_watch() -> CardSpec {
    CardSpec {
        id: CardId::PocketWatch,
        name: "POCKET_WATCH",
        cost: 0,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Token,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::EXHAUST,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn blood_dagger() -> CardSpec {
    CardSpec {
        id: CardId::BloodDagger,
        name: "BLOOD_DAGGER",
        cost: 0,
        card_type: CardType::Skill,
        target_type: TargetType::Enemy,
        rarity: CardRarity::Token,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::EXHAUST,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn mirror_shield() -> CardSpec {
    CardSpec {
        id: CardId::MirrorShield,
        name: "MIRROR_SHIELD",
        cost: 0,
        card_type: CardType::Skill,
        target_type: TargetType::Enemy,
        rarity: CardRarity::Token,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::EXHAUST,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn heavy_weight() -> CardSpec {
    CardSpec {
        id: CardId::HeavyWeight,
        name: "HEAVY_WEIGHT",
        cost: 0,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Token,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::EXHAUST,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn polishing_cloth() -> CardSpec {
    CardSpec {
        id: CardId::PolishingCloth,
        name: "POLISHING_CLOTH",
        cost: 0,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Token,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::EXHAUST,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn bookmark() -> CardSpec {
    CardSpec {
        id: CardId::Bookmark,
        name: "BOOKMARK",
        cost: 0,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Token,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::EXHAUST,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn throwing_knife() -> CardSpec {
    CardSpec {
        id: CardId::ThrowingKnife,
        name: "THROWING_KNIFE",
        cost: 0,
        card_type: CardType::Attack,
        target_type: TargetType::Enemy,
        rarity: CardRarity::Token,
        base_damage: 6,
        base_block: 0,
        keywords: CardKeywords::EXHAUST,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn amulet() -> CardSpec {
    CardSpec {
        id: CardId::Amulet,
        name: "AMULET",
        cost: 0,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Token,
        base_damage: 0,
        base_block: 4,
        keywords: CardKeywords::EXHAUST,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn price_tag() -> CardSpec {
    CardSpec {
        id: CardId::PriceTag,
        name: "PRICE_TAG",
        cost: 0,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Token,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::EXHAUST,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn receipt() -> CardSpec {
    CardSpec {
        id: CardId::Receipt,
        name: "RECEIPT",
        cost: 0,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Token,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::EXHAUST,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn firecracker() -> CardSpec {
    CardSpec {
        id: CardId::Firecracker,
        name: "FIRECRACKER",
        cost: 0,
        card_type: CardType::Attack,
        target_type: TargetType::AllEnemies,
        rarity: CardRarity::Token,
        base_damage: 4,
        base_block: 0,
        keywords: CardKeywords::EXHAUST,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn incense_wood() -> CardSpec {
    CardSpec {
        id: CardId::IncenseWood,
        name: "INCENSE_WOOD",
        cost: 1,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Token,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::EXHAUST,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn balance_scale() -> CardSpec {
    CardSpec {
        id: CardId::BalanceScale,
        name: "BALANCE_SCALE",
        cost: 1,
        card_type: CardType::Attack,
        target_type: TargetType::Enemy,
        rarity: CardRarity::Token,
        base_damage: 7,
        base_block: 7,
        keywords: CardKeywords::EXHAUST,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn hourglass() -> CardSpec {
    CardSpec {
        id: CardId::Hourglass,
        name: "HOURGLASS",
        cost: 1,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Token,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::EXHAUST,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn triple_needles() -> CardSpec {
    CardSpec {
        id: CardId::TripleNeedles,
        name: "TRIPLE_NEEDLES",
        cost: 1,
        card_type: CardType::Attack,
        target_type: TargetType::Enemy,
        rarity: CardRarity::Token,
        base_damage: 4,
        base_block: 0,
        keywords: CardKeywords::EXHAUST,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn chime() -> CardSpec {
    CardSpec {
        id: CardId::Chime,
        name: "CHIME",
        cost: 1,
        card_type: CardType::Attack,
        target_type: TargetType::AllEnemies,
        rarity: CardRarity::Token,
        base_damage: 10,
        base_block: 0,
        keywords: CardKeywords::EXHAUST,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn brass_shield() -> CardSpec {
    CardSpec {
        id: CardId::BrassShield,
        name: "BRASS_SHIELD",
        cost: 1,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Token,
        base_damage: 0,
        base_block: 9,
        keywords: CardKeywords::EXHAUST,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn forged_deed() -> CardSpec {
    CardSpec {
        id: CardId::ForgedDeed,
        name: "FORGED_DEED",
        cost: 1,
        card_type: CardType::Skill,
        target_type: TargetType::Enemy,
        rarity: CardRarity::Token,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::EXHAUST,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn skull_urn() -> CardSpec {
    CardSpec {
        id: CardId::SkullUrn,
        name: "SKULL_URN",
        cost: 2,
        card_type: CardType::Attack,
        target_type: TargetType::Random,
        rarity: CardRarity::Token,
        base_damage: 5,
        base_block: 0,
        keywords: CardKeywords::EXHAUST,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn treasure_chest() -> CardSpec {
    CardSpec {
        id: CardId::TreasureChest,
        name: "TREASURE_CHEST",
        cost: 2,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Token,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::EXHAUST,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn lost_crown() -> CardSpec {
    CardSpec {
        id: CardId::LostCrown,
        name: "LOST_CROWN",
        cost: 2,
        card_type: CardType::Power,
        target_type: TargetType::Self_,
        rarity: CardRarity::Token,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn guardian_statue() -> CardSpec {
    CardSpec {
        id: CardId::GuardianStatue,
        name: "GUARDIAN_STATUE",
        cost: 2,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Token,
        base_damage: 0,
        base_block: 14,
        keywords: CardKeywords::EXHAUST,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn powder_keg() -> CardSpec {
    CardSpec {
        id: CardId::PowderKeg,
        name: "POWDER_KEG",
        cost: 2,
        card_type: CardType::Attack,
        target_type: TargetType::AllEnemies,
        rarity: CardRarity::Token,
        base_damage: 20,
        base_block: 0,
        keywords: CardKeywords::EXHAUST,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn heavy_hammer() -> CardSpec {
    CardSpec {
        id: CardId::HeavyHammer,
        name: "HEAVY_HAMMER",
        cost: 2,
        card_type: CardType::Attack,
        target_type: TargetType::Enemy,
        rarity: CardRarity::Token,
        base_damage: 14,
        base_block: 0,
        keywords: CardKeywords::EXHAUST,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn scapegoat_doll() -> CardSpec {
    CardSpec {
        id: CardId::ScapegoatDoll,
        name: "SCAPEGOAT_DOLL",
        cost: 2,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Token,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::EXHAUST,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn lucky_mallet() -> CardSpec {
    CardSpec {
        id: CardId::LuckyMallet,
        name: "LUCKY_MALLET",
        cost: 2,
        card_type: CardType::Power,
        target_type: TargetType::Self_,
        rarity: CardRarity::Token,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::NONE,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn guillotine() -> CardSpec {
    CardSpec {
        id: CardId::Guillotine,
        name: "GUILLOTINE",
        cost: 3,
        card_type: CardType::Attack,
        target_type: TargetType::Enemy,
        rarity: CardRarity::Token,
        base_damage: 32,
        base_block: 0,
        keywords: CardKeywords::EXHAUST,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn chain_bomb() -> CardSpec {
    CardSpec {
        id: CardId::ChainBomb,
        name: "CHAIN_BOMB",
        cost: 3,
        card_type: CardType::Attack,
        target_type: TargetType::AllEnemies,
        rarity: CardRarity::Token,
        base_damage: 24,
        base_block: 0,
        keywords: CardKeywords::EXHAUST,
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn forbidden_tome() -> CardSpec {
    CardSpec {
        id: CardId::ForbiddenTome,
        name: "FORBIDDEN_TOME",
        cost: 3,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Token,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::ETHEREAL.union(CardKeywords::EXHAUST),
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn kaleidoscope() -> CardSpec {
    CardSpec {
        id: CardId::Kaleidoscope,
        name: "KALEIDOSCOPE",
        cost: 4,
        card_type: CardType::Skill,
        target_type: TargetType::Self_,
        rarity: CardRarity::Token,
        base_damage: 0,
        base_block: 0,
        keywords: CardKeywords::ETHEREAL.union(CardKeywords::EXHAUST),
        ..CardSpec::base()
    }
}

#[must_use]
pub const fn upgrade_delta_for(id: CardId) -> Option<CardUpgradeDelta> {
    match id {
        CardId::NightFlight => Some(CardUpgradeDelta {
            cost: Some(0),
            base_damage: None,
            base_block: None,
            keywords: None,
        }),
        CardId::Extravaganza => Some(CardUpgradeDelta {
            cost: None,
            base_damage: None,
            base_block: None,
            keywords: Some(CardKeywords::EXHAUST),
        }),
        CardId::StrikeBroker => Some(CardUpgradeDelta {
            cost: None,
            base_damage: Some(9),
            base_block: None,
            keywords: None,
        }),
        CardId::DefendBroker => Some(CardUpgradeDelta {
            cost: None,
            base_damage: None,
            base_block: Some(8),
            keywords: None,
        }),
        CardId::JunkDagger => Some(CardUpgradeDelta {
            cost: None,
            base_damage: Some(16),
            base_block: None,
            keywords: None,
        }),
        CardId::TatteredShield => Some(CardUpgradeDelta {
            cost: None,
            base_damage: None,
            base_block: Some(16),
            keywords: None,
        }),
        CardId::KeepStrike => Some(CardUpgradeDelta {
            cost: None,
            base_damage: Some(13),
            base_block: None,
            keywords: None,
        }),
        CardId::SawBlade => Some(CardUpgradeDelta {
            cost: None,
            base_damage: Some(16),
            base_block: None,
            keywords: None,
        }),
        CardId::SwingBell => Some(CardUpgradeDelta {
            cost: None,
            base_damage: Some(16),
            base_block: None,
            keywords: None,
        }),
        CardId::GlassKnife => Some(CardUpgradeDelta {
            cost: None,
            base_damage: Some(17),
            base_block: None,
            keywords: None,
        }),
        CardId::MassSeizure => Some(CardUpgradeDelta {
            cost: None,
            base_damage: Some(14),
            base_block: None,
            keywords: None,
        }),
        CardId::Restock => Some(CardUpgradeDelta {
            cost: None,
            base_damage: None,
            base_block: Some(16),
            keywords: None,
        }),
        CardId::Shakedown => Some(CardUpgradeDelta {
            cost: None,
            base_damage: Some(10),
            base_block: None,
            keywords: None,
        }),
        CardId::LoanStrike => Some(CardUpgradeDelta {
            cost: None,
            base_damage: Some(20),
            base_block: None,
            keywords: None,
        }),
        CardId::Installment => Some(CardUpgradeDelta {
            cost: None,
            base_damage: None,
            base_block: Some(7),
            keywords: None,
        }),
        CardId::HushMoney => Some(CardUpgradeDelta {
            cost: None,
            base_damage: None,
            base_block: Some(10),
            keywords: None,
        }),
        CardId::QuickRush => Some(CardUpgradeDelta {
            cost: None,
            base_damage: Some(4),
            base_block: None,
            keywords: None,
        }),
        CardId::StopLoss => Some(CardUpgradeDelta {
            cost: None,
            base_damage: Some(12),
            base_block: None,
            keywords: None,
        }),
        CardId::WardOff => Some(CardUpgradeDelta {
            cost: None,
            base_damage: None,
            base_block: Some(10),
            keywords: None,
        }),
        CardId::PolishUp => Some(CardUpgradeDelta {
            cost: None,
            base_damage: Some(11),
            base_block: None,
            keywords: None,
        }),
        CardId::TripleLoan => Some(CardUpgradeDelta {
            cost: None,
            base_damage: Some(10),
            base_block: None,
            keywords: None,
        }),
        CardId::Layaway => Some(CardUpgradeDelta {
            cost: None,
            base_damage: None,
            base_block: Some(11),
            keywords: None,
        }),
        CardId::SilkVeil => Some(CardUpgradeDelta {
            cost: None,
            base_damage: None,
            base_block: Some(13),
            keywords: None,
        }),
        CardId::MasterBlade => Some(CardUpgradeDelta {
            cost: None,
            base_damage: Some(23),
            base_block: None,
            keywords: None,
        }),
        CardId::ClearanceSale => Some(CardUpgradeDelta {
            cost: None,
            base_damage: Some(12),
            base_block: None,
            keywords: None,
        }),
        CardId::Safety => Some(CardUpgradeDelta {
            cost: None,
            base_damage: None,
            base_block: Some(8),
            keywords: None,
        }),
        CardId::BulkPurchase => Some(CardUpgradeDelta {
            cost: None,
            base_damage: Some(11),
            base_block: None,
            keywords: None,
        }),
        CardId::WriteOff => Some(CardUpgradeDelta {
            cost: None,
            base_damage: Some(20),
            base_block: None,
            keywords: None,
        }),
        CardId::GuardSlash => Some(CardUpgradeDelta {
            cost: None,
            base_damage: Some(8),
            base_block: None,
            keywords: None,
        }),
        CardId::Deposit => Some(CardUpgradeDelta {
            cost: None,
            base_damage: None,
            base_block: Some(20),
            keywords: None,
        }),
        CardId::PawnRedemption => Some(CardUpgradeDelta {
            cost: None,
            base_damage: None,
            base_block: Some(11),
            keywords: None,
        }),
        CardId::CurseReturn => Some(CardUpgradeDelta {
            cost: None,
            base_damage: Some(8),
            base_block: None,
            keywords: None,
        }),
        CardId::Overflow => Some(CardUpgradeDelta {
            cost: None,
            base_damage: Some(19),
            base_block: None,
            keywords: None,
        }),
        CardId::RipOff => Some(CardUpgradeDelta {
            cost: None,
            base_damage: Some(10),
            base_block: None,
            keywords: None,
        }),
        CardId::EarlyRepayment => Some(CardUpgradeDelta {
            cost: None,
            base_damage: None,
            base_block: Some(10),
            keywords: None,
        }),
        CardId::JointLiability => Some(CardUpgradeDelta {
            cost: None,
            base_damage: Some(16),
            base_block: None,
            keywords: None,
        }),
        CardId::ClosedToday => Some(CardUpgradeDelta {
            cost: None,
            base_damage: None,
            base_block: Some(40),
            keywords: None,
        }),
        CardId::AllIn => Some(CardUpgradeDelta {
            cost: None,
            base_damage: Some(34),
            base_block: None,
            keywords: None,
        }),
        CardId::LastShot => Some(CardUpgradeDelta {
            cost: None,
            base_damage: Some(99),
            base_block: None,
            keywords: None,
        }),
        CardId::ScatterShot => Some(CardUpgradeDelta {
            cost: None,
            base_damage: Some(7),
            base_block: None,
            keywords: None,
        }),
        CardId::NightParade => Some(CardUpgradeDelta {
            cost: None,
            base_damage: Some(13),
            base_block: Some(13),
            keywords: None,
        }),
        CardId::Masterpiece => Some(CardUpgradeDelta {
            cost: None,
            base_damage: Some(12),
            base_block: None,
            keywords: None,
        }),
        CardId::ThrowingKnife => Some(CardUpgradeDelta {
            cost: None,
            base_damage: Some(8),
            base_block: None,
            keywords: None,
        }),
        CardId::Amulet => Some(CardUpgradeDelta {
            cost: None,
            base_damage: None,
            base_block: Some(6),
            keywords: None,
        }),
        CardId::Firecracker => Some(CardUpgradeDelta {
            cost: None,
            base_damage: Some(6),
            base_block: None,
            keywords: None,
        }),
        CardId::BalanceScale => Some(CardUpgradeDelta {
            cost: None,
            base_damage: Some(9),
            base_block: Some(9),
            keywords: None,
        }),
        CardId::TripleNeedles => Some(CardUpgradeDelta {
            cost: None,
            base_damage: Some(5),
            base_block: None,
            keywords: None,
        }),
        CardId::Chime => Some(CardUpgradeDelta {
            cost: None,
            base_damage: Some(12),
            base_block: None,
            keywords: None,
        }),
        CardId::BrassShield => Some(CardUpgradeDelta {
            cost: None,
            base_damage: None,
            base_block: Some(12),
            keywords: None,
        }),
        CardId::SkullUrn => Some(CardUpgradeDelta {
            cost: None,
            base_damage: Some(6),
            base_block: None,
            keywords: None,
        }),
        CardId::GuardianStatue => Some(CardUpgradeDelta {
            cost: None,
            base_damage: None,
            base_block: Some(20),
            keywords: None,
        }),
        CardId::PowderKeg => Some(CardUpgradeDelta {
            cost: None,
            base_damage: Some(23),
            base_block: None,
            keywords: None,
        }),
        CardId::HeavyHammer => Some(CardUpgradeDelta {
            cost: None,
            base_damage: Some(16),
            base_block: None,
            keywords: None,
        }),
        CardId::Guillotine => Some(CardUpgradeDelta {
            cost: None,
            base_damage: Some(42),
            base_block: None,
            keywords: None,
        }),
        CardId::ChainBomb => Some(CardUpgradeDelta {
            cost: None,
            base_damage: Some(28),
            base_block: None,
            keywords: None,
        }),
        CardId::RustyFlurry => Some(CardUpgradeDelta {
            cost: None,
            base_damage: Some(4),
            base_block: None,
            keywords: None,
        }),
        CardId::CompoundInterest => Some(CardUpgradeDelta {
            cost: Some(1),
            base_damage: None,
            base_block: None,
            keywords: None,
        }),
        CardId::BreakageInsurance => Some(CardUpgradeDelta {
            cost: Some(1),
            base_damage: None,
            base_block: None,
            keywords: None,
        }),
        CardId::StockSort => Some(CardUpgradeDelta {
            cost: None,
            base_damage: None,
            base_block: None,
            keywords: Some(CardKeywords::NONE),
        }),
        CardId::HiddenLedger => Some(CardUpgradeDelta {
            cost: Some(0),
            base_damage: None,
            base_block: None,
            keywords: None,
        }),
        CardId::MasterRepair => Some(CardUpgradeDelta {
            cost: None,
            base_damage: None,
            base_block: None,
            keywords: None,
        }),
        CardId::CashIn => Some(CardUpgradeDelta {
            cost: Some(0),
            base_damage: None,
            base_block: None,
            keywords: None,
        }),
        CardId::MoneyLaundering => Some(CardUpgradeDelta {
            cost: Some(0),
            base_damage: None,
            base_block: None,
            keywords: None,
        }),
        CardId::ReturnToSender => Some(CardUpgradeDelta {
            cost: Some(0),
            base_damage: None,
            base_block: None,
            keywords: None,
        }),
        CardId::Tsukumogami => Some(CardUpgradeDelta {
            cost: Some(0),
            base_damage: None,
            base_block: None,
            keywords: None,
        }),
        CardId::OnARoll => Some(CardUpgradeDelta {
            cost: Some(1),
            base_damage: None,
            base_block: None,
            keywords: None,
        }),
        CardId::BlackCard => Some(CardUpgradeDelta {
            cost: Some(1),
            base_damage: None,
            base_block: None,
            keywords: None,
        }),
        CardId::GrandMerchant => Some(CardUpgradeDelta {
            cost: Some(2),
            base_damage: None,
            base_block: None,
            keywords: None,
        }),
        CardId::VipTreatment => Some(CardUpgradeDelta {
            cost: Some(2),
            base_damage: None,
            base_block: None,
            keywords: None,
        }),
        CardId::SupplyRoute => Some(CardUpgradeDelta {
            cost: None,
            base_damage: None,
            base_block: None,
            keywords: Some(CardKeywords::INNATE),
        }),
        CardId::Backyard => Some(CardUpgradeDelta {
            cost: None,
            base_damage: None,
            base_block: None,
            keywords: Some(CardKeywords::INNATE),
        }),
        CardId::ForbiddenTome => Some(CardUpgradeDelta {
            cost: None,
            base_damage: None,
            base_block: None,
            keywords: Some(CardKeywords::EXHAUST),
        }),
        CardId::UnlimitedTab => Some(CardUpgradeDelta {
            cost: Some(0),
            base_damage: None,
            base_block: None,
            keywords: None,
        }),
        _ => None,
    }
}
